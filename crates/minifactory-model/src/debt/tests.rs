//! MIS-0074 milestone 3: the Debt entity as written and as read back.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{DriveId, EntityKind, MissionId, SessionId};
use crate::role::HumanForm;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const AGENTS: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];
const WRITTEN: u64 = 1_000;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn dbt() -> DebtId {
    DebtId::new(1)
}

fn mis(n: u32) -> MissionId {
    MissionId::new(n)
}

fn agent(role: Role) -> NoteAuthor {
    NoteAuthor {
        role,
        session: Some(SessionId::new(3)),
    }
}

fn human() -> NoteAuthor {
    NoteAuthor {
        role: HUMAN,
        session: None,
    }
}

fn code(path: &str, commit: &str) -> NoteLink {
    NoteLink::Code {
        path: path.to_owned(),
        commit: commit.to_owned(),
    }
}

fn entity(text: &str) -> NoteLink {
    NoteLink::Entity(text.parse().unwrap())
}

/// A debt as a coder of MIS-0007 writes it.
fn written(title: &str, body: &str, links: Vec<NoteLink>) -> Result<Debt, NoteError> {
    Debt::write(
        dbt(),
        title,
        body,
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        Some(mis(7)),
        links,
        Priority::High,
        Effort::M,
        at(WRITTEN),
    )
}

fn open() -> Debt {
    written("Rename the helper", "It says what it does not do.", vec![]).unwrap()
}

/// An open debt with a field changed, as storage could hand it back.
fn stored(change: impl FnOnce(&mut Debt)) -> Debt {
    let mut debt = open();
    change(&mut debt);
    debt
}

fn issue(debt: &Debt) -> SnapshotIssue {
    debt.validate().unwrap_err()
}

fn closed(status: DebtStatus, by: Role, reason: Option<&str>) -> Debt {
    stored(|debt| {
        debt.status = status;
        debt.record = Some(StatusRecord {
            by,
            at: at(WRITTEN + 10),
            reason: reason.map(str::to_owned),
        });
    })
}

#[test]
fn a_debt_is_written_open_with_its_fields_and_no_claim() {
    let links = vec![code("crates/a.rs", "abcdef0"), entity("DEC-0046")];
    let debt = written("Rename the helper", "Why.", links.clone()).unwrap();
    assert_eq!(debt.id, dbt());
    assert_eq!(debt.base.title, "Rename the helper");
    assert_eq!(debt.base.body, "Why.");
    assert_eq!(debt.base.scope, NoteScope::Mission(mis(7)));
    assert_eq!(debt.base.author, agent(Role::Coder));
    assert_eq!(debt.base.links, links);
    assert_eq!(debt.base.written_at, at(WRITTEN));
    assert_eq!(debt.status, DebtStatus::Open);
    assert_eq!(debt.priority, Some(Priority::High));
    assert_eq!(debt.effort, Some(Effort::M));
    assert!(debt.claims.is_empty());
    assert_eq!(debt.record, None);
    assert_eq!(debt.validate(), Ok(()));
}

#[test]
fn writing_runs_every_check_of_the_note_base() {
    let long = "a".repeat(121);
    assert!(matches!(
        written("", "", vec![]),
        Err(NoteError::BlankLine { field: "title" })
    ));
    assert!(matches!(
        written(&long, "", vec![]),
        Err(NoteError::LineTooLong { .. })
    ));
    assert_eq!(
        written("t", &"a".repeat(2049), vec![]).unwrap_err(),
        NoteError::BodyTooLong { bytes: 2049 }
    );
    assert!(matches!(
        written("t", "", vec![code("../a", "abcdef0")]),
        Err(NoteError::LinkPath { .. })
    ));
    assert!(matches!(
        written("t", "", vec![code("a", "abcdef")]),
        Err(NoteError::LinkCommit { .. })
    ));
    assert!(matches!(
        written("t", "", vec![entity("MIS-0001"), entity("MIS-0001")]),
        Err(NoteError::SameLinks { .. })
    ));
    let no_session = NoteAuthor {
        role: Role::Coder,
        session: None,
    };
    assert_eq!(
        Debt::write(
            dbt(),
            "t",
            "",
            NoteScope::Mission(mis(7)),
            no_session,
            Some(mis(7)),
            vec![],
            Priority::Low,
            Effort::Xs,
            at(WRITTEN)
        )
        .unwrap_err(),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
}

#[test]
fn writing_applies_the_scope_rules_of_the_note_base() {
    let write = |scope, author, mission| {
        Debt::write(
            dbt(),
            "t",
            "",
            scope,
            author,
            mission,
            vec![],
            Priority::Low,
            Effort::Xs,
            at(WRITTEN),
        )
    };
    for role in AGENTS {
        assert!(write(NoteScope::Mission(mis(7)), agent(role), Some(mis(7))).is_ok());
        assert_eq!(
            write(NoteScope::Mission(mis(8)), agent(role), Some(mis(7))).unwrap_err(),
            NoteError::NotItsMission {
                role,
                mission: mis(8)
            }
        );
        assert_eq!(
            write(NoteScope::Initiative, agent(role), Some(mis(7))).unwrap_err(),
            NoteError::InitiativeScope
        );
    }
    assert!(write(NoteScope::Project, agent(Role::Reviewer), Some(mis(7))).is_ok());
    assert_eq!(
        write(NoteScope::Project, agent(Role::Coder), Some(mis(7))).unwrap_err(),
        NoteError::ProjectScope { role: Role::Coder }
    );
    assert!(write(NoteScope::Mission(mis(8)), human(), None).is_ok());
    assert!(write(NoteScope::Project, human(), None).is_ok());
    assert_eq!(
        write(NoteScope::Initiative, human(), None).unwrap_err(),
        NoteError::InitiativeScope
    );
}

#[test]
fn a_debt_cannot_link_to_itself_but_can_link_to_another_debt() {
    let itself = NoteLink::Entity(EntityId::Debt(dbt()));
    assert_eq!(
        written("t", "", vec![itself]).unwrap_err(),
        NoteError::LinkToItself {
            note: EntityId::Debt(dbt())
        }
    );
    assert!(written("t", "", vec![entity("DBT-0002")]).is_ok());
}

#[test]
fn the_status_values_are_open_fixed_and_obsolete() {
    assert_eq!(DebtStatus::ALL.len(), 3);
    let names: Vec<&str> = DebtStatus::ALL
        .into_iter()
        .map(DebtStatus::as_str)
        .collect();
    assert_eq!(names, ["open", "fixed", "obsolete"]);
    assert_eq!(state_names(EntityKind::Debt), names.as_slice());
    for status in DebtStatus::ALL {
        assert_eq!(status.to_string(), status.as_str());
        assert_eq!(
            parse_state(EntityKind::Debt, status.as_str()),
            Ok(status.as_str())
        );
    }
    assert_eq!(open().status, DebtStatus::Open);
}

#[test]
fn a_debt_survives_a_json_round_trip_unchanged() {
    let mut claimed = open();
    claimed.claims.push(FixClaim {
        link: code("a.rs", "abcdef0"),
        by: Role::Fixer,
        at: at(WRITTEN + 1),
    });
    for debt in [
        open(),
        claimed,
        closed(DebtStatus::Fixed, Role::Reviewer, None),
        closed(DebtStatus::Obsolete, HUMAN, Some("The module is gone.")),
        stored(|debt| {
            debt.priority = None;
            debt.effort = None;
        }),
        written("t", "", vec![code("a", "abcdef0"), entity("MIL-0001")]).unwrap(),
    ] {
        let json = serde_json::to_string(&debt).unwrap();
        assert_eq!(serde_json::from_str::<Debt>(&json).unwrap(), debt);
        assert_eq!(debt.validate(), Ok(()));
    }
}

#[test]
fn json_with_a_value_outside_the_closed_lists_or_a_foreign_id_does_not_deserialize() {
    let value = serde_json::to_value(open()).unwrap();
    for (field, bad) in [
        ("priority", "huge"),
        ("priority", "critical"),
        ("priority", " high"),
        ("effort", "xs"),
        ("effort", "huge"),
        ("id", "DEC-0001"),
        ("id", "DBT-0000"),
        ("status", "closed"),
    ] {
        let mut changed = value.clone();
        changed[field] = serde_json::json!(bad);
        assert!(
            serde_json::from_value::<Debt>(changed).is_err(),
            "{field}: {bad}"
        );
    }
    assert!(serde_json::from_value::<Debt>(value).is_ok());
}

#[test]
fn a_debt_with_no_priority_and_no_effort_is_valid() {
    let debt = stored(|debt| {
        debt.priority = None;
        debt.effort = None;
    });
    assert_eq!(debt.validate(), Ok(()));
    let mut json = serde_json::to_value(open()).unwrap();
    json.as_object_mut().unwrap().remove("priority");
    json.as_object_mut().unwrap().remove("effort");
    let read: Debt = serde_json::from_value(json).unwrap();
    assert_eq!(read.priority, None);
    assert_eq!(read.effort, None);
    assert_eq!(read.validate(), Ok(()));
}

fn note_error(debt: &Debt) -> NoteError {
    match issue(debt) {
        SnapshotIssue::Note { note, error } => {
            assert_eq!(note, EntityId::Debt(dbt()));
            error
        }
        other => panic!("not a note issue: {other:?}"),
    }
}

#[test]
fn a_stored_debt_that_breaks_a_rule_of_its_writing_is_invalid() {
    // Title.
    for title in ["", "  ", "a\nb", "a\u{1b}b"] {
        let debt = stored(|debt| debt.base.title = title.to_owned());
        assert!(
            matches!(
                note_error(&debt),
                NoteError::BlankLine { .. } | NoteError::LineControl { .. }
            ),
            "{title:?}"
        );
    }
    let debt = stored(|debt| debt.base.title = "a".repeat(121));
    assert!(matches!(note_error(&debt), NoteError::LineTooLong { .. }));
    assert_eq!(
        stored(|debt| debt.base.title = "é".repeat(120)).validate(),
        Ok(())
    );
    // Body.
    let debt = stored(|debt| debt.base.body = "a".repeat(2049));
    assert_eq!(note_error(&debt), NoteError::BodyTooLong { bytes: 2049 });
    assert_eq!(
        stored(|debt| debt.base.body = "a".repeat(2048)).validate(),
        Ok(())
    );
    for body in ["a\rb", "a\u{1b}b"] {
        let debt = stored(|debt| debt.base.body = body.to_owned());
        assert_eq!(note_error(&debt), NoteError::BodyControl);
    }
    // Author.
    let debt = stored(|debt| debt.base.author.session = None);
    assert_eq!(
        note_error(&debt),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
    let debt = stored(|debt| debt.base.author = human_with_session());
    assert!(matches!(
        note_error(&debt),
        NoteError::HumanWithSession { .. }
    ));
    assert_eq!(stored(|debt| debt.base.author = human()).validate(), Ok(()));
    // Links.
    for (links, expected) in [
        (vec![code("", "abcdef0")], "path"),
        (
            vec![NoteLink::Drive {
                drive: DriveId::new(1),
                path: "/a".to_owned(),
            }],
            "path",
        ),
        (vec![code("a", "ABCDEF0")], "commit"),
        (vec![code("a", &"a".repeat(65))], "commit"),
        (vec![entity("MIS-0001"), entity("MIS-0001")], "same"),
    ] {
        let debt = stored(|debt| debt.base.links = links.clone());
        let error = note_error(&debt);
        let kind = match error {
            NoteError::LinkPath { .. } => "path",
            NoteError::LinkCommit { .. } => "commit",
            NoteError::SameLinks { .. } => "same",
            other => panic!("{other:?}"),
        };
        assert_eq!(kind, expected);
    }
}

fn human_with_session() -> NoteAuthor {
    NoteAuthor {
        role: HUMAN,
        session: Some(SessionId::new(1)),
    }
}

#[test]
fn a_stored_debt_at_the_initiative_scope_is_invalid() {
    let debt = stored(|debt| debt.base.scope = NoteScope::Initiative);
    assert_eq!(note_error(&debt), NoteError::InitiativeScope);
    // The other scopes need the author's session and the moves: the entity alone accepts
    // them.
    for scope in [NoteScope::Project, NoteScope::Mission(mis(99))] {
        assert_eq!(stored(|debt| debt.base.scope = scope).validate(), Ok(()));
    }
}

#[test]
fn a_stored_debt_that_links_to_itself_is_invalid() {
    let debt = stored(|debt| {
        debt.base.links = vec![NoteLink::Entity(EntityId::Debt(dbt()))];
    });
    assert_eq!(
        note_error(&debt),
        NoteError::LinkToItself {
            note: EntityId::Debt(dbt())
        }
    );
}

fn claim(link: NoteLink, by: Role, seconds: u64) -> FixClaim {
    FixClaim {
        link,
        by,
        at: at(seconds),
    }
}

#[test]
fn a_stored_claim_by_a_role_other_than_coder_or_fixer_is_invalid() {
    for by in [Role::Coder, Role::Fixer] {
        let debt = stored(|debt| debt.claims = vec![claim(code("a", "abcdef0"), by, WRITTEN + 1)]);
        assert_eq!(debt.validate(), Ok(()), "{by}");
    }
    for by in [Role::Author, Role::Reviewer, HUMAN] {
        let debt = stored(|debt| debt.claims = vec![claim(code("a", "abcdef0"), by, WRITTEN + 1)]);
        assert_eq!(
            issue(&debt),
            SnapshotIssue::NoteClaimRole {
                note: EntityId::Debt(dbt()),
                role: by
            },
            "{by}"
        );
    }
}

#[test]
fn a_stored_claim_holds_a_code_link_or_a_link_to_a_fix_item_or_a_milestone() {
    let ok = [code("a", "abcdef0"), entity("FIX-0001"), entity("MIL-0001")];
    for link in ok {
        let debt = stored(|debt| debt.claims = vec![claim(link.clone(), Role::Coder, WRITTEN)]);
        assert_eq!(debt.validate(), Ok(()), "{link}");
    }
    let mut refused = vec![NoteLink::Drive {
        drive: DriveId::new(1),
        path: "a".to_owned(),
    }];
    for kind in EntityKind::ALL {
        if matches!(kind, EntityKind::Fix | EntityKind::Milestone) {
            continue;
        }
        refused.push(entity(&format!("{}-0001", kind.prefix())));
    }
    assert_eq!(refused.len(), 1 + 6);
    for link in refused {
        let debt = stored(|debt| debt.claims = vec![claim(link.clone(), Role::Coder, WRITTEN)]);
        assert_eq!(
            issue(&debt),
            SnapshotIssue::NoteClaimLink {
                note: EntityId::Debt(dbt()),
                link: link.clone()
            },
            "{link}"
        );
    }
    // A code link that breaks the link rules is refused as a link.
    let debt = stored(|debt| debt.claims = vec![claim(code("a", "abc"), Role::Coder, WRITTEN)]);
    assert!(matches!(
        issue(&debt),
        SnapshotIssue::Note {
            error: NoteError::LinkCommit { .. },
            ..
        }
    ));
}

#[test]
fn a_stored_time_before_the_time_written_is_invalid() {
    let debt = stored(|debt| {
        debt.claims = vec![claim(code("a", "abcdef0"), Role::Coder, WRITTEN - 1)];
    });
    assert_eq!(
        issue(&debt),
        SnapshotIssue::NoteBackwards {
            note: EntityId::Debt(dbt())
        }
    );
    let mut fixed = closed(DebtStatus::Fixed, Role::Reviewer, None);
    fixed.record.as_mut().unwrap().at = at(WRITTEN - 1);
    assert_eq!(
        issue(&fixed),
        SnapshotIssue::NoteBackwards {
            note: EntityId::Debt(dbt())
        }
    );
    // At the same second is not before.
    fixed.record.as_mut().unwrap().at = at(WRITTEN);
    assert_eq!(fixed.validate(), Ok(()));
}

#[test]
fn a_stored_status_and_its_record_agree() {
    let id = EntityId::Debt(dbt());
    assert_eq!(
        closed(DebtStatus::Fixed, Role::Reviewer, None).validate(),
        Ok(())
    );
    assert_eq!(closed(DebtStatus::Fixed, HUMAN, None).validate(), Ok(()));
    assert_eq!(
        closed(DebtStatus::Obsolete, Role::Reviewer, Some("Gone.")).validate(),
        Ok(())
    );
    // Open with a record.
    let debt = stored(|debt| {
        debt.record = Some(StatusRecord {
            by: Role::Reviewer,
            at: at(WRITTEN),
            reason: None,
        });
    });
    assert_eq!(issue(&debt), SnapshotIssue::NoteStatusRecord { note: id });
    // Fixed or obsolete without one.
    for status in [DebtStatus::Fixed, DebtStatus::Obsolete] {
        let debt = stored(|debt| debt.status = status);
        assert_eq!(issue(&debt), SnapshotIssue::NoteStatusRecord { note: id });
    }
    // A fixed debt has no reason: only an obsolete one does.
    assert_eq!(
        issue(&closed(DebtStatus::Fixed, Role::Reviewer, Some("why"))),
        SnapshotIssue::NoteStatusRecord { note: id }
    );
    // Set by a role other than the reviewer or the human.
    for status in [DebtStatus::Fixed, DebtStatus::Obsolete] {
        for by in [Role::Author, Role::Coder, Role::Fixer] {
            let reason = (status == DebtStatus::Obsolete).then_some("Gone.");
            assert_eq!(
                issue(&closed(status, by, reason)),
                SnapshotIssue::NoteRecordRole { note: id, role: by },
                "{status} by {by}"
            );
        }
    }
    // Obsolete without a reason, or with one that breaks the title's rules.
    assert_eq!(
        issue(&closed(DebtStatus::Obsolete, Role::Reviewer, None)),
        SnapshotIssue::NoteNoReason { note: id }
    );
    for reason in ["", "  ", "a\nb"] {
        assert!(
            matches!(
                issue(&closed(DebtStatus::Obsolete, Role::Reviewer, Some(reason))),
                SnapshotIssue::Note {
                    error: NoteError::BlankLine { field: "reason" }
                        | NoteError::LineControl { field: "reason" },
                    ..
                }
            ),
            "{reason:?}"
        );
    }
    assert!(matches!(
        issue(&closed(
            DebtStatus::Obsolete,
            Role::Reviewer,
            Some(&"a".repeat(121))
        )),
        SnapshotIssue::Note {
            error: NoteError::LineTooLong {
                field: "reason",
                ..
            },
            ..
        }
    ));
}

#[test]
fn an_issue_names_the_note_by_its_identifier_on_one_line() {
    for debt in [
        stored(|debt| debt.base.title.clear()),
        stored(|debt| debt.status = DebtStatus::Fixed),
        stored(|debt| debt.claims = vec![claim(code("a", "abcdef0"), Role::Author, WRITTEN)]),
    ] {
        let text = issue(&debt).to_string();
        assert!(text.contains("DBT-0001"), "{text}");
        assert!(!text.contains('\n'), "{text}");
    }
}
