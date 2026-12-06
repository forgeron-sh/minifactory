//! MIS-0209 milestone 2: the bet. A bet decision is proposed on a shaped pitch only;
//! accepting it creates a delivery that originates in the pitch, or adds the pitch to an
//! active delivery, and the requests the pitch answers follow.

use minifactory_model::note::NoteLink;
use minifactory_model::note::{NoteAuthor, NoteScope, Priority};
use minifactory_model::{
    Authorizes, Decision, DecisionEvent, DecisionId, Delivery, DeliveryEvent, DeliveryId,
    DeliveryStatus, EntityId, HumanForm, MissionId, Origin, Pitch, PitchEvent, PitchId,
    PitchStatus, Properties, Role, Shape, Source, Ticket, TicketId, TicketStatus, TicketType,
    Timestamp,
};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::Project;

use crate::writer::{append, create, opened};

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn pit() -> PitchId {
    PitchId::new(1)
}

fn dec() -> DecisionId {
    DecisionId::new(1)
}

fn req() -> TicketId {
    TicketId::new(TicketType::Request, 1)
}

fn pitch(tickets: Vec<TicketId>) -> Definition {
    Definition::Pitch(
        Pitch::new(
            pit(),
            "Offline notes",
            "Notes are lost offline.",
            vec![],
            tickets,
            None,
        )
        .unwrap(),
    )
}

fn request(human: bool) -> Definition {
    let (role, source) = if human {
        (HUMAN, Source::Human)
    } else {
        (
            Role::Reviewer,
            Source::Agent {
                role: Role::Reviewer,
                session: minifactory_model::SessionId::new(3),
            },
        )
    };
    Definition::Ticket(
        Ticket::write(
            req(),
            "A request",
            "Body",
            NoteScope::Project,
            NoteAuthor {
                role,
                session: (!human).then(|| minifactory_model::SessionId::new(3)),
            },
            None,
            vec![NoteLink::Entity(EntityId::Mission(MissionId::new(9)))],
            Priority::Medium,
            source,
            Properties::Request,
            Timestamp::from_unix_seconds(10),
        )
        .unwrap(),
    )
}

fn event(event: PitchEvent) -> Event {
    Event::Pitch(event)
}

fn shape() -> Shape {
    Shape {
        appetite: "two weeks".to_owned(),
        solution: "Queue writes.".to_owned(),
        rabbit_holes: String::new(),
        no_gos: String::new(),
        delta: String::new(),
    }
}

/// A pitch at `shaped`, with the sequence it reached.
async fn shaped(project: &Project, tickets: Vec<TicketId>) -> u64 {
    create(project, pitch(tickets)).await.unwrap();
    append(
        project,
        EntityId::Pitch(pit()),
        1,
        event(PitchEvent::Explored { pitch: pit() }),
    )
    .await
    .unwrap();
    append(
        project,
        EntityId::Pitch(pit()),
        2,
        event(PitchEvent::Shaped {
            pitch: pit(),
            shape: shape(),
        }),
    )
    .await
    .unwrap();
    3
}

fn bet(into: Option<DeliveryId>) -> Definition {
    Definition::Decision(
        Decision::new(dec(), "Bet")
            .with_template(template())
            .authorizing(Authorizes::Bet { pitch: pit(), into }),
    )
}

fn accept() -> Event {
    Event::Decision(DecisionEvent::Accepted { decision: dec() })
}

async fn load(project: &Project, id: EntityId) -> Entity {
    project.entity(id).await.unwrap().unwrap().entity
}

async fn pitch_status(project: &Project) -> PitchStatus {
    match load(project, EntityId::Pitch(pit())).await {
        Entity::Pitch(found) => found.status,
        other => panic!("unexpected {other:?}"),
    }
}

async fn ticket_status(project: &Project) -> TicketStatus {
    match load(project, EntityId::Ticket(req())).await {
        Entity::Ticket(found) => found.status,
        other => panic!("unexpected {other:?}"),
    }
}

/// An active delivery, numbered 1.
async fn active_delivery(project: &Project) {
    let delivery = Delivery::new(DeliveryId::new(1), "Title", "Goal", Origin::Human, None).unwrap();
    create(project, Definition::Delivery(delivery))
        .await
        .unwrap();
    let delivery = EntityId::Delivery(DeliveryId::new(1));
    append(
        project,
        delivery,
        1,
        Event::Delivery(DeliveryEvent::Planned {
            delivery: DeliveryId::new(1),
            decision: DecisionId::new(5),
        }),
    )
    .await
    .unwrap();
    append(
        project,
        delivery,
        2,
        Event::Delivery(DeliveryEvent::Activated {
            delivery: DeliveryId::new(1),
        }),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_bet_is_proposed_on_a_shaped_pitch_only() {
    let opened = opened();
    let project = &opened.project;
    create(project, pitch(vec![])).await.unwrap();
    let err = create(project, bet(None)).await.unwrap_err();
    assert!(err.to_string().contains("shaped"), "{err}");
    append(
        project,
        EntityId::Pitch(pit()),
        1,
        event(PitchEvent::Explored { pitch: pit() }),
    )
    .await
    .unwrap();
    assert!(create(project, bet(None)).await.is_err());
    append(
        project,
        EntityId::Pitch(pit()),
        2,
        event(PitchEvent::Shaped {
            pitch: pit(),
            shape: shape(),
        }),
    )
    .await
    .unwrap();
    create(project, bet(None)).await.unwrap();
}

#[tokio::test]
async fn accepting_a_bet_creates_a_delivery_that_originates_in_the_pitch() {
    let opened = opened();
    let project = &opened.project;
    shaped(project, vec![]).await;
    create(project, bet(None)).await.unwrap();
    let written = append(project, EntityId::Decision(dec()), 1, accept())
        .await
        .unwrap();
    assert_eq!(written.entities.len(), 3);
    let Entity::Delivery(delivery) = load(project, EntityId::Delivery(DeliveryId::new(1))).await
    else {
        panic!("no delivery");
    };
    assert_eq!(delivery.origin, Origin::Pitch(pit()));
    assert_eq!(delivery.status, DeliveryStatus::Draft);
    let Entity::Pitch(bet) = load(project, EntityId::Pitch(pit())).await else {
        panic!("no pitch");
    };
    assert_eq!(bet.status, PitchStatus::Bet);
    assert_eq!(bet.bet, Some(dec()));
    assert_eq!(bet.delivery, Some(DeliveryId::new(1)));
}

#[tokio::test]
async fn accepting_a_bet_into_an_active_delivery_adds_the_pitch() {
    let opened = opened();
    let project = &opened.project;
    active_delivery(project).await;
    shaped(project, vec![]).await;
    create(project, bet(Some(DeliveryId::new(1))))
        .await
        .unwrap();
    append(project, EntityId::Decision(dec()), 1, accept())
        .await
        .unwrap();
    let Entity::Delivery(delivery) = load(project, EntityId::Delivery(DeliveryId::new(1))).await
    else {
        panic!("no delivery");
    };
    assert_eq!(delivery.pitches, vec![pit()]);
    assert_eq!(delivery.status, DeliveryStatus::Active);
    assert_eq!(pitch_status(project).await, PitchStatus::Bet);
}

#[tokio::test]
async fn a_bet_into_a_delivery_that_is_not_active_is_refused() {
    let opened = opened();
    let project = &opened.project;
    let draft = Delivery::new(DeliveryId::new(1), "Title", "Goal", Origin::Human, None).unwrap();
    create(project, Definition::Delivery(draft)).await.unwrap();
    shaped(project, vec![]).await;
    let err = create(project, bet(Some(DeliveryId::new(1))))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("active"), "{err}");
    let missing = create(project, bet(Some(DeliveryId::new(8)))).await;
    assert!(missing.is_err());
}

#[tokio::test]
async fn accepting_a_bet_whose_pitch_was_dropped_since_is_refused_whole() {
    let opened = opened();
    let project = &opened.project;
    let sequence = shaped(project, vec![]).await;
    create(project, bet(None)).await.unwrap();
    append(
        project,
        EntityId::Pitch(pit()),
        sequence,
        event(PitchEvent::Dropped {
            pitch: pit(),
            reason: "Not now.".to_owned(),
        }),
    )
    .await
    .unwrap();
    assert!(
        append(project, EntityId::Decision(dec()), 1, accept())
            .await
            .is_err()
    );
    let Entity::Decision(decision) = load(project, EntityId::Decision(dec())).await else {
        panic!("no decision");
    };
    assert_eq!(decision.status, minifactory_model::DecisionStatus::Proposed);
}

#[tokio::test]
async fn a_request_follows_its_pitch_into_shaping_and_the_delivery_into_planned() {
    let opened = opened();
    let project = &opened.project;
    create(project, request(true)).await.unwrap();
    assert_eq!(ticket_status(project).await, TicketStatus::Backlog);
    shaped(project, vec![req()]).await;
    assert_eq!(ticket_status(project).await, TicketStatus::Shaping);
    create(project, bet(None)).await.unwrap();
    append(project, EntityId::Decision(dec()), 1, accept())
        .await
        .unwrap();
    assert_eq!(ticket_status(project).await, TicketStatus::Planned);
}

#[tokio::test]
async fn a_pitch_answers_a_request_that_waits_in_the_backlog_only() {
    let opened = opened();
    let project = &opened.project;
    create(project, request(false)).await.unwrap();
    let err = create(project, pitch(vec![req()])).await.unwrap_err();
    assert!(err.to_string().contains("backlog"), "{err}");
    let err = create(
        project,
        Definition::Pitch(
            Pitch::new(
                pit(),
                "T",
                "P",
                vec![],
                vec![TicketId::new(TicketType::Request, 9)],
                None,
            )
            .unwrap(),
        ),
    )
    .await
    .unwrap_err();
    assert!(err.to_string().contains("exist"), "{err}");
}

fn template() -> minifactory_model::decision::Template {
    minifactory_model::decision::Template {
        kind: minifactory_model::decision::DecisionKind::Product,
        decided: "Bet".to_owned(),
        gain: "g".to_owned(),
        risk: "r".to_owned(),
        size: minifactory_model::decision::Size::M,
        size_means: String::new(),
        review_if: "x".to_owned(),
        from: "PIT-0001".to_owned(),
    }
}

#[tokio::test]
async fn dropping_a_pitch_gives_its_requests_back_to_the_backlog() {
    let opened = opened();
    let project = &opened.project;
    create(project, request(true)).await.unwrap();
    let sequence = shaped(project, vec![req()]).await;
    assert_eq!(ticket_status(project).await, TicketStatus::Shaping);
    append(
        project,
        EntityId::Pitch(pit()),
        sequence,
        event(PitchEvent::Dropped {
            pitch: pit(),
            reason: "Not now.".to_owned(),
        }),
    )
    .await
    .unwrap();
    assert_eq!(ticket_status(project).await, TicketStatus::Backlog);
}

#[tokio::test]
async fn a_bet_decision_must_be_of_kind_product_and_a_request_is_named_once() {
    let opened = opened();
    let project = &opened.project;
    create(project, request(true)).await.unwrap();
    assert!(create(project, pitch(vec![req(), req()])).await.is_err());
    shaped(project, vec![req()]).await;
    let plain = Definition::Decision(Decision::new(dec(), "Bet").authorizing(Authorizes::Bet {
        pitch: pit(),
        into: None,
    }));
    let err = create(project, plain).await.unwrap_err();
    assert!(err.to_string().contains("product"), "{err}");
}
