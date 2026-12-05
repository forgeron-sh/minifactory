//! MIS-0194: accepting a decision applies its delta to the Product in the same write; a
//! delta written on a version that moved since sends the decision back to draft.

use minifactory_model::decision::{DecisionKind, Size, Template};
use minifactory_model::knowledge::{Author, Draft};
use minifactory_model::product::{Content, EntryId, Feature, FeatureStatus, Product, Term};
use minifactory_model::{Decision, DecisionEvent, DecisionId, DecisionStatus, EntityId, ProductId};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::Project;

use crate::writer::{append, create, opened};

fn dec(number: u32) -> DecisionId {
    DecisionId::new(number)
}

fn template() -> Template {
    Template {
        kind: DecisionKind::Product,
        decided: "Words are runs between Unicode boundaries.".to_owned(),
        gain: "Counts agree with editors.".to_owned(),
        risk: "Slower on huge files.".to_owned(),
        size: Size::S,
        size_means: "1 mission".to_owned(),
        review_if: "A user counts bytes.".to_owned(),
        from: "the human".to_owned(),
    }
}

fn term(number: u32, meaning: &str) -> Content {
    Content::Term(Term {
        id: EntryId::Term(number),
        name: "Word".to_owned(),
        meaning: meaning.to_owned(),
        not_meaning: String::new(),
    })
}

fn feature(number: u32, outcome: &str) -> Content {
    Content::Feature(Feature {
        id: EntryId::Feature(number),
        name: "Count words".to_owned(),
        outcome: outcome.to_owned(),
        behaviours: Vec::new(),
        out_of_scope: Vec::new(),
        terms: Vec::new(),
        decisions: Vec::new(),
        checks: Vec::new(),
        status: FeatureStatus::Proposed,
    })
}

fn add(content: Content) -> Draft<EntryId, Content> {
    Draft::Add {
        content,
        citations: Vec::new(),
    }
}

fn decision(number: u32, delta: Vec<Draft<EntryId, Content>>) -> Definition {
    Definition::Decision(
        Decision::new(dec(number), "A decision")
            .with_template(template())
            .with_delta(delta),
    )
}

fn accept(number: u32) -> Event {
    Event::Decision(DecisionEvent::Accepted {
        decision: dec(number),
    })
}

async fn product(project: &Project) -> Option<Product> {
    match project
        .entity(EntityId::Product(ProductId::new(1)))
        .await
        .unwrap()?
        .entity
    {
        Entity::Product(product) => Some(product),
        other => panic!("unexpected {other:?}"),
    }
}

async fn status(project: &Project, number: u32) -> DecisionStatus {
    match project
        .entity(EntityId::Decision(dec(number)))
        .await
        .unwrap()
        .unwrap()
        .entity
    {
        Entity::Decision(found) => found.status,
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn a_decision_missing_its_gain_is_refused_at_write() {
    let opened = opened();
    let mut broken = template();
    broken.gain = String::new();
    let refused = create(
        &opened.project,
        Definition::Decision(Decision::new(dec(1), "No gain").with_template(broken)),
    )
    .await;
    assert!(refused.is_err());
    assert!(
        opened
            .project
            .entity(EntityId::Decision(dec(1)))
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn accepting_writes_the_added_and_changed_entries_in_one_commit() {
    let opened = opened();
    let project = &opened.project;
    create(
        project,
        decision(1, vec![add(term(2, "a run between boundaries"))]),
    )
    .await
    .unwrap();
    append(project, EntityId::Decision(dec(1)), 1, accept(1))
        .await
        .unwrap();
    assert_eq!(product(project).await.unwrap().terms.len(), 1);

    create(
        project,
        decision(
            2,
            vec![
                add(feature(1, "wc-lite prints words")),
                Draft::Change {
                    id: EntryId::Term(2),
                    based_on: 1,
                    content: term(2, "a run between Unicode word boundaries"),
                    citations: Vec::new(),
                },
            ],
        ),
    )
    .await
    .unwrap();
    let written = append(project, EntityId::Decision(dec(2)), 1, accept(2))
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 2);
    let product = product(project).await.unwrap();
    let added = product.feature(EntryId::Feature(1)).unwrap();
    let changed = product.term(EntryId::Term(2)).unwrap();
    assert_eq!(added.wrote, Author::Decision(dec(2)));
    assert_eq!(
        (changed.version, changed.wrote),
        (2, Author::Decision(dec(2)))
    );
    // One commit: the decision and the Product share the sync id.
    let history = project
        .history(EntityId::Product(ProductId::new(1)))
        .await
        .unwrap();
    assert_eq!(history.last().unwrap().sync_id, written.sync_id);
    let decisions = project.history(EntityId::Decision(dec(2))).await.unwrap();
    assert_eq!(decisions.last().unwrap().sync_id, written.sync_id);
}

#[tokio::test]
async fn the_second_of_two_drafts_on_one_version_returns_to_draft() {
    let opened = opened();
    let project = &opened.project;
    create(project, decision(1, vec![add(feature(3, "base"))]))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec(1)), 1, accept(1))
        .await
        .unwrap();
    let change = |outcome: &str| Draft::Change {
        id: EntryId::Feature(3),
        based_on: 1,
        content: feature(3, outcome),
        citations: Vec::new(),
    };
    create(project, decision(2, vec![change("first")]))
        .await
        .unwrap();
    create(project, decision(3, vec![change("second")]))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec(2)), 1, accept(2))
        .await
        .unwrap();
    let written = append(project, EntityId::Decision(dec(3)), 1, accept(3))
        .await
        .unwrap();
    // Refused: the decision is a draft with the reason, and the Product is as it was.
    assert_eq!(status(project, 3).await, DecisionStatus::Draft);
    assert_eq!(written.entities.len(), 1);
    let after = product(project).await.unwrap();
    let entry = after.feature(EntryId::Feature(3)).unwrap();
    assert_eq!(entry.version, 2);
    match project
        .entity(EntityId::Decision(dec(3)))
        .await
        .unwrap()
        .unwrap()
        .entity
    {
        Entity::Decision(found) => assert!(found.returned.unwrap().contains("FEAT-0003")),
        other => panic!("unexpected {other:?}"),
    }
    // A draft is not accepted again as it stands.
    assert!(
        append(project, EntityId::Decision(dec(3)), 2, accept(3))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn superseding_a_decision_leaves_its_entries_alone() {
    let opened = opened();
    let project = &opened.project;
    create(project, decision(1, vec![add(term(2, "a run"))]))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec(1)), 1, accept(1))
        .await
        .unwrap();
    create(project, decision(2, Vec::new())).await.unwrap();
    append(project, EntityId::Decision(dec(2)), 1, accept(2))
        .await
        .unwrap();
    let before = product(project).await.unwrap();
    let written = append(
        project,
        EntityId::Decision(dec(1)),
        2,
        Event::Decision(DecisionEvent::Superseded {
            decision: dec(1),
            by: dec(2),
        }),
    )
    .await
    .unwrap();
    assert_eq!(written.entities.len(), 1);
    assert_eq!(product(project).await.unwrap(), before);
}

#[tokio::test]
async fn no_command_writes_the_product_directly() {
    let opened = opened();
    let refused = create(
        &opened.project,
        Definition::Product(Product::empty(ProductId::new(1))),
    )
    .await;
    assert!(refused.is_err());
}
