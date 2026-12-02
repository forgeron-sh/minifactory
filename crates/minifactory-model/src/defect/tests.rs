//! MIS-0075 milestone 3: the Defect entity as written and as read back.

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

fn def() -> DefectId {
    DefectId::new(1)
}

fn mis(n: u32) -> MissionId {
    MissionId::new(n)
}

fn place(n: u32) -> Option<SessionPlace> {
    Some(SessionPlace {
        mission: mis(n),
        initiative: None,
    })
}

fn placed(n: u32, initiative: u32) -> Option<SessionPlace> {
    Some(SessionPlace {
        mission: mis(n),
        initiative: Some(ini(initiative)),
    })
}

fn ini(n: u32) -> crate::id::InitiativeId {
    crate::id::InitiativeId::new(n)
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

/// A defect as a coder of MIS-0007 writes it.
fn written(title: &str, body: &str, links: Vec<NoteLink>) -> Result<Defect, NoteError> {
    Defect::write(
        def(),
        title,
        body,
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        place(7),
        links,
        Severity::High,
        Effort::M,
        Evidence::Reproduced,
        Actor::NormalUse,
        at(WRITTEN),
    )
}

fn open() -> Defect {
    written("Rename the helper", "It says what it does not do.", vec![]).unwrap()
}

/// An open defect with a field changed, as storage could hand it back.
fn stored(change: impl FnOnce(&mut Defect)) -> Defect {
    let mut defect = open();
    change(&mut defect);
    defect
}

fn issue(defect: &Defect) -> SnapshotIssue {
    defect.validate().unwrap_err()
}

fn closed(status: DefectStatus, by: Role, reason: Option<&str>) -> Defect {
    stored(|defect| {
        defect.status = status;
        defect.record = Some(StatusRecord {
            by,
            at: at(WRITTEN + 10),
            reason: reason.map(str::to_owned),
        });
    })
}

#[test]
fn a_defect_is_written_open_with_its_fields_and_no_claim() {
    let links = vec![code("crates/a.rs", "abcdef0"), entity("DEC-0046")];
    let defect = written("Rename the helper", "Why.", links.clone()).unwrap();
    assert_eq!(defect.id, def());
    assert_eq!(defect.base.title, "Rename the helper");
    assert_eq!(defect.base.body, "Why.");
    assert_eq!(defect.base.scope, NoteScope::Mission(mis(7)));
    assert_eq!(defect.base.author, agent(Role::Coder));
    assert_eq!(defect.base.links, links);
    assert_eq!(defect.base.written_at, at(WRITTEN));
    assert_eq!(defect.status, DefectStatus::Open);
    assert_eq!(defect.severity, Some(Severity::High));
    assert_eq!(defect.effort, Some(Effort::M));
    assert_eq!(defect.evidence, Some(Evidence::Reproduced));
    assert_eq!(defect.actor, Some(Actor::NormalUse));
    assert!(defect.claims.is_empty());
    assert_eq!(defect.record, None);
    assert_eq!(defect.validate(), Ok(()));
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
        Defect::write(
            def(),
            "t",
            "",
            NoteScope::Mission(mis(7)),
            no_session,
            place(7),
            vec![],
            Severity::Low,
            Effort::Xs,
            Evidence::ReadOnly,
            Actor::Crafted,
            at(WRITTEN)
        )
        .unwrap_err(),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
}

#[test]
fn writing_applies_the_scope_rules_of_the_note_base() {
    let write = |scope, author, mission| {
        Defect::write(
            def(),
            "t",
            "",
            scope,
            author,
            mission,
            vec![],
            Severity::Low,
            Effort::Xs,
            Evidence::ReadOnly,
            Actor::Crafted,
            at(WRITTEN),
        )
    };
    for role in AGENTS {
        assert!(write(NoteScope::Mission(mis(7)), agent(role), place(7)).is_ok());
        assert_eq!(
            write(NoteScope::Mission(mis(8)), agent(role), place(7)).unwrap_err(),
            NoteError::NotItsMission {
                role,
                mission: mis(8)
            }
        );
        for own in [place(7), placed(7, 2)] {
            assert_eq!(
                write(NoteScope::Initiative(ini(1)), agent(role), own).unwrap_err(),
                NoteError::NotItsInitiative {
                    role,
                    initiative: ini(1)
                }
            );
        }
        assert!(write(NoteScope::Initiative(ini(1)), agent(role), placed(7, 1)).is_ok());
    }
    assert!(write(NoteScope::Project, agent(Role::Reviewer), place(7)).is_ok());
    assert_eq!(
        write(NoteScope::Project, agent(Role::Coder), place(7)).unwrap_err(),
        NoteError::ProjectScope { role: Role::Coder }
    );
    assert!(write(NoteScope::Mission(mis(8)), human(), None).is_ok());
    assert!(write(NoteScope::Project, human(), None).is_ok());
    assert!(write(NoteScope::Initiative(ini(1)), human(), None).is_ok());
}

#[test]
fn a_defect_cannot_link_to_itself_but_can_link_to_another_defect_or_a_debt() {
    let itself = NoteLink::Entity(EntityId::Defect(def()));
    assert_eq!(
        written("t", "", vec![itself]).unwrap_err(),
        NoteError::LinkToItself {
            note: EntityId::Defect(def())
        }
    );
    assert!(written("t", "", vec![entity("DEF-0002")]).is_ok());
    assert!(written("t", "", vec![entity("DBT-0001")]).is_ok());
}

#[test]
fn the_status_values_are_open_fixed_and_obsolete() {
    assert_eq!(DefectStatus::ALL.len(), 3);
    let names: Vec<&str> = DefectStatus::ALL
        .into_iter()
        .map(DefectStatus::as_str)
        .collect();
    assert_eq!(names, ["open", "fixed", "obsolete"]);
    assert_eq!(state_names(EntityKind::Defect), names.as_slice());
    for status in DefectStatus::ALL {
        assert_eq!(status.to_string(), status.as_str());
        assert_eq!(
            parse_state(EntityKind::Defect, status.as_str()),
            Ok(status.as_str())
        );
    }
    assert_eq!(open().status, DefectStatus::Open);
}

#[test]
fn a_defect_survives_a_json_round_trip_unchanged() {
    let mut claimed = open();
    claimed.claims.push(FixClaim {
        link: code("a.rs", "abcdef0"),
        by: Role::Fixer,
        at: at(WRITTEN + 1),
    });
    for defect in [
        open(),
        claimed,
        closed(DefectStatus::Fixed, Role::Reviewer, None),
        closed(DefectStatus::Obsolete, HUMAN, Some("The module is gone.")),
        stored(|defect| {
            defect.severity = None;
            defect.effort = None;
            defect.evidence = None;
            defect.actor = None;
        }),
        written("t", "", vec![code("a", "abcdef0"), entity("MIL-0001")]).unwrap(),
    ] {
        let json = serde_json::to_string(&defect).unwrap();
        assert_eq!(serde_json::from_str::<Defect>(&json).unwrap(), defect);
        assert_eq!(defect.validate(), Ok(()));
    }
}

#[test]
fn json_with_a_value_outside_the_closed_lists_or_a_foreign_id_does_not_deserialize() {
    let value = serde_json::to_value(open()).unwrap();
    for (field, bad) in [
        ("severity", "urgent"),
        ("severity", "Critical"),
        ("severity", " high"),
        ("evidence", "read-only"),
        ("evidence", "Read only"),
        ("actor", "normal"),
        ("actor", "crafted "),
        ("effort", "xs"),
        ("effort", "huge"),
        ("id", "DEC-0001"),
        ("id", "DEF-0000"),
        ("status", "closed"),
    ] {
        let mut changed = value.clone();
        changed[field] = serde_json::json!(bad);
        assert!(
            serde_json::from_value::<Defect>(changed).is_err(),
            "{field}: {bad}"
        );
    }
    assert!(serde_json::from_value::<Defect>(value).is_ok());
}

#[test]
fn a_defect_with_none_of_its_four_properties_is_valid() {
    let defect = stored(|defect| {
        defect.severity = None;
        defect.effort = None;
        defect.evidence = None;
        defect.actor = None;
    });
    assert_eq!(defect.validate(), Ok(()));
    let mut json = serde_json::to_value(open()).unwrap();
    for field in ["severity", "effort", "evidence", "actor"] {
        json.as_object_mut().unwrap().remove(field);
    }
    let read: Defect = serde_json::from_value(json).unwrap();
    assert_eq!(read.severity, None);
    assert_eq!(read.effort, None);
    assert_eq!(read.evidence, None);
    assert_eq!(read.actor, None);
    assert_eq!(read.validate(), Ok(()));
}

fn note_error(defect: &Defect) -> NoteError {
    match issue(defect) {
        SnapshotIssue::Note { note, error } => {
            assert_eq!(note, EntityId::Defect(def()));
            error
        }
        other => panic!("not a note issue: {other:?}"),
    }
}

#[test]
fn a_stored_defect_that_breaks_a_rule_of_its_writing_is_invalid() {
    // Title.
    for title in ["", "  ", "a\nb", "a\u{1b}b"] {
        let defect = stored(|defect| defect.base.title = title.to_owned());
        assert!(
            matches!(
                note_error(&defect),
                NoteError::BlankLine { .. } | NoteError::LineControl { .. }
            ),
            "{title:?}"
        );
    }
    let defect = stored(|defect| defect.base.title = "a".repeat(121));
    assert!(matches!(note_error(&defect), NoteError::LineTooLong { .. }));
    assert_eq!(
        stored(|defect| defect.base.title = "é".repeat(120)).validate(),
        Ok(())
    );
    // Body.
    let defect = stored(|defect| defect.base.body = "a".repeat(2049));
    assert_eq!(note_error(&defect), NoteError::BodyTooLong { bytes: 2049 });
    assert_eq!(
        stored(|defect| defect.base.body = "a".repeat(2048)).validate(),
        Ok(())
    );
    for body in ["a\rb", "a\u{1b}b"] {
        let defect = stored(|defect| defect.base.body = body.to_owned());
        assert_eq!(note_error(&defect), NoteError::BodyControl);
    }
    // Author.
    let defect = stored(|defect| defect.base.author.session = None);
    assert_eq!(
        note_error(&defect),
        NoteError::AgentWithoutSession { role: Role::Coder }
    );
    let defect = stored(|defect| defect.base.author = human_with_session());
    assert!(matches!(
        note_error(&defect),
        NoteError::HumanWithSession { .. }
    ));
    assert_eq!(
        stored(|defect| defect.base.author = human()).validate(),
        Ok(())
    );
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
        let defect = stored(|defect| defect.base.links = links.clone());
        let error = note_error(&defect);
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
fn a_stored_defect_at_an_initiative_is_valid() {
    let defect = stored(|defect| defect.base.scope = NoteScope::Initiative(ini(1)));
    assert_eq!(defect.validate(), Ok(()));
    // The scope rules need the author's session and the moves: the entity alone accepts
    // every scope.
    for scope in [NoteScope::Project, NoteScope::Mission(mis(99))] {
        assert_eq!(
            stored(|defect| defect.base.scope = scope).validate(),
            Ok(())
        );
    }
}

#[test]
fn a_stored_defect_that_links_to_itself_is_invalid() {
    let defect = stored(|defect| {
        defect.base.links = vec![NoteLink::Entity(EntityId::Defect(def()))];
    });
    assert_eq!(
        note_error(&defect),
        NoteError::LinkToItself {
            note: EntityId::Defect(def())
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
        let defect =
            stored(|defect| defect.claims = vec![claim(code("a", "abcdef0"), by, WRITTEN + 1)]);
        assert_eq!(defect.validate(), Ok(()), "{by}");
    }
    for by in [Role::Author, Role::Reviewer, HUMAN] {
        let defect =
            stored(|defect| defect.claims = vec![claim(code("a", "abcdef0"), by, WRITTEN + 1)]);
        assert_eq!(
            issue(&defect),
            SnapshotIssue::NoteClaimRole {
                note: EntityId::Defect(def()),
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
        let defect =
            stored(|defect| defect.claims = vec![claim(link.clone(), Role::Coder, WRITTEN)]);
        assert_eq!(defect.validate(), Ok(()), "{link}");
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
    assert_eq!(refused.len(), 1 + 12);
    for link in refused {
        let defect =
            stored(|defect| defect.claims = vec![claim(link.clone(), Role::Coder, WRITTEN)]);
        assert_eq!(
            issue(&defect),
            SnapshotIssue::NoteClaimLink {
                note: EntityId::Defect(def()),
                link: link.clone()
            },
            "{link}"
        );
    }
    // A code link that breaks the link rules is refused as a link.
    let defect =
        stored(|defect| defect.claims = vec![claim(code("a", "abc"), Role::Coder, WRITTEN)]);
    assert!(matches!(
        issue(&defect),
        SnapshotIssue::Note {
            error: NoteError::LinkCommit { .. },
            ..
        }
    ));
}

#[test]
fn a_stored_time_before_the_time_written_is_invalid() {
    let defect = stored(|defect| {
        defect.claims = vec![claim(code("a", "abcdef0"), Role::Coder, WRITTEN - 1)];
    });
    assert_eq!(
        issue(&defect),
        SnapshotIssue::NoteBackwards {
            note: EntityId::Defect(def())
        }
    );
    let mut fixed = closed(DefectStatus::Fixed, Role::Reviewer, None);
    fixed.record.as_mut().unwrap().at = at(WRITTEN - 1);
    assert_eq!(
        issue(&fixed),
        SnapshotIssue::NoteBackwards {
            note: EntityId::Defect(def())
        }
    );
    // At the same second is not before.
    fixed.record.as_mut().unwrap().at = at(WRITTEN);
    assert_eq!(fixed.validate(), Ok(()));
}

#[test]
fn a_stored_status_and_its_record_agree() {
    let id = EntityId::Defect(def());
    assert_eq!(
        closed(DefectStatus::Fixed, Role::Reviewer, None).validate(),
        Ok(())
    );
    assert_eq!(closed(DefectStatus::Fixed, HUMAN, None).validate(), Ok(()));
    assert_eq!(
        closed(DefectStatus::Obsolete, Role::Reviewer, Some("Gone.")).validate(),
        Ok(())
    );
    // Open with a record.
    let defect = stored(|defect| {
        defect.record = Some(StatusRecord {
            by: Role::Reviewer,
            at: at(WRITTEN),
            reason: None,
        });
    });
    assert_eq!(issue(&defect), SnapshotIssue::NoteStatusRecord { note: id });
    // Fixed or obsolete without one.
    for status in [DefectStatus::Fixed, DefectStatus::Obsolete] {
        let defect = stored(|defect| defect.status = status);
        assert_eq!(issue(&defect), SnapshotIssue::NoteStatusRecord { note: id });
    }
    // A fixed defect has no reason: only an obsolete one does.
    assert_eq!(
        issue(&closed(DefectStatus::Fixed, Role::Reviewer, Some("why"))),
        SnapshotIssue::NoteStatusRecord { note: id }
    );
    // Set by a role other than the reviewer or the human.
    for status in [DefectStatus::Fixed, DefectStatus::Obsolete] {
        for by in [Role::Author, Role::Coder, Role::Fixer] {
            let reason = (status == DefectStatus::Obsolete).then_some("Gone.");
            assert_eq!(
                issue(&closed(status, by, reason)),
                SnapshotIssue::NoteRecordRole { note: id, role: by },
                "{status} by {by}"
            );
        }
    }
    // Obsolete without a reason, or with one that breaks the title's rules.
    assert_eq!(
        issue(&closed(DefectStatus::Obsolete, Role::Reviewer, None)),
        SnapshotIssue::NoteNoReason { note: id }
    );
    for reason in ["", "  ", "a\nb"] {
        assert!(
            matches!(
                issue(&closed(
                    DefectStatus::Obsolete,
                    Role::Reviewer,
                    Some(reason)
                )),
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
            DefectStatus::Obsolete,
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
    for defect in [
        stored(|defect| defect.base.title.clear()),
        stored(|defect| defect.status = DefectStatus::Fixed),
        stored(|defect| defect.claims = vec![claim(code("a", "abcdef0"), Role::Author, WRITTEN)]),
    ] {
        let text = issue(&defect).to_string();
        assert!(text.contains("DEF-0001"), "{text}");
        assert!(!text.contains('\n'), "{text}");
    }
}

// MIS-0075 milestone 3: who moves a defect's status.

const ALL_ROLES: [Role; 6] = [
    Role::Author,
    Role::Coder,
    Role::Reviewer,
    Role::Fixer,
    Role::Steward,
    HUMAN,
];

fn me() -> EntityId {
    EntityId::Defect(def())
}

fn claim_event(by: Role, link: NoteLink) -> DefectEvent {
    DefectEvent::FixClaimed {
        by,
        at: at(WRITTEN + 5),
        link,
    }
}

fn fixed_event(by: Role) -> DefectEvent {
    DefectEvent::Fixed {
        by,
        at: at(WRITTEN + 5),
    }
}

fn obsolete_event(by: Role, reason: &str) -> DefectEvent {
    DefectEvent::Obsoleted {
        by,
        at: at(WRITTEN + 5),
        reason: reason.to_owned(),
    }
}

fn moved_event(by: Role) -> DefectEvent {
    DefectEvent::MovedToProject {
        by,
        at: at(WRITTEN + 5),
    }
}

fn a_commit() -> NoteLink {
    code("crates/a.rs", "abcdef0")
}

/// Applies `event` and checks the result still passes `validate`.
fn applied(defect: &Defect, event: &DefectEvent) -> Defect {
    let next = defect.apply(event).unwrap();
    assert_eq!(next.validate(), Ok(()), "{event:?}");
    next
}

#[test]
fn a_fix_claim_is_accepted_from_a_coder_or_a_fixer_only() {
    for by in ALL_ROLES {
        let result = open().apply(&claim_event(by, a_commit()));
        if matches!(by, Role::Coder | Role::Fixer) {
            let defect = result.unwrap();
            assert_eq!(defect.status, DefectStatus::Open, "{by}");
            assert_eq!(
                defect.claims,
                [FixClaim {
                    link: a_commit(),
                    by,
                    at: at(WRITTEN + 5)
                }]
            );
            assert_eq!(defect.record, None);
            assert_eq!(defect.validate(), Ok(()));
        } else {
            assert!(
                matches!(result, Err(Refusal::NoteRole { note, role, .. }) if note == me() && role == by),
                "{by}: {result:?}"
            );
        }
    }
}

#[test]
fn a_fix_claim_links_code_a_fix_item_or_a_milestone() {
    for link in [a_commit(), entity("FIX-0002"), entity("MIL-0003")] {
        let defect = open()
            .apply(&claim_event(Role::Coder, link.clone()))
            .unwrap();
        assert_eq!(defect.claims[0].link, link);
        assert_eq!(defect.status, DefectStatus::Open);
    }
    let mut refused = vec![NoteLink::Drive {
        drive: DriveId::new(1),
        path: "a.md".to_owned(),
    }];
    for kind in EntityKind::ALL {
        if !matches!(kind, EntityKind::Fix | EntityKind::Milestone) {
            refused.push(entity(&format!("{}-0001", kind.prefix())));
        }
    }
    assert_eq!(refused.len(), 13);
    for link in refused {
        assert_eq!(
            open().apply(&claim_event(Role::Fixer, link.clone())),
            Err(Refusal::NoteClaimLink {
                note: me(),
                link: link.clone()
            }),
            "{link}"
        );
    }
    // A code link that breaks the link rules is refused as a link.
    for bad in [
        code("a", "abcdef"),
        code("/a", "abcdef0"),
        code("a/../b", "abcdef0"),
    ] {
        assert!(
            matches!(
                open().apply(&claim_event(Role::Coder, bad.clone())),
                Err(Refusal::NoteLinkRefused { note, .. }) if note == me()
            ),
            "{bad}"
        );
    }
}

#[test]
fn a_defect_can_be_claimed_more_than_once() {
    let defect = applied(&open(), &claim_event(Role::Coder, a_commit()));
    let defect = applied(&defect, &claim_event(Role::Fixer, entity("FIX-0001")));
    assert_eq!(defect.claims.len(), 2);
}

#[test]
fn fixed_obsolete_and_moved_to_project_are_accepted_from_a_reviewer_or_the_human_only() {
    for by in ALL_ROLES {
        let allowed = matches!(by, Role::Reviewer | HUMAN);
        for event in [
            fixed_event(by),
            obsolete_event(by, "The module is gone."),
            moved_event(by),
        ] {
            let result = open().apply(&event);
            if allowed {
                let defect = result.unwrap();
                assert_eq!(defect.validate(), Ok(()), "{event:?}");
            } else {
                assert!(
                    matches!(result, Err(Refusal::NoteRole { note, role, .. }) if note == me() && role == by),
                    "{event:?}: {result:?}"
                );
            }
        }
    }
}

#[test]
fn each_event_sets_what_it_says() {
    let fixed = applied(&open(), &fixed_event(Role::Reviewer));
    assert_eq!(fixed.status, DefectStatus::Fixed);
    assert_eq!(
        fixed.record,
        Some(StatusRecord {
            by: Role::Reviewer,
            at: at(WRITTEN + 5),
            reason: None
        })
    );
    let obsolete = applied(&open(), &obsolete_event(HUMAN, "Superseded by DEC-0050."));
    assert_eq!(obsolete.status, DefectStatus::Obsolete);
    assert_eq!(
        obsolete.record,
        Some(StatusRecord {
            by: HUMAN,
            at: at(WRITTEN + 5),
            reason: Some("Superseded by DEC-0050.".to_owned())
        })
    );
    let moved = applied(&open(), &moved_event(Role::Reviewer));
    assert_eq!(moved.base.scope, NoteScope::Project);
    assert_eq!(moved.status, DefectStatus::Open);
    assert_eq!(moved.record, None);
    assert_eq!(moved.base.author, open().base.author);
}

#[test]
fn an_obsolete_reason_follows_the_title_rules() {
    for reason in ["", "   ", "a\nb", "a\rb", "a\u{1b}b"] {
        assert!(
            matches!(
                open().apply(&obsolete_event(Role::Reviewer, reason)),
                Err(Refusal::NoteReason { note, .. }) if note == me()
            ),
            "{reason:?}"
        );
    }
    assert!(matches!(
        open().apply(&obsolete_event(Role::Reviewer, &"a".repeat(121))),
        Err(Refusal::NoteReason {
            error: NoteError::LineTooLong { chars: 121, .. },
            ..
        })
    ));
    assert!(
        open()
            .apply(&obsolete_event(Role::Reviewer, &"é".repeat(120)))
            .is_ok()
    );
}

#[test]
fn moving_a_project_defect_to_the_project_is_refused() {
    let project = stored(|defect| defect.base.scope = NoteScope::Project);
    assert_eq!(
        project.apply(&moved_event(Role::Reviewer)),
        Err(Refusal::NoteAlreadyProject { note: me() })
    );
    for scope in [NoteScope::Mission(mis(7)), NoteScope::Mission(mis(1))] {
        let defect = stored(|defect| defect.base.scope = scope);
        assert_eq!(
            applied(&defect, &moved_event(HUMAN)).base.scope,
            NoteScope::Project
        );
    }
}

fn every_event() -> Vec<DefectEvent> {
    vec![
        claim_event(Role::Coder, a_commit()),
        fixed_event(Role::Reviewer),
        obsolete_event(Role::Reviewer, "Gone."),
        moved_event(Role::Reviewer),
    ]
}

#[test]
fn only_an_open_defect_is_claimed_fixed_or_made_obsolete_and_a_move_is_always_allowed() {
    let fixed = closed(DefectStatus::Fixed, Role::Reviewer, None);
    let obsolete = closed(DefectStatus::Obsolete, HUMAN, Some("Gone."));
    for (defect, status) in [(fixed, "fixed"), (obsolete, "obsolete")] {
        for event in every_event() {
            let result = defect.apply(&event);
            match event {
                DefectEvent::MovedToProject { .. } => {
                    let moved = result.unwrap();
                    assert_eq!(moved.base.scope, NoteScope::Project, "{status}");
                    // The status and its record are kept.
                    assert_eq!(moved.status, defect.status);
                    assert_eq!(moved.record, defect.record);
                    assert_eq!(moved.validate(), Ok(()));
                }
                DefectEvent::FixClaimed { .. }
                | DefectEvent::Fixed { .. }
                | DefectEvent::Obsoleted { .. } => {
                    assert!(
                        matches!(result, Err(Refusal::NoteNotOpen { note, .. }) if note == me()),
                        "{status} {event:?}: {result:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn an_event_before_the_time_written_is_refused_and_the_same_second_is_not() {
    let before = at(WRITTEN - 1);
    for event in [
        DefectEvent::FixClaimed {
            by: Role::Coder,
            at: before,
            link: a_commit(),
        },
        DefectEvent::Fixed {
            by: Role::Reviewer,
            at: before,
        },
        DefectEvent::Obsoleted {
            by: Role::Reviewer,
            at: before,
            reason: "Gone.".to_owned(),
        },
        DefectEvent::MovedToProject {
            by: Role::Reviewer,
            at: before,
        },
    ] {
        assert_eq!(
            open().apply(&event),
            Err(Refusal::NoteBackwards {
                note: me(),
                at: before,
                written: at(WRITTEN)
            }),
            "{event:?}"
        );
    }
    let same = DefectEvent::Fixed {
        by: Role::Reviewer,
        at: at(WRITTEN),
    };
    assert!(open().apply(&same).is_ok());
}

#[test]
fn a_refused_event_leaves_the_defect_as_it_was() {
    let defect = applied(&open(), &claim_event(Role::Coder, a_commit()));
    let before = defect.clone();
    for event in [
        fixed_event(Role::Coder),
        obsolete_event(Role::Reviewer, ""),
        claim_event(Role::Reviewer, a_commit()),
    ] {
        assert!(defect.apply(&event).is_err());
        assert_eq!(defect, before);
    }
}

#[test]
fn replaying_a_claim_then_a_fix_gives_a_fixed_defect_that_validates() {
    let events = [
        claim_event(Role::Fixer, entity("FIX-0001")),
        DefectEvent::Fixed {
            by: Role::Reviewer,
            at: at(WRITTEN + 20),
        },
    ];
    let defect = open().replay(&events).unwrap();
    assert_eq!(defect.status, DefectStatus::Fixed);
    assert_eq!(defect.claims.len(), 1);
    assert_eq!(defect.validate(), Ok(()));
    // The claim cannot follow the fix.
    let wrong = [events[1].clone(), events[0].clone()];
    assert!(matches!(
        open().replay(&wrong),
        Err(Refusal::NoteNotOpen { .. })
    ));
}

#[test]
fn refusals_name_the_note_the_role_and_the_event_on_one_line() {
    let refusal = open().apply(&fixed_event(Role::Coder)).unwrap_err();
    let text = refusal.to_string();
    assert!(text.contains("DEF-0001"), "{text}");
    assert!(text.contains("coder"), "{text}");
    assert!(!text.contains('\n'), "{text}");
    let refusal = closed(DefectStatus::Fixed, HUMAN, None)
        .apply(&fixed_event(Role::Reviewer))
        .unwrap_err();
    let text = refusal.to_string();
    assert!(
        text.contains("DEF-0001") && text.contains("fixed"),
        "{text}"
    );
}

// MIS-0091 milestone 1: the steward writes no note of any type (DEC-0051).
#[test]
fn a_steward_writes_no_defect_at_the_project_a_mission_or_an_initiative() {
    let role = Role::Steward;
    // A steward's session has no mission; a place given anyway changes nothing.
    for place in [None, place(7), placed(7, 1)] {
        let refused = |scope: NoteScope| {
            let place = place;
            Defect::write(
                def(),
                "t",
                "",
                scope,
                agent(Role::Steward),
                place,
                vec![],
                Severity::High,
                Effort::M,
                Evidence::Reproduced,
                Actor::NormalUse,
                at(WRITTEN),
            )
            .unwrap_err()
        };
        assert_eq!(
            refused(NoteScope::Project),
            NoteError::ProjectScope { role }
        );
        assert_eq!(
            refused(NoteScope::Mission(mis(7))),
            NoteError::NotItsMission {
                role,
                mission: mis(7)
            }
        );
        assert_eq!(
            refused(NoteScope::Initiative(ini(1))),
            NoteError::NotItsInitiative {
                role,
                initiative: ini(1)
            }
        );
    }
}
