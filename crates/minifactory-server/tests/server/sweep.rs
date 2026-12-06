//! MIS-0251 milestone 2: the server's tick assumes the questions whose delay has passed,
//! as the policy, once, and nobody else can write as the policy.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use minifactory_model::{
    EntityId, Question, QuestionEvent, QuestionId, QuestionState, Role, Timestamp,
};
use minifactory_protocol::{Append, Command, Definition, Entity, Event, Kind, Refusal, TokenKind};
use minifactory_server::sweep::sweep;
use minifactory_server::{Caller, Project, Work};

use crate::common::*;
use crate::writer::{create, create_as, human, opened};

const DAY: u64 = 86_400;
const NOW: u64 = 100 * DAY;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn asked(number: u32, ago: u64) -> Question {
    let base = Question::ask(
        QuestionId::new(number),
        mis(1),
        minifactory_model::SessionId::new(2),
        Role::Coder,
        "Keep the old flag?",
        Vec::new(),
        at(NOW - ago),
    )
    .unwrap();
    Question {
        blocking: false,
        ..base
    }
    .assuming("keep it")
    .unwrap()
}

async fn states(project: &Project) -> Vec<QuestionState> {
    project
        .entities(Kind::Question)
        .await
        .unwrap()
        .into_iter()
        .map(|item| match item.entity {
            Entity::Question(question) => question.state(),
            other => panic!("not a question: {other:?}"),
        })
        .collect()
}

async fn three_questions(project: &Project) {
    for (number, ago) in [(1, 3 * DAY), (2, DAY), (3, 3600)] {
        create(project, Definition::Question(asked(number, ago)))
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn the_sweep_assumes_what_is_due_and_what_comes_due_later() {
    let opened = opened();
    let project = &opened.project;
    three_questions(project).await;
    // The default delay is two days.
    assert_eq!(sweep(project, at(NOW)).await.unwrap(), 1);
    assert_eq!(
        states(project).await,
        [
            QuestionState::Assumed,
            QuestionState::Open,
            QuestionState::Open
        ]
    );
    assert_eq!(sweep(project, at(NOW + DAY)).await.unwrap(), 1);
    assert_eq!(
        states(project).await,
        [
            QuestionState::Assumed,
            QuestionState::Assumed,
            QuestionState::Open
        ]
    );
}

#[tokio::test]
async fn a_sweep_twice_and_after_a_restart_writes_each_assumption_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    {
        let project = Project::open("demo", &path).unwrap();
        three_questions(&project).await;
        assert_eq!(sweep(&project, at(NOW)).await.unwrap(), 1);
        assert_eq!(sweep(&project, at(NOW)).await.unwrap(), 0);
    }
    let restarted = Project::open("demo", &path).unwrap();
    assert_eq!(sweep(&restarted, at(NOW)).await.unwrap(), 0);
    let history = restarted
        .history(EntityId::Question(QuestionId::new(1)))
        .await
        .unwrap();
    assert_eq!(history.len(), 2);
}

#[tokio::test]
async fn the_assumption_is_the_policys_and_carries_no_token() {
    let opened = opened();
    let project = &opened.project;
    three_questions(project).await;
    sweep(project, at(NOW)).await.unwrap();
    let history = project
        .history(EntityId::Question(QuestionId::new(1)))
        .await
        .unwrap();
    let assumed = history.last().unwrap();
    assert_eq!(assumed.actor, Role::Policy);
    assert_eq!(assumed.token, "");
    // The creation keeps its own token.
    assert_eq!(history.first().unwrap().token, "tok-human");
}

#[tokio::test]
async fn no_token_of_any_kind_writes_as_the_policy_or_assumes_by_hand() {
    let opened = opened();
    let project = &opened.project;
    create(project, Definition::Question(asked(1, 3 * DAY)))
        .await
        .unwrap();
    let id = EntityId::Question(QuestionId::new(1));
    for kind in [TokenKind::Owner, TokenKind::Human, TokenKind::Runner] {
        for actor in [Role::Policy, HUMAN, Role::Coder] {
            let work = Work::Command(Command::Append(Append {
                actor,
                id,
                sequence: 1,
                event: Event::Question(QuestionEvent::Assumed { at: at(NOW) }),
            }));
            let refused = project
                .write(Caller::new(format!("tok-{kind:?}"), kind), work)
                .await
                .unwrap_err();
            assert!(
                matches!(refused, Refusal::Forbidden { .. } | Refusal::Model { .. }),
                "{kind:?} {actor}: {refused:?}"
            );
        }
    }
    assert_eq!(states(project).await, [QuestionState::Open]);
    // Creating a record as the policy is refused too.
    let refused = create_as(
        project,
        human(),
        Role::Policy,
        Definition::Question(asked(2, 0)),
    )
    .await
    .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
}

#[tokio::test(start_paused = true)]
async fn a_failing_sweep_is_said_once_and_the_next_tick_runs() {
    let said = Arc::new(Mutex::new(Vec::new()));
    let runs = Arc::new(Mutex::new(0_u32));
    let (said_in, runs_in) = (Arc::clone(&said), Arc::clone(&runs));
    let task = tokio::spawn(minifactory_server::sweep::run(
        Duration::from_secs(5),
        move || {
            let runs = Arc::clone(&runs_in);
            async move {
                let mut runs = runs.lock().unwrap();
                *runs += 1;
                if *runs <= 3 {
                    Err(Refusal::internal("the writer is down"))
                } else {
                    Ok(1)
                }
            }
        },
        move |text| said_in.lock().unwrap().push(text.to_owned()),
    ));
    tokio::time::sleep(Duration::from_secs(22)).await;
    task.abort();
    assert!(*runs.lock().unwrap() >= 5);
    assert_eq!(said.lock().unwrap().len(), 1);
}

/// MIS-0181: the policies of the gates that start a delivery and validate a mission.
mod gates {
    use minifactory_model::{
        DecisionId, Delivery, DeliveryEvent, DeliveryId, DeliveryStatus, Gate, HumanForm,
        MissionState, Origin, Policy, Setting,
    };
    use minifactory_protocol::ChangeSettings;

    use super::*;

    async fn set_policy(project: &Project, gate: Gate, policy: Policy) {
        let work = Work::Command(Command::ChangeSettings(ChangeSettings {
            actor: Role::Human(HumanForm::Terminal),
            setting: Setting::Gate(gate, policy),
        }));
        project.write(human(), work).await.unwrap();
    }

    async fn mission_state(project: &Project) -> MissionState {
        match project.entity(EntityId::Mission(mis(1))).await.unwrap() {
            Some(minifactory_protocol::Versioned {
                entity: Entity::Mission(snapshot),
                ..
            }) => snapshot.state,
            other => panic!("{other:?}"),
        }
    }

    #[tokio::test]
    async fn a_draft_mission_is_validated_by_the_policy_only_when_the_gate_says_so() {
        let opened = opened();
        let project = &opened.project;
        create(project, Definition::Mission(mission(1, &[])))
            .await
            .unwrap();
        let since = project
            .history(EntityId::Mission(mis(1)))
            .await
            .unwrap()
            .last()
            .unwrap()
            .time;

        // `human` is the default: the sweep leaves the draft alone.
        assert_eq!(sweep(project, at(since + 90 * DAY)).await.unwrap(), 0);
        assert_eq!(mission_state(project).await, MissionState::Draft);

        set_policy(project, Gate::ValidateMission, Policy::Veto { delay: 600 }).await;
        assert_eq!(sweep(project, at(since + 599)).await.unwrap(), 0);
        assert_eq!(sweep(project, at(since + 600)).await.unwrap(), 1);
        assert_eq!(mission_state(project).await, MissionState::Ready);
        let validated = project
            .history(EntityId::Mission(mis(1)))
            .await
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(validated.actor, Role::Policy);
        assert_eq!(validated.token, "");
    }

    #[tokio::test]
    async fn a_planned_delivery_is_started_by_the_policy_on_auto() {
        let opened = opened();
        let project = &opened.project;
        let id = DeliveryId::new(1);
        create(
            project,
            Definition::Delivery(
                Delivery::new(id, "Title", "Goal", Origin::Steward, None).unwrap(),
            ),
        )
        .await
        .unwrap();
        crate::writer::append(
            project,
            EntityId::Delivery(id),
            1,
            Event::Delivery(DeliveryEvent::Planned {
                delivery: id,
                decision: DecisionId::new(3),
            }),
        )
        .await
        .unwrap();
        assert_eq!(sweep(project, at(NOW)).await.unwrap(), 0);
        set_policy(project, Gate::StartDelivery, Policy::Auto).await;
        assert_eq!(sweep(project, at(NOW)).await.unwrap(), 1);
        match project.entity(EntityId::Delivery(id)).await.unwrap() {
            Some(minifactory_protocol::Versioned {
                entity: Entity::Delivery(delivery),
                ..
            }) => assert_eq!(delivery.status, DeliveryStatus::Active),
            other => panic!("{other:?}"),
        }
    }
}
