use super::*;
use crate::knowledge::{Citation, content_hash};

fn term(number: u32, name: &str) -> Content {
    Content::Term(Term {
        id: EntryId::Term(number),
        name: name.to_owned(),
        meaning: "a run between Unicode word boundaries".to_owned(),
        not_meaning: "a run between spaces".to_owned(),
    })
}

fn feature(number: u32, status: FeatureStatus) -> Content {
    Content::Feature(Feature {
        id: EntryId::Feature(number),
        name: "Count words".to_owned(),
        outcome: "wc-lite prints the words of a file".to_owned(),
        behaviours: Vec::new(),
        out_of_scope: Vec::new(),
        terms: vec![EntryId::Term(2)],
        decisions: Vec::new(),
        checks: Vec::new(),
        status,
    })
}

fn add(content: Content) -> ProductDraft {
    Draft::Add {
        content,
        citations: Vec::new(),
    }
}

fn empty() -> Product {
    Product::empty(ProductId::new(1))
}

fn dec(number: u32) -> DecisionId {
    DecisionId::new(number)
}

#[test]
fn entry_ids_print_and_parse_in_one_form() {
    for id in [EntryId::Identity, EntryId::Term(2), EntryId::Feature(31)] {
        assert_eq!(id.to_string().parse::<EntryId>(), Ok(id));
    }
    assert_eq!(EntryId::Feature(1).to_string(), "FEAT-0001");
    for bad in [
        "FEAT-1",
        "FEAT-0000",
        "TRM-00012",
        "feat-0001",
        "FEAT-",
        "X-0001",
        "",
    ] {
        assert!(bad.parse::<EntryId>().is_err(), "{bad}");
    }
}

#[test]
fn a_delta_adds_and_changes_entries_and_names_its_decision() {
    let product = empty()
        .applying(
            dec(1),
            &[
                add(feature(1, FeatureStatus::Proposed)),
                add(term(2, "Word")),
            ],
        )
        .unwrap();
    let feature_entry = product.feature(EntryId::Feature(1)).unwrap();
    assert_eq!(feature_entry.version, 1);
    assert_eq!(feature_entry.wrote, Author::Decision(dec(1)));
    assert_eq!(feature_entry.confirmed, Author::Decision(dec(1)));
    let changed = product
        .applying(
            dec(2),
            &[Draft::Change {
                id: EntryId::Term(2),
                based_on: 1,
                content: term(2, "Word"),
                citations: vec![Citation::range("src/words.rs", 3, 9, "fn words() {}")],
            }],
        )
        .unwrap();
    let entry = changed.term(EntryId::Term(2)).unwrap();
    assert_eq!((entry.version, entry.wrote), (2, Author::Decision(dec(2))));
    assert_eq!(entry.citations.len(), 1);
}

#[test]
fn a_stale_draft_is_refused_and_leaves_the_product_alone() {
    let first = empty()
        .applying(dec(1), &[add(feature(3, FeatureStatus::Proposed))])
        .unwrap();
    let change = || -> ProductDraft {
        Draft::Change {
            id: EntryId::Feature(3),
            based_on: 1,
            content: feature(3, FeatureStatus::Proposed),
            citations: Vec::new(),
        }
    };
    let second = first.applying(dec(2), &[change()]).unwrap();
    assert_eq!(second.feature(EntryId::Feature(3)).unwrap().version, 2);
    let stale = second.applying(dec(3), &[change()]).unwrap_err();
    assert!(stale.is_stale());
    assert_eq!(
        stale,
        DraftError::Stale {
            entry: "FEAT-0003".to_owned(),
            based_on: 1,
            current: 2
        }
    );
    // Through the snapshot's own apply too, and nothing is half applied.
    let refused = second.apply(&ProductEvent::Applied {
        decision: dec(3),
        delta: vec![add(term(9, "Line")), change()],
    });
    assert!(matches!(refused, Err(Refusal::Product(_))));
    assert!(second.term(EntryId::Term(9)).is_none());
}

#[test]
fn ending_keeps_the_entry_and_a_second_end_is_refused() {
    let product = empty().applying(dec(1), &[add(term(2, "Word"))]).unwrap();
    let ended = product
        .applying(
            dec(2),
            &[Draft::End {
                id: EntryId::Term(2),
                based_on: 1,
            }],
        )
        .unwrap();
    let entry = ended.term(EntryId::Term(2)).unwrap();
    assert_eq!(
        entry.ended,
        Some(End {
            by: Author::Decision(dec(2))
        })
    );
    assert!(!entry.is_current());
    assert!(matches!(
        ended.applying(
            dec(3),
            &[Draft::End {
                id: EntryId::Term(2),
                based_on: 2
            }]
        ),
        Err(DraftError::Ended { .. })
    ));
}

#[test]
fn a_draft_is_refused_for_what_it_adds_wrongly() {
    let product = empty().applying(dec(1), &[add(term(2, "Word"))]).unwrap();
    assert!(matches!(
        product.applying(dec(2), &[add(term(2, "Again"))]),
        Err(DraftError::Exists { .. })
    ));
    assert!(matches!(
        empty().applying(dec(2), &[add(feature(1, FeatureStatus::Live))]),
        Err(DraftError::Invalid { .. })
    ));
    assert!(matches!(
        empty().applying(dec(2), &[add(term(2, " "))]),
        Err(DraftError::Invalid { .. })
    ));
    assert!(matches!(
        empty().applying(
            dec(2),
            &[Draft::Change {
                id: EntryId::Term(7),
                based_on: 1,
                content: term(7, "Line"),
                citations: Vec::new()
            }]
        ),
        Err(DraftError::Missing { .. })
    ));
    assert!(matches!(
        empty().applying(
            dec(2),
            &[Draft::Add {
                content: term(2, "Word"),
                citations: vec![Citation::Range {
                    path: "a.rs".to_owned(),
                    start: 5,
                    end: 2,
                    hash: "ab".to_owned()
                }]
            }]
        ),
        Err(DraftError::Invalid { .. })
    ));
}

#[test]
fn a_change_keeps_the_status_a_mission_gave_the_feature() {
    let mut product = empty()
        .applying(dec(1), &[add(feature(1, FeatureStatus::Proposed))])
        .unwrap();
    if let Some(entry) = product.features.first_mut() {
        entry.content.status = FeatureStatus::Building;
    }
    let after = product
        .applying(
            dec(2),
            &[Draft::Change {
                id: EntryId::Feature(1),
                based_on: 1,
                content: feature(1, FeatureStatus::Proposed),
                citations: Vec::new(),
            }],
        )
        .unwrap();
    assert_eq!(
        after.feature(EntryId::Feature(1)).unwrap().content.status,
        FeatureStatus::Building
    );
}

#[test]
fn a_content_hash_changes_with_the_text() {
    assert_eq!(content_hash("a"), content_hash("a"));
    assert_ne!(content_hash("a"), content_hash("a "));
    assert_eq!(content_hash("").len(), 16);
}

#[test]
fn a_product_round_trips_through_json() {
    let product = empty()
        .applying(dec(1), &[add(feature(1, FeatureStatus::Proposed))])
        .unwrap();
    let text = serde_json::to_string(&product).unwrap();
    assert_eq!(serde_json::from_str::<Product>(&text).unwrap(), product);
    assert_eq!(product.validate(), Ok(()));
}

#[test]
fn an_add_of_an_id_another_decision_took_first_is_stale() {
    let product = empty().applying(dec(1), &[add(term(2, "Word"))]).unwrap();
    let refused = product
        .applying(dec(2), &[add(term(2, "Other"))])
        .unwrap_err();
    assert!(refused.is_stale());
}
