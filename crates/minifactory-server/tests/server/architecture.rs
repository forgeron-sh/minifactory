//! MIS-0204: accepting a decision applies its delta to the Architecture in the same write,
//! next to a delta on the Product; a delta written on a version that moved sends the
//! decision back to draft.

use minifactory_model::architecture::{
    Architecture, ArchitectureDraft, Content, EntryId, Library, Ring,
};
use minifactory_model::decision::{DecisionKind, Size, Template};
use minifactory_model::knowledge::{Author, Draft};
use minifactory_model::product::{self, Term};
use minifactory_model::{
    ArchitectureId, Decision, DecisionEvent, DecisionId, DecisionStatus, EntityId,
};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::Project;

use crate::writer::{append, create, opened};

fn dec(number: u32) -> DecisionId {
    DecisionId::new(number)
}

fn template() -> Template {
    Template {
        kind: DecisionKind::Architecture,
        decided: "serde carries every record.".to_owned(),
        gain: "One format for all stores.".to_owned(),
        risk: "A major version moves every record.".to_owned(),
        size: Size::S,
        size_means: "1 mission".to_owned(),
        review_if: "A record needs another format.".to_owned(),
        from: "the human".to_owned(),
    }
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

fn decision(number: u32, delta: Vec<ArchitectureDraft>) -> Definition {
    Definition::Decision(
        Decision::new(dec(number), "A decision")
            .with_template(template())
            .with_architecture_delta(delta),
    )
}

fn accept(number: u32) -> Event {
    Event::Decision(DecisionEvent::Accepted {
        decision: dec(number),
    })
}

async fn architecture(project: &Project) -> Option<Architecture> {
    match project
        .entity(EntityId::Architecture(ArchitectureId::new(1)))
        .await
        .unwrap()?
        .entity
    {
        Entity::Architecture(architecture) => Some(architecture),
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
async fn accepting_adds_an_entry_to_the_architecture_in_the_decisions_commit() {
    let opened = opened();
    let project = &opened.project;
    assert!(architecture(project).await.is_none());
    create(project, decision(1, vec![add(library(1, Ring::Adopt))]))
        .await
        .unwrap();
    let written = append(project, EntityId::Decision(dec(1)), 1, accept(1))
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 2);
    let architecture = architecture(project).await.unwrap();
    let entry = architecture.entry(EntryId::Library(1)).unwrap();
    assert_eq!(entry.wrote, Author::Decision(dec(1)));
    let history = project
        .history(EntityId::Architecture(ArchitectureId::new(1)))
        .await
        .unwrap();
    assert_eq!(history.last().unwrap().sync_id, written.sync_id);
}

#[tokio::test]
async fn one_decision_changes_the_product_and_the_architecture_together() {
    let opened = opened();
    let project = &opened.project;
    let term = product::Content::Term(Term {
        id: product::EntryId::Term(1),
        name: "Ring".to_owned(),
        meaning: "where a library stands".to_owned(),
        not_meaning: String::new(),
    });
    create(
        project,
        Definition::Decision(
            Decision::new(dec(1), "Both")
                .with_template(template())
                .with_delta(vec![Draft::Add {
                    content: term,
                    citations: Vec::new(),
                }])
                .with_architecture_delta(vec![add(library(1, Ring::Trial))]),
        ),
    )
    .await
    .unwrap();
    let written = append(project, EntityId::Decision(dec(1)), 1, accept(1))
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 3);
    assert!(architecture(project).await.is_some());
}

#[tokio::test]
async fn a_stale_change_returns_the_decision_to_draft_and_writes_nothing() {
    let opened = opened();
    let project = &opened.project;
    create(project, decision(1, vec![add(library(1, Ring::Trial))]))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec(1)), 1, accept(1))
        .await
        .unwrap();
    let change = |ring| Draft::Change {
        id: EntryId::Library(1),
        based_on: 1,
        content: library(1, ring),
        citations: Vec::new(),
    };
    create(project, decision(2, vec![change(Ring::Adopt)]))
        .await
        .unwrap();
    create(project, decision(3, vec![change(Ring::Hold)]))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec(2)), 1, accept(2))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec(3)), 1, accept(3))
        .await
        .unwrap();
    assert_eq!(status(project, 3).await, DecisionStatus::Draft);
    let architecture = architecture(project).await.unwrap();
    assert_eq!(architecture.version_of(EntryId::Library(1)), Some(2));
}

#[tokio::test]
async fn a_refused_entry_refuses_the_whole_acceptance() {
    let opened = opened();
    let project = &opened.project;
    let pitfall_without_path = Content::Pitfall(minifactory_model::architecture::Pitfall {
        id: EntryId::Pitfall(1),
        title: "A trap".to_owned(),
        lesson: "Mind it".to_owned(),
        paths: Vec::new(),
        origin: "a review".to_owned(),
    });
    create(project, decision(1, vec![add(pitfall_without_path)]))
        .await
        .unwrap();
    let refused = append(project, EntityId::Decision(dec(1)), 1, accept(1)).await;
    assert!(refused.is_err());
    assert_eq!(status(project, 1).await, DecisionStatus::Proposed);
    assert!(architecture(project).await.is_none());
}
