//! MIS-0074 milestone 2: the note base and its property values.

use super::*;
use crate::id::{DecisionId, FixId, MilestoneId, QuestionId};
use crate::role::HumanForm;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const AGENTS: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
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

fn drive(path: &str) -> NoteLink {
    NoteLink::Drive {
        drive: DriveId::new(1),
        path: path.to_owned(),
    }
}

fn base(
    title: &str,
    body: &str,
    scope: NoteScope,
    author: NoteAuthor,
    mission: Option<SessionPlace>,
    links: Vec<NoteLink>,
) -> Result<NoteBase, NoteError> {
    NoteBase::new(title, body, scope, author, mission, links, at(100))
}

fn plain(title: &str, body: &str, links: Vec<NoteLink>) -> Result<NoteBase, NoteError> {
    base(
        title,
        body,
        NoteScope::Mission(mis(7)),
        agent(Role::Coder),
        place(7),
        links,
    )
}

#[test]
fn a_note_is_written_with_its_fields() {
    let links = vec![
        code("crates/a.rs", "abcdef0"),
        drive("notes/a.md"),
        NoteLink::Entity(EntityId::Decision(DecisionId::new(46))),
    ];
    let note = plain("A title", "A body\nover two lines", links.clone()).unwrap();
    assert_eq!(note.title, "A title");
    assert_eq!(note.body, "A body\nover two lines");
    assert_eq!(note.scope, NoteScope::Mission(mis(7)));
    assert_eq!(note.author, agent(Role::Coder));
    assert_eq!(note.links, links);
    assert_eq!(note.written_at, at(100));
}

#[test]
fn a_title_is_one_non_blank_line_of_at_most_120_characters() {
    for blank in ["", " ", "   ", "\t", " \u{a0} "] {
        assert!(
            matches!(
                plain(blank, "", vec![]),
                Err(NoteError::BlankLine { field: "title" })
            ),
            "{blank:?}"
        );
    }
    for control in ["a\nb", "a\rb", "a\tb", "a\u{1b}b", "\u{85}x", "x\n"] {
        assert!(
            matches!(
                plain(control, "", vec![]),
                Err(NoteError::LineControl { field: "title" })
            ),
            "{control:?}"
        );
    }
    assert!(plain(&"a".repeat(120), "", vec![]).is_ok());
    assert!(plain(&"é".repeat(120), "", vec![]).is_ok());
    assert!(plain(&"日".repeat(120), "", vec![]).is_ok());
    for long in ["a".repeat(121), "é".repeat(121)] {
        assert_eq!(
            plain(&long, "", vec![]).unwrap_err(),
            NoteError::LineTooLong {
                field: "title",
                chars: 121,
                max: 120
            }
        );
    }
}

#[test]
fn a_body_is_at_most_2048_bytes_with_no_control_character_but_a_line_break_and_a_tab() {
    assert_eq!(MAX_BODY_BYTES, 2048);
    assert!(plain("t", "", vec![]).is_ok());
    assert!(plain("t", &"a".repeat(2048), vec![]).is_ok());
    assert_eq!(
        plain("t", &"a".repeat(2049), vec![]).unwrap_err(),
        NoteError::BodyTooLong { bytes: 2049 }
    );
    // Bytes, not characters: 1024 two-byte characters fit, 1025 do not.
    assert!(plain("t", &"é".repeat(1024), vec![]).is_ok());
    assert_eq!(
        plain("t", &"é".repeat(1025), vec![]).unwrap_err(),
        NoteError::BodyTooLong { bytes: 2050 }
    );
    assert!(plain("t", "a\nb\tc\n", vec![]).is_ok());
    for control in ["a\rb", "a\u{1b}b", "\u{0}", "a\u{85}b", "a\r\nb"] {
        assert_eq!(
            plain("t", control, vec![]).unwrap_err(),
            NoteError::BodyControl,
            "{control:?}"
        );
    }
}

#[test]
fn an_agent_has_a_session_and_the_human_has_none() {
    for role in AGENTS {
        assert_eq!(agent(role).check(), Ok(()), "{role}");
        let without = NoteAuthor {
            role,
            session: None,
        };
        assert_eq!(
            without.check(),
            Err(NoteError::AgentWithoutSession { role })
        );
        assert_eq!(
            base(
                "t",
                "",
                NoteScope::Mission(mis(7)),
                without,
                place(7),
                vec![]
            )
            .unwrap_err(),
            NoteError::AgentWithoutSession { role }
        );
    }
    assert_eq!(human().check(), Ok(()));
    let with = NoteAuthor {
        role: HUMAN,
        session: Some(SessionId::new(1)),
    };
    assert_eq!(
        with.check(),
        Err(NoteError::HumanWithSession {
            session: SessionId::new(1)
        })
    );
    assert_eq!(
        base("t", "", NoteScope::Project, with, None, vec![]).unwrap_err(),
        NoteError::HumanWithSession {
            session: SessionId::new(1)
        }
    );
}

#[test]
fn a_code_or_drive_path_passes_the_path_rules() {
    for (path, issue) in [
        ("", PathIssue::Empty),
        ("/a/b", PathIssue::Absolute),
        ("a/../b", PathIssue::Parent),
        ("..", PathIssue::Parent),
        ("a/./b", PathIssue::CurrentDir),
        (".", PathIssue::CurrentDir),
        ("a//b", PathIssue::EmptySegment),
        ("a/", PathIssue::EmptySegment),
    ] {
        for link in [code(path, "abcdef0"), drive(path)] {
            assert_eq!(
                plain("t", "", vec![link]).unwrap_err(),
                NoteError::LinkPath {
                    position: 1,
                    path: path.to_owned(),
                    issue
                },
                "{path:?}"
            );
        }
    }
    for path in ["a", "a/b.rs", "dir/.hidden", "a/b/c/d.md"] {
        assert!(
            plain("t", "", vec![code(path, "abcdef0")]).is_ok(),
            "{path}"
        );
        assert!(plain("t", "", vec![drive(path)]).is_ok(), "{path}");
    }
}

#[test]
fn a_commit_is_7_to_64_lowercase_hex_digits() {
    for commit in [
        "a".repeat(7),
        "0123456".to_owned(),
        "a".repeat(40),
        "f".repeat(64),
    ] {
        assert!(
            plain("t", "", vec![code("a", &commit)]).is_ok(),
            "{commit} of {}",
            commit.len()
        );
    }
    for commit in [
        "a".repeat(6),
        "a".repeat(65),
        String::new(),
        "ABCDEF0".to_owned(),
        "abcdefA".to_owned(),
        "abcdefg".to_owned(),
        "abcde f".to_owned(),
        " abcdef0".to_owned(),
        "abcdef0\n".to_owned(),
    ] {
        assert_eq!(
            plain("t", "", vec![code("a", &commit)]).unwrap_err(),
            NoteError::LinkCommit {
                position: 1,
                commit: commit.clone()
            },
            "{commit:?}"
        );
    }
}

#[test]
fn two_equal_links_are_refused_and_equal_means_the_same_target() {
    let entity = NoteLink::Entity(EntityId::Question(QuestionId::new(2)));
    for link in [code("a", "abcdef0"), drive("a"), entity.clone()] {
        assert_eq!(
            plain("t", "", vec![link.clone(), link.clone()]).unwrap_err(),
            NoteError::SameLinks {
                first: 1,
                second: 2
            }
        );
    }
    // Apart, in the middle of others, reported by position.
    assert_eq!(
        plain(
            "t",
            "",
            vec![drive("x"), entity.clone(), drive("y"), entity.clone()]
        )
        .unwrap_err(),
        NoteError::SameLinks {
            first: 2,
            second: 4
        }
    );
    // Different commit, different drive, different path, different kind: all distinct.
    let other_drive = NoteLink::Drive {
        drive: DriveId::new(2),
        path: "a".to_owned(),
    };
    assert!(
        plain(
            "t",
            "",
            vec![
                code("a", "abcdef0"),
                code("a", "abcdef1"),
                code("b", "abcdef0"),
                drive("a"),
                other_drive,
                entity,
                NoteLink::Entity(EntityId::Fix(FixId::new(2))),
            ]
        )
        .is_ok()
    );
}

#[test]
fn any_entity_kind_can_be_linked() {
    for text in [
        "MIS-0001", "MIL-0001", "FIX-0001", "DEC-0001", "DRV-0001", "SES-0001", "QST-0001",
    ] {
        let id: EntityId = text.parse().unwrap();
        assert!(plain("t", "", vec![NoteLink::Entity(id)]).is_ok(), "{text}");
    }
}

#[test]
fn the_base_refuses_a_link_to_the_note_itself() {
    let me = EntityId::Milestone(MilestoneId::new(9));
    let linked = plain("t", "", vec![NoteLink::Entity(me)]).unwrap();
    assert_eq!(
        linked.check_not_linked_to(me),
        Err(NoteError::LinkToItself { note: me })
    );
    let other = EntityId::Milestone(MilestoneId::new(10));
    assert_eq!(linked.check_not_linked_to(other), Ok(()));
    let unlinked = plain("t", "", vec![]).unwrap();
    assert_eq!(unlinked.check_not_linked_to(me), Ok(()));
}

#[test]
fn every_priority_parses_prints_and_serializes_as_its_text() {
    assert_eq!(Priority::ALL.len(), 4);
    for (priority, text) in [
        (Priority::Urgent, "urgent"),
        (Priority::High, "high"),
        (Priority::Medium, "medium"),
        (Priority::Low, "low"),
    ] {
        assert_eq!(text.parse::<Priority>().unwrap(), priority);
        assert_eq!(priority.as_str(), text);
        assert_eq!(priority.to_string(), text);
        let json = serde_json::to_string(&priority).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Priority>(&json).unwrap(), priority);
    }
}

#[test]
fn every_effort_parses_prints_and_serializes_as_its_text() {
    assert_eq!(Effort::ALL.len(), 5);
    for (effort, text) in [
        (Effort::Xs, "XS"),
        (Effort::S, "S"),
        (Effort::M, "M"),
        (Effort::L, "L"),
        (Effort::Xl, "XL"),
    ] {
        assert_eq!(text.parse::<Effort>().unwrap(), effort);
        assert_eq!(effort.as_str(), text);
        assert_eq!(effort.to_string(), text);
        let json = serde_json::to_string(&effort).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Effort>(&json).unwrap(), effort);
    }
}

#[test]
fn a_property_value_outside_the_closed_list_is_refused() {
    for bad in [
        "huge", "critical", "", " high", "high ", "High", "URGENT", "normal", "xs",
    ] {
        assert_eq!(
            bad.parse::<Priority>(),
            Err(NoteError::UnknownPriority {
                input: bad.to_owned()
            }),
            "{bad:?}"
        );
        assert!(
            serde_json::from_str::<Priority>(&serde_json::to_string(bad).unwrap()).is_err(),
            "{bad:?}"
        );
    }
    for bad in [
        "xs", "Xs", "huge", "", " S", "S ", "XXL", "XXS", "m", "urgent",
    ] {
        assert_eq!(
            bad.parse::<Effort>(),
            Err(NoteError::UnknownEffort {
                input: bad.to_owned()
            }),
            "{bad:?}"
        );
        assert!(
            serde_json::from_str::<Effort>(&serde_json::to_string(bad).unwrap()).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn an_agent_writes_at_its_own_mission_and_never_at_another() {
    for role in AGENTS {
        assert!(
            base(
                "t",
                "",
                NoteScope::Mission(mis(7)),
                agent(role),
                place(7),
                vec![]
            )
            .is_ok(),
            "{role}"
        );
        assert_eq!(
            base(
                "t",
                "",
                NoteScope::Mission(mis(8)),
                agent(role),
                place(7),
                vec![]
            )
            .unwrap_err(),
            NoteError::NotItsMission {
                role,
                mission: mis(8)
            },
            "{role}"
        );
    }
}

#[test]
fn the_human_writes_at_any_mission() {
    for mission in [1, 7, 8] {
        assert!(
            base(
                "t",
                "",
                NoteScope::Mission(mis(mission)),
                human(),
                None,
                vec![]
            )
            .is_ok()
        );
    }
}

#[test]
fn the_project_scope_is_for_the_reviewer_and_the_human() {
    for role in [Role::Reviewer, HUMAN] {
        let author = if role.is_human() {
            human()
        } else {
            agent(role)
        };
        assert!(
            base("t", "", NoteScope::Project, author, place(7), vec![]).is_ok(),
            "{role}"
        );
    }
    for role in [Role::Author, Role::Coder, Role::Fixer] {
        assert_eq!(
            base("t", "", NoteScope::Project, agent(role), place(7), vec![]).unwrap_err(),
            NoteError::ProjectScope { role },
            "{role}"
        );
    }
}

#[test]
fn the_human_and_an_agent_at_its_missions_initiative_write_at_an_initiative() {
    let at_ini = |author: NoteAuthor, place: Option<SessionPlace>, initiative: u32| {
        base(
            "t",
            "",
            NoteScope::Initiative(ini(initiative)),
            author,
            place,
            vec![],
        )
    };
    assert!(at_ini(human(), None, 1).is_ok());
    assert!(at_ini(human(), None, 2).is_ok());
    for role in AGENTS {
        assert!(at_ini(agent(role), placed(7, 1), 1).is_ok(), "{role}");
        for (place, initiative) in [
            (placed(7, 2), 1),
            (placed(7, 1), 2),
            (place(7), 1),
            (None, 1),
        ] {
            assert_eq!(
                at_ini(agent(role), place, initiative).unwrap_err(),
                NoteError::NotItsInitiative {
                    role,
                    initiative: ini(initiative)
                },
                "{role}"
            );
        }
    }
}

#[test]
fn check_scope_gives_each_author_the_answer_it_had_at_the_project_and_at_a_mission() {
    for place in [place(7), placed(7, 1)] {
        for role in AGENTS {
            let author = agent(role);
            assert_eq!(
                check_scope(&author, place, &NoteScope::Mission(mis(7))),
                Ok(())
            );
            assert_eq!(
                check_scope(&author, place, &NoteScope::Mission(mis(8))),
                Err(NoteError::NotItsMission {
                    role,
                    mission: mis(8)
                })
            );
            let at_project = check_scope(&author, place, &NoteScope::Project);
            if role == Role::Reviewer {
                assert_eq!(at_project, Ok(()));
            } else {
                assert_eq!(at_project, Err(NoteError::ProjectScope { role }));
            }
        }
    }
    assert_eq!(check_scope(&human(), None, &NoteScope::Project), Ok(()));
    assert_eq!(
        check_scope(&human(), None, &NoteScope::Mission(mis(8))),
        Ok(())
    );
}

#[test]
fn an_agent_whose_session_has_no_mission_writes_at_no_mission() {
    assert_eq!(
        base(
            "t",
            "",
            NoteScope::Mission(mis(7)),
            agent(Role::Coder),
            None,
            vec![]
        )
        .unwrap_err(),
        NoteError::NotItsMission {
            role: Role::Coder,
            mission: mis(7)
        }
    );
}

#[test]
fn the_scopes_and_links_are_written_as_snake_case_text() {
    assert_eq!(
        serde_json::to_string(&NoteScope::Project).unwrap(),
        "\"project\""
    );
    assert_eq!(
        serde_json::to_string(&NoteScope::Initiative(ini(1))).unwrap(),
        "{\"initiative\":\"INI-0001\"}"
    );
    for scope in [
        NoteScope::Project,
        NoteScope::Mission(mis(3)),
        NoteScope::Initiative(ini(1)),
    ] {
        let json = serde_json::to_string(&scope).unwrap();
        assert_eq!(serde_json::from_str::<NoteScope>(&json).unwrap(), scope);
    }
    let note = plain(
        "t",
        "b",
        vec![
            code("a", "abcdef0"),
            drive("p"),
            NoteLink::Entity(EntityId::Mission(mis(1))),
        ],
    )
    .unwrap();
    let json = serde_json::to_string(&note).unwrap();
    assert_eq!(serde_json::from_str::<NoteBase>(&json).unwrap(), note);
}

/// MIS-0075 milestone 2.
#[test]
fn every_severity_evidence_and_actor_parses_prints_and_serializes_as_its_text() {
    assert_eq!(Severity::ALL.len(), 4);
    for (value, text) in [
        (Severity::Critical, "critical"),
        (Severity::High, "high"),
        (Severity::Medium, "medium"),
        (Severity::Low, "low"),
    ] {
        assert_eq!(text.parse::<Severity>().unwrap(), value);
        assert_eq!(value.as_str(), text);
        assert_eq!(value.to_string(), text);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Severity>(&json).unwrap(), value);
    }
    assert_eq!(Evidence::ALL.len(), 2);
    for (value, text) in [
        (Evidence::Reproduced, "reproduced"),
        (Evidence::ReadOnly, "read only"),
    ] {
        assert_eq!(text.parse::<Evidence>().unwrap(), value);
        assert_eq!(value.as_str(), text);
        assert_eq!(value.to_string(), text);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Evidence>(&json).unwrap(), value);
    }
    assert_eq!(Actor::ALL.len(), 3);
    for (value, text) in [
        (Actor::NormalUse, "normal use"),
        (Actor::PlausibleMisuse, "plausible misuse"),
        (Actor::Crafted, "crafted"),
    ] {
        assert_eq!(text.parse::<Actor>().unwrap(), value);
        assert_eq!(value.as_str(), text);
        assert_eq!(value.to_string(), text);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Actor>(&json).unwrap(), value);
    }
}

#[test]
fn a_severity_outside_the_closed_list_is_refused() {
    for bad in [
        "Critical", "urgent", "", " high", "high ", "HIGH", "med", "normal",
    ] {
        assert_eq!(
            bad.parse::<Severity>(),
            Err(NoteError::UnknownSeverity {
                input: bad.to_owned()
            }),
            "{bad:?}"
        );
        assert!(
            serde_json::from_str::<Severity>(&serde_json::to_string(bad).unwrap()).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn an_evidence_outside_the_closed_list_is_refused() {
    for bad in [
        "read-only",
        "read_only",
        "readonly",
        "Read only",
        "read  only",
        "read only ",
        " read only",
        "Reproduced",
        "reproduce",
        "",
    ] {
        assert_eq!(
            bad.parse::<Evidence>(),
            Err(NoteError::UnknownEvidence {
                input: bad.to_owned()
            }),
            "{bad:?}"
        );
        assert!(
            serde_json::from_str::<Evidence>(&serde_json::to_string(bad).unwrap()).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn an_actor_outside_the_closed_list_is_refused() {
    for bad in [
        "normal",
        "normal-use",
        "normal_use",
        "normaluse",
        "Normal use",
        "normal  use",
        "plausible",
        "plausible-misuse",
        "plausible_misuse",
        "Crafted",
        " crafted",
        "crafted ",
        "",
    ] {
        assert_eq!(
            bad.parse::<Actor>(),
            Err(NoteError::UnknownActor {
                input: bad.to_owned()
            }),
            "{bad:?}"
        );
        assert!(
            serde_json::from_str::<Actor>(&serde_json::to_string(bad).unwrap()).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn each_refusal_of_a_value_lists_the_accepted_values() {
    let severity = "x".parse::<Severity>().unwrap_err().to_string();
    for text in ["critical", "high", "medium", "low"] {
        assert!(severity.contains(text), "{severity}");
    }
    let evidence = "x".parse::<Evidence>().unwrap_err().to_string();
    for text in ["reproduced", "read only"] {
        assert!(evidence.contains(text), "{evidence}");
    }
    let actor = "x".parse::<Actor>().unwrap_err().to_string();
    for text in ["normal use", "plausible misuse", "crafted"] {
        assert!(actor.contains(text), "{actor}");
    }
}

#[test]
fn a_line_refuses_the_unicode_line_and_paragraph_separators_and_accepts_a_space() {
    for separator in ["t\u{2028}x", "t\u{2029}x", "title\u{2029}", "\u{2028}x"] {
        assert_eq!(
            check_line("title", separator),
            Err(NoteError::LineControl { field: "title" }),
            "{separator:?}"
        );
    }
    assert_eq!(
        check_line("reason", "t\u{2029}x"),
        Err(NoteError::LineControl { field: "reason" })
    );
    assert_eq!(check_line("title", "t x"), Ok(()));
}

// MIS-0091 milestone 1: the steward has no mission and no project-scope note (DEC-0051).
#[test]
fn a_steward_writes_no_base_at_any_scope_whatever_place_it_is_given() {
    let role = Role::Steward;
    for place in [None, place(7), placed(7, 1)] {
        let refused = |scope| base("t", "", scope, agent(role), place, vec![]).unwrap_err();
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
