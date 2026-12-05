//! MIS-0178: accepting a plan decision moves the record it authorizes, in the same
//! write; rejecting it leaves the record a draft.

use minifactory_model::{
    Authorizes, Decision, DecisionEvent, DecisionId, DecisionStatus, Delivery, DeliveryEvent,
    DeliveryId, DeliveryStatus, EntityId, Origin, StrategicInitiative, StrategicInitiativeId,
    StrategicStatus,
};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::Project;

use crate::common::*;
use crate::writer::{append, create, opened};

fn dlv() -> DeliveryId {
    DeliveryId::new(1)
}

fn sin() -> StrategicInitiativeId {
    StrategicInitiativeId::new(1)
}

fn dec() -> DecisionId {
    DecisionId::new(1)
}

fn delivery() -> Definition {
    Definition::Delivery(Delivery::new(dlv(), "Title", "Goal", Origin::Steward, None).unwrap())
}

fn initiative() -> Definition {
    Definition::StrategicInitiative(
        StrategicInitiative::new(sin(), "Title", "Why", "Minutes", 5, (t(1), t(2))).unwrap(),
    )
}

fn plan(authorizes: Authorizes) -> Definition {
    Definition::Decision(Decision::new(dec(), "Plan").authorizing(authorizes))
}

fn event(kind: fn(DecisionId) -> DecisionEvent) -> Event {
    Event::Decision(kind(dec()))
}

fn accept() -> Event {
    event(|decision| DecisionEvent::Accepted { decision })
}

fn reject() -> Event {
    event(|decision| DecisionEvent::Rejected { decision })
}

async fn status_of(project: &Project, id: EntityId) -> String {
    match project.entity(id).await.unwrap().unwrap().entity {
        Entity::Delivery(found) => found.status.to_string(),
        Entity::StrategicInitiative(found) => found.status.to_string(),
        Entity::Decision(found) => found.status.to_string(),
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn accepting_the_plan_moves_the_delivery_in_the_same_write() {
    let opened = opened();
    let project = &opened.project;
    create(project, delivery()).await.unwrap();
    create(project, plan(Authorizes::Delivery(dlv())))
        .await
        .unwrap();
    let written = append(project, EntityId::Decision(dec()), 1, accept())
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 2);
    let Some(Entity::Delivery(moved)) = written
        .entities
        .iter()
        .map(|versioned| versioned.entity.clone())
        .find(|entity| matches!(entity, Entity::Delivery(_)))
    else {
        panic!("the delivery is not in the write");
    };
    assert_eq!(moved.status, DeliveryStatus::Planned);
    assert_eq!(moved.plan, Some(dec()));
    assert!(
        written
            .entities
            .iter()
            .all(|versioned| versioned.sequence == 2)
    );
    assert_eq!(
        status_of(project, EntityId::Delivery(dlv())).await,
        "planned"
    );
    // One write: the decision and the delivery share the sync id of the history.
    let history = project.history(EntityId::Delivery(dlv())).await.unwrap();
    assert_eq!(history.last().unwrap().sync_id, written.sync_id);
}

#[tokio::test]
async fn accepting_the_plan_moves_the_strategic_initiative() {
    let opened = opened();
    let project = &opened.project;
    create(project, initiative()).await.unwrap();
    create(project, plan(Authorizes::StrategicInitiative(sin())))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec()), 1, accept())
        .await
        .unwrap();
    assert_eq!(
        status_of(project, EntityId::StrategicInitiative(sin())).await,
        StrategicStatus::Planned.to_string()
    );
}

#[tokio::test]
async fn rejecting_the_plan_leaves_the_record_a_draft() {
    let opened = opened();
    let project = &opened.project;
    create(project, delivery()).await.unwrap();
    create(project, plan(Authorizes::Delivery(dlv())))
        .await
        .unwrap();
    let written = append(project, EntityId::Decision(dec()), 1, reject())
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 1);
    assert_eq!(status_of(project, EntityId::Delivery(dlv())).await, "draft");
    assert_eq!(
        status_of(project, EntityId::Decision(dec())).await,
        DecisionStatus::Rejected.to_string()
    );
}

#[tokio::test]
async fn an_acceptance_whose_record_cannot_move_is_refused_whole() {
    let first = opened();
    let project = &first.project;
    create(project, delivery()).await.unwrap();
    // Planned by hand, so the plan decision no longer has a draft to move.
    append(
        project,
        EntityId::Delivery(dlv()),
        1,
        Event::Delivery(DeliveryEvent::Planned {
            delivery: dlv(),
            decision: DecisionId::new(9),
        }),
    )
    .await
    .unwrap();
    create(project, plan(Authorizes::Delivery(dlv())))
        .await
        .unwrap();
    assert!(
        append(project, EntityId::Decision(dec()), 1, accept())
            .await
            .is_err()
    );
    assert_eq!(
        status_of(project, EntityId::Decision(dec())).await,
        "proposed"
    );
    // A plan for a record that does not exist is refused the same way.
    let other = opened();
    create(&other.project, plan(Authorizes::Delivery(dlv())))
        .await
        .unwrap();
    assert!(
        append(&other.project, EntityId::Decision(dec()), 1, accept())
            .await
            .is_err()
    );
    assert_eq!(
        status_of(&other.project, EntityId::Decision(dec())).await,
        "proposed"
    );
}

#[tokio::test]
async fn a_decision_without_an_authorization_writes_only_itself() {
    let opened = opened();
    create(&opened.project, Definition::Decision(decision(1)))
        .await
        .unwrap();
    let written = append(&opened.project, EntityId::Decision(dec()), 1, accept())
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 1);
}
