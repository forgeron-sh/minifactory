//! MIS-0083 milestone 1: the initiative entity, its life cycle and its content rules.

use super::*;
use crate::flow::{parse_state, state_names};
use crate::id::{EntityKind, NumberedId};

fn ini() -> InitiativeId {
    InitiativeId::new(1)
}

fn draft() -> Initiative {
    Initiative::new(
        ini(),
        "Typed notes",
        "Notes keep their kind.\nThey are read by type.",
    )
    .unwrap()
}

const STATUSES: [InitiativeStatus; 4] = [
    InitiativeStatus::Draft,
    InitiativeStatus::Active,
    InitiativeStatus::Done,
    InitiativeStatus::Abandoned,
];

fn events() -> [InitiativeEvent; 3] {
    [
        InitiativeEvent::Activated { initiative: ini() },
        InitiativeEvent::Done { initiative: ini() },
        InitiativeEvent::Abandoned { initiative: ini() },
    ]
}

fn in_status(status: InitiativeStatus) -> Initiative {
    Initiative { status, ..draft() }
}

/// The only three pairs the life cycle allows.
fn allowed(status: InitiativeStatus, event: &InitiativeEvent) -> bool {
    matches!(
        (status, event),
        (InitiativeStatus::Draft, InitiativeEvent::Activated { .. })
            | (InitiativeStatus::Active, InitiativeEvent::Done { .. })
            | (
                InitiativeStatus::Draft | InitiativeStatus::Active,
                InitiativeEvent::Abandoned { .. }
            )
    )
}

#[test]
fn a_new_initiative_is_a_draft() {
    let initiative = draft();
    assert_eq!(initiative.status, InitiativeStatus::Draft);
    assert_eq!(initiative.id, ini());
    assert_eq!(initiative.title, "Typed notes");
    assert_eq!(
        initiative.goal,
        "Notes keep their kind.\nThey are read by type."
    );
}

#[test]
fn the_statuses_are_written_as_their_words() {
    for (status, word) in STATUSES
        .into_iter()
        .zip(["draft", "active", "done", "abandoned"])
    {
        assert_eq!(status.as_str(), word);
        assert_eq!(status.to_string(), word);
        assert_eq!(
            serde_json::to_string(&status).unwrap(),
            format!("\"{word}\"")
        );
    }
}

#[test]
fn each_event_is_accepted_or_refused_on_each_status() {
    let mut accepted = 0;
    let mut refused = 0;
    for status in STATUSES {
        for event in events() {
            let result = in_status(status).apply(&event);
            if allowed(status, &event) {
                accepted += 1;
                assert_eq!(
                    result,
                    Ok(in_status(event.status())),
                    "{status} then {event:?}"
                );
            } else {
                refused += 1;
                assert_eq!(
                    result,
                    Err(Refusal::InitiativeOutOfOrder {
                        initiative: ini(),
                        status,
                        got: event.status(),
                    }),
                    "{status} then {event:?}"
                );
            }
        }
    }
    assert_eq!((accepted, refused), (4, 8));
}

#[test]
fn an_event_gives_the_status_of_its_word() {
    let [activated, done, abandoned] = events();
    assert_eq!(activated.status(), InitiativeStatus::Active);
    assert_eq!(done.status(), InitiativeStatus::Done);
    assert_eq!(abandoned.status(), InitiativeStatus::Abandoned);
    for event in events() {
        assert_eq!(event.initiative(), ini());
    }
}

#[test]
fn an_event_of_another_initiative_is_refused_on_every_status() {
    let other = InitiativeId::new(2);
    for status in STATUSES {
        for event in [
            InitiativeEvent::Activated { initiative: other },
            InitiativeEvent::Done { initiative: other },
            InitiativeEvent::Abandoned { initiative: other },
        ] {
            assert_eq!(
                in_status(status).apply(&event),
                Err(Refusal::OtherInitiative {
                    expected: ini(),
                    got: other,
                }),
                "{status} then {event:?}"
            );
        }
    }
}

#[test]
fn an_event_changes_the_status_and_nothing_else() {
    let after = draft()
        .apply(&InitiativeEvent::Activated { initiative: ini() })
        .unwrap();
    assert_eq!(after.title, draft().title);
    assert_eq!(after.goal, draft().goal);
    assert_eq!(after.id, ini());
}

#[test]
fn a_replay_folds_the_events_in_order() {
    let [activated, done, _] = events();
    let replayed = draft().replay(&[activated.clone(), done]).unwrap();
    assert_eq!(replayed.status, InitiativeStatus::Done);
    // A done initiative takes nothing more.
    let refused = draft().replay(&[
        activated,
        InitiativeEvent::Done { initiative: ini() },
        InitiativeEvent::Abandoned { initiative: ini() },
    ]);
    assert!(matches!(
        refused,
        Err(Refusal::InitiativeOutOfOrder {
            status: InitiativeStatus::Done,
            got: InitiativeStatus::Abandoned,
            ..
        })
    ));
}

#[test]
fn the_title_is_one_line_of_at_most_120_characters() {
    let goal = "A goal.";
    assert!(Initiative::new(ini(), "t".repeat(120), goal).is_ok());
    // 120 characters that take more than 120 bytes.
    assert!(Initiative::new(ini(), "é".repeat(120), goal).is_ok());
    for (title, field) in [
        ("".to_owned(), "title"),
        ("  ".to_owned(), "title"),
        ("t".repeat(121), "title"),
        ("two\nlines".to_owned(), "title"),
    ] {
        let err = Initiative::new(ini(), title.clone(), goal).unwrap_err();
        let InitiativeError::Note(note) = err else {
            panic!("{err:?}")
        };
        assert!(
            matches!(
                note,
                NoteError::BlankLine { field: f }
                    | NoteError::LineControl { field: f }
                    | NoteError::LineTooLong { field: f, .. } if f == field
            ),
            "{title:?}: {note:?}"
        );
    }
    assert!(matches!(
        Initiative::new(ini(), "t".repeat(121), goal),
        Err(InitiativeError::Note(NoteError::LineTooLong {
            chars: 121,
            max: 120,
            ..
        }))
    ));
}

#[test]
fn the_goal_is_a_non_blank_text_of_at_most_2048_bytes() {
    let several_lines = format!("{}\n{}", "a".repeat(1000), "b".repeat(1047));
    assert_eq!(several_lines.len(), 2048);
    assert!(Initiative::new(ini(), "Title", several_lines).is_ok());
    assert_eq!(
        Initiative::new(ini(), "Title", "a".repeat(2049)),
        Err(InitiativeError::Note(NoteError::BodyTooLong {
            bytes: 2049
        }))
    );
    for blank in ["", " ", "\n\t \n"] {
        assert_eq!(
            Initiative::new(ini(), "Title", blank),
            Err(InitiativeError::Note(NoteError::BlankLine {
                field: "goal"
            })),
            "{blank:?}"
        );
    }
    assert_eq!(
        Initiative::new(ini(), "Title", "bell\u{7}"),
        Err(InitiativeError::Note(NoteError::BodyControl))
    );
}

fn issue(initiative: &Initiative) -> SnapshotIssue {
    initiative.validate().unwrap_err()
}

#[test]
fn a_stored_initiative_is_checked_by_the_same_rules() {
    assert_eq!(draft().validate(), Ok(()));
    let mut at_the_limit = draft();
    at_the_limit.title = "t".repeat(120);
    at_the_limit.goal = format!("{}\n{}", "a".repeat(1000), "b".repeat(1047));
    assert_eq!(at_the_limit.validate(), Ok(()));
    for status in STATUSES {
        assert_eq!(in_status(status).validate(), Ok(()));
    }

    let me = EntityId::Initiative(ini());
    let with = |edit: fn(&mut Initiative)| {
        let mut initiative = draft();
        edit(&mut initiative);
        initiative
    };
    assert_eq!(
        issue(&with(|i| i.title = " ".to_owned())),
        SnapshotIssue::Note {
            note: me,
            error: NoteError::BlankLine { field: "title" }
        }
    );
    assert!(matches!(
        issue(&with(|i| i.title = "t".repeat(121))),
        SnapshotIssue::Note {
            error: NoteError::LineTooLong { chars: 121, .. },
            ..
        }
    ));
    assert!(matches!(
        issue(&with(|i| i.title = "a\nb".to_owned())),
        SnapshotIssue::Note {
            error: NoteError::LineControl { field: "title" },
            ..
        }
    ));
    assert_eq!(
        issue(&with(|i| i.goal = "\n".to_owned())),
        SnapshotIssue::Note {
            note: me,
            error: NoteError::BlankLine { field: "goal" }
        }
    );
    assert_eq!(
        issue(&with(|i| i.goal = "a".repeat(2049))),
        SnapshotIssue::Note {
            note: me,
            error: NoteError::BodyTooLong { bytes: 2049 }
        }
    );
}

#[test]
fn the_kind_has_its_prefix_word_folder_and_states() {
    assert_eq!(EntityKind::Initiative.prefix(), "INI");
    assert_eq!(EntityKind::Initiative.as_str(), "initiative");
    assert_eq!(<InitiativeId as NumberedId>::KIND, EntityKind::Initiative);
    assert_eq!(
        state_names(EntityKind::Initiative),
        ["draft", "active", "done", "abandoned"]
    );
    for status in STATUSES {
        assert_eq!(
            parse_state(EntityKind::Initiative, status.as_str()),
            Ok(status.as_str())
        );
    }
    assert!(parse_state(EntityKind::Initiative, "open").is_err());
}

// MIS-0091 milestone 3: an initiative gathers notes by link (DEC-0051).

fn link(text: &str) -> EntityId {
    text.parse().unwrap()
}

const NOTE_LINKS: [&str; 7] = [
    "NTE-0001", "DBT-0001", "DEF-0001", "RSK-0001", "TRP-0001", "QST-0001", "ALR-0001",
];

#[test]
fn a_new_initiative_gathers_nothing() {
    assert_eq!(draft().links, []);
}

#[test]
fn with_links_keeps_the_links_in_the_order_given_for_each_of_the_seven_note_kinds() {
    let mut links: Vec<EntityId> = NOTE_LINKS.iter().map(|text| link(text)).collect();
    links.reverse();
    let initiative = draft().with_links(links.clone()).unwrap();
    assert_eq!(initiative.links, links);
    assert_eq!(initiative.validate(), Ok(()));
    for text in NOTE_LINKS {
        let one = draft().with_links(vec![link(text)]).unwrap();
        assert_eq!(one.links, [link(text)], "{text}");
    }
}

#[test]
fn with_links_refuses_an_entity_that_is_no_note() {
    for text in [
        "MIS-0001", "MIL-0001", "FIX-0001", "DEC-0001", "DRV-0001", "SES-0001", "INI-0002",
    ] {
        assert_eq!(
            draft().with_links(vec![link("DBT-0001"), link(text)]),
            Err(InitiativeError::LinkNotANote { link: link(text) }),
            "{text}"
        );
    }
}

#[test]
fn with_links_refuses_a_link_given_twice() {
    assert_eq!(
        draft().with_links(vec![link("DBT-0001"), link("QST-0001"), link("DBT-0001")]),
        Err(InitiativeError::LinkTwice {
            link: link("DBT-0001")
        })
    );
}

#[test]
fn validate_refuses_the_same_links() {
    let mut stored = draft();
    stored.links = vec![link("MIS-0001")];
    assert!(matches!(
        stored.validate(),
        Err(SnapshotIssue::InitiativeLinks {
            error: InitiativeError::LinkNotANote { .. },
            ..
        })
    ));
    stored.links = vec![link("DBT-0001"), link("DBT-0001")];
    assert!(matches!(
        stored.validate(),
        Err(SnapshotIssue::InitiativeLinks {
            error: InitiativeError::LinkTwice { .. },
            ..
        })
    ));
    let text = stored.validate().unwrap_err().to_string();
    assert!(
        text.contains("INI-0001") && text.contains("DBT-0001"),
        "{text}"
    );
    assert!(!text.contains('\n'), "{text}");
}

#[test]
fn the_links_survive_each_event_and_a_round_trip() {
    let gathering = draft()
        .with_links(vec![link("DBT-0001"), link("QST-0001")])
        .unwrap();
    let active = gathering
        .apply(&InitiativeEvent::Activated { initiative: ini() })
        .unwrap();
    assert_eq!(active.links, gathering.links);
    let json = serde_json::to_value(&active).unwrap();
    assert_eq!(json["links"], serde_json::json!(["DBT-0001", "QST-0001"]));
    assert_eq!(serde_json::from_value::<Initiative>(json).unwrap(), active);
}

#[test]
fn an_initiative_stored_before_links_reads_back_equal_and_writes_the_same_bytes() {
    let before = r#"{"id":"INI-0001","title":"Typed notes","goal":"G","status":"draft"}"#;
    let initiative: Initiative = serde_json::from_str(before).unwrap();
    assert_eq!(initiative.links, []);
    assert_eq!(initiative.validate(), Ok(()));
    assert_eq!(serde_json::to_string(&initiative).unwrap(), before);
}
