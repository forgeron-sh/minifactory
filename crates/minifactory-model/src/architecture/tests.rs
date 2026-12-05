use super::*;
use crate::knowledge::{Citation, content_hash};

fn dec(number: u32) -> DecisionId {
    DecisionId::new(number)
}

fn empty() -> Architecture {
    Architecture::empty(ArchitectureId::new(1))
}

fn component(number: u32) -> Content {
    Content::Component(Component {
        id: EntryId::Component(number),
        name: "model".to_owned(),
        purpose: "the rules of the work, with no I/O".to_owned(),
        paths: vec!["crates/minifactory-model".to_owned()],
        depends_on: Vec::new(),
    })
}

fn convention(number: u32, enforcer: Enforcer) -> Content {
    Content::Convention(Convention {
        id: EntryId::Convention(number),
        rule: "No unwrap outside tests".to_owned(),
        source: ConventionSource::ClaudeMd,
        enforcer,
        paths: vec!["crates/**".to_owned()],
        broken: 0,
        key: None,
    })
}

fn pitfall(number: u32, paths: Vec<String>) -> Content {
    Content::Pitfall(Pitfall {
        id: EntryId::Pitfall(number),
        title: "A glob matches in quadratic time".to_owned(),
        lesson: "Keep patterns short".to_owned(),
        paths,
        origin: "a review of MIS-0100".to_owned(),
    })
}

fn library(number: u32, ring: Ring) -> Content {
    Content::Library(Library {
        id: EntryId::Library(number),
        name: "serde".to_owned(),
        ring,
        reason: "every record is serialized".to_owned(),
    })
}

fn add(content: Content) -> ArchitectureDraft {
    Draft::Add {
        content,
        citations: Vec::new(),
    }
}

#[test]
fn ids_print_and_parse_back() {
    for id in [
        EntryId::Component(1),
        EntryId::Convention(12),
        EntryId::Pitfall(3),
        EntryId::Library(4),
        EntryId::Tool(5),
        EntryId::ThirdParty(6),
    ] {
        assert_eq!(id.to_string().parse::<EntryId>(), Ok(id));
    }
    assert_eq!(EntryId::Convention(7).to_string(), "CNV-0007");
    assert!("CNV-7".parse::<EntryId>().is_err());
    assert!("CNV-0000".parse::<EntryId>().is_err());
    assert!("XYZ-0001".parse::<EntryId>().is_err());
}

#[test]
fn a_delta_adds_one_entry_of_each_kind_in_order() {
    let delta = vec![
        add(component(1)),
        add(convention(1, Enforcer::Review)),
        add(pitfall(
            1,
            vec!["crates/minifactory-model/src/glob.rs".to_owned()],
        )),
        add(library(1, Ring::Adopt)),
        add(Content::Tool(Tool {
            id: EntryId::Tool(1),
            name: "duckdb".to_owned(),
            used_for: "the warehouse".to_owned(),
        })),
        add(Content::ThirdParty(ThirdParty {
            id: EntryId::ThirdParty(1),
            name: "GitHub".to_owned(),
            used_for: "pull requests and checks".to_owned(),
        })),
    ];
    let next = empty().applying(dec(70), &delta).unwrap();
    assert_eq!(next.entries.len(), 6);
    assert_eq!(next.version_of(EntryId::Tool(1)), Some(1));
    assert_eq!(next.entries[0].wrote, Author::Decision(dec(70)));
}

#[test]
fn an_entry_added_twice_is_refused_and_leaves_the_architecture_as_it_was() {
    let base = empty().applying(dec(1), &[add(component(1))]).unwrap();
    let err = base
        .applying(dec(2), &[add(library(1, Ring::Trial)), add(component(1))])
        .unwrap_err();
    assert_eq!(
        err,
        DraftError::Exists {
            entry: "CMP-0001".to_owned()
        }
    );
    assert_eq!(base.entries.len(), 1);
}

#[test]
fn a_change_on_an_old_version_is_stale() {
    let base = empty()
        .applying(dec(1), &[add(library(1, Ring::Trial))])
        .unwrap();
    let moved = base
        .applying(
            dec(2),
            &[Draft::Change {
                id: EntryId::Library(1),
                based_on: 1,
                content: library(1, Ring::Adopt),
                citations: Vec::new(),
            }],
        )
        .unwrap();
    assert_eq!(moved.version_of(EntryId::Library(1)), Some(2));
    let err = moved
        .applying(
            dec(3),
            &[Draft::Change {
                id: EntryId::Library(1),
                based_on: 1,
                content: library(1, Ring::Hold),
                citations: Vec::new(),
            }],
        )
        .unwrap_err();
    assert!(err.is_stale());
}

#[test]
fn ending_keeps_the_entry_and_a_second_end_is_refused() {
    let base = empty().applying(dec(1), &[add(component(1))]).unwrap();
    let ended = base
        .applying(
            dec(2),
            &[Draft::End {
                id: EntryId::Component(1),
                based_on: 1,
            }],
        )
        .unwrap();
    assert_eq!(ended.entries.len(), 1);
    assert!(!ended.entries[0].is_current());
    let err = ended
        .applying(
            dec(3),
            &[Draft::End {
                id: EntryId::Component(1),
                based_on: 2,
            }],
        )
        .unwrap_err();
    assert_eq!(
        err,
        DraftError::Ended {
            entry: "CMP-0001".to_owned()
        }
    );
}

#[test]
fn an_entry_named_for_another_kind_is_refused() {
    let wrong = Content::Component(Component {
        id: EntryId::Library(1),
        name: "model".to_owned(),
        purpose: "x".to_owned(),
        paths: Vec::new(),
        depends_on: Vec::new(),
    });
    assert!(matches!(
        empty().applying(dec(1), &[add(wrong)]),
        Err(DraftError::Invalid { .. })
    ));
}

#[test]
fn a_pitfall_without_a_path_is_refused() {
    assert!(matches!(
        empty().applying(dec(1), &[add(pitfall(1, Vec::new()))]),
        Err(DraftError::Invalid { .. })
    ));
}

#[test]
fn a_component_that_depends_on_something_other_than_a_component_is_refused() {
    let content = Content::Component(Component {
        id: EntryId::Component(1),
        name: "cli".to_owned(),
        purpose: "the binary".to_owned(),
        paths: vec!["crates/minifactory-cli".to_owned()],
        depends_on: vec![EntryId::Library(1)],
    });
    assert!(matches!(
        empty().applying(dec(1), &[add(content)]),
        Err(DraftError::Invalid { .. })
    ));
}

#[test]
fn a_citation_is_validated_and_kept() {
    let text = "fn main() {}";
    let draft = Draft::Add {
        content: component(1),
        citations: vec![Citation::range("src/main.rs", 1, 1, text)],
    };
    let next = empty().applying(dec(1), &[draft]).unwrap();
    assert_eq!(
        next.entries[0].citations,
        vec![Citation::Range {
            path: "src/main.rs".to_owned(),
            start: 1,
            end: 1,
            hash: content_hash(text),
        }]
    );
    let bad = Draft::Add {
        content: component(2),
        citations: vec![Citation::Path {
            path: String::new(),
        }],
    };
    assert!(matches!(
        empty().applying(dec(1), &[bad]),
        Err(DraftError::Invalid { .. })
    ));
}

#[test]
fn a_convention_carries_the_count_of_reviews_that_found_it_broken() {
    let mut broken = convention(1, Enforcer::Review);
    if let Content::Convention(rule) = &mut broken {
        rule.broken = 3;
    }
    let next = empty().applying(dec(1), &[add(broken)]).unwrap();
    let kept = next.convention(EntryId::Convention(1)).unwrap();
    assert_eq!(kept.content.broken, 3);
    assert!(kept.content.wants_a_lint());
    let lint = empty()
        .applying(dec(1), &[add(convention(1, Enforcer::Lint))])
        .unwrap();
    let kept = lint.convention(EntryId::Convention(1)).unwrap();
    assert!(!kept.content.wants_a_lint());
}

#[test]
fn the_snapshot_refuses_an_entry_held_twice() {
    let mut twice = empty().applying(dec(1), &[add(component(1))]).unwrap();
    let copy = twice.entries[0].clone();
    twice.entries.push(copy);
    assert!(twice.validate().is_err());
}

#[test]
fn the_event_folds_like_the_delta() {
    let event = ArchitectureEvent::Applied {
        decision: dec(70),
        delta: vec![add(component(1))],
    };
    let next = empty().apply(&event).unwrap();
    assert_eq!(next.entries.len(), 1);
}

#[test]
fn a_component_depending_on_a_missing_or_ended_component_is_refused() {
    let depending = |on: u32| {
        Content::Component(Component {
            id: EntryId::Component(2),
            name: "cli".to_owned(),
            purpose: "the binary".to_owned(),
            paths: vec!["crates/minifactory-cli".to_owned()],
            depends_on: vec![EntryId::Component(on)],
        })
    };
    assert!(matches!(
        empty().applying(dec(1), &[add(depending(1))]),
        Err(DraftError::Invalid { .. })
    ));
    let base = empty().applying(dec(1), &[add(component(1))]).unwrap();
    assert!(base.applying(dec(2), &[add(depending(1))]).is_ok());
    let ended = base
        .applying(
            dec(2),
            &[Draft::End {
                id: EntryId::Component(1),
                based_on: 1,
            }],
        )
        .unwrap();
    assert!(matches!(
        ended.applying(dec(3), &[add(depending(1))]),
        Err(DraftError::Invalid { .. })
    ));
}
