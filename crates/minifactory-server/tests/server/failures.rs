//! MIS-0287 milestone 1: a mission whose jobs keep failing is held, not queued again.

use minifactory_model::{Ending, EntityId, MissionState, Role, SessionEvent, Timestamp};
use minifactory_protocol::{EndSession, Entity, Job};
use minifactory_server::{Project, Work};

use crate::common::*;
use crate::jobs::{T, anything, claim, ready, runner, scoped};
use crate::writer::opened;

/// Ends the session of `job` with `code`, through its own token.
async fn end(project: &Project, job: &Job, code: i32, at: u64) {
    let sequence = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let command = EndSession {
        actor: Role::Coder,
        id: job.session,
        sequence,
        event: SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(at),
            how: Ending::Exited { code },
        },
        log_actor: Role::Coder,
    };
    project
        .write(
            scoped(job),
            Work::EndSession {
                command,
                log: Vec::new(),
            },
        )
        .await
        .unwrap();
}

async fn next(project: &Project, at: u64) -> Option<Job> {
    claim(project, &runner(1), anything(), at).await.unwrap()
}

async fn state(project: &Project) -> (MissionState, Option<String>) {
    match project
        .entity(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .unwrap()
        .entity
    {
        Entity::Mission(snapshot) => (snapshot.state, snapshot.held.map(|hold| hold.reason)),
        other => panic!("a mission was read as {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_third_failed_job_in_a_row_holds_the_mission_with_the_reason() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    for round in 0..2 {
        let job = next(project, T + round).await.expect("a job is queued");
        end(project, &job, 1, T + round + 1).await;
        assert_ne!(state(project).await.0, MissionState::Held, "round {round}");
    }
    let job = next(project, T + 10).await.expect("a job is queued");
    end(project, &job, 1, T + 11).await;
    let (held, reason) = state(project).await;
    assert_eq!(held, MissionState::Held);
    let reason = reason.expect("a hold has a reason");
    assert!(reason.contains("3 times"), "{reason}");
    assert!(next(project, T + 20).await.is_none(), "no job once held");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_job_that_succeeds_between_failures_starts_the_count_again() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    for (round, code) in [1, 1, 0, 1, 1].into_iter().enumerate() {
        let at = T + u64::try_from(round).unwrap() * 10;
        let job = next(project, at).await.expect("a job is queued");
        end(project, &job, code, at + 1).await;
    }
    assert_ne!(state(project).await.0, MissionState::Held);
    assert!(next(project, T + 100).await.is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_runner_records_the_cost_of_a_session_the_agent_ended_itself() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    let job = next(project, T).await.expect("a job is queued");
    end(project, &job, 0, T + 1).await;
    let read = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap();
    let cost = minifactory_model::SessionCost {
        model: Some("claude-sonnet-5-5".to_owned()),
        input_tokens: 10,
        output_tokens: 5,
        cached_input_tokens: 0,
        cache_creation_tokens: 0,
        cost_micros_usd: 1_500,
    };
    let append = minifactory_protocol::Append {
        actor: Role::Coder,
        id: EntityId::Session(job.session),
        sequence: read.sequence,
        event: minifactory_protocol::Event::Session(SessionEvent::Costed {
            at: Timestamp::from_unix_seconds(T + 20),
            cost: cost.clone(),
        }),
    };
    project
        .write(
            runner(1),
            Work::Command(minifactory_protocol::Command::Append(append)),
        )
        .await
        .unwrap();
    let Entity::Session(session) = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap()
        .entity
    else {
        panic!("a session was read as another kind");
    };
    assert_eq!(session.cost, Some(cost));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_job_token_pulls_a_drive_outside_its_mission_but_writes_only_its_own() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    crate::writer::create(project, minifactory_protocol::Definition::Drive(drive(1)))
        .await
        .unwrap();
    let job = next(project, T).await.expect("a job is queued");
    let batch = |id: &str, changes| minifactory_protocol::FilesBatch {
        batch: id.to_owned(),
        drive: minifactory_model::DriveId::new(1),
        session: job.session,
        actor: Role::Coder,
        since: None,
        changes,
    };
    project
        .write(scoped(&job), Work::Files(batch("pull", Vec::new())))
        .await
        .expect("a pull changes nothing");
    let change = minifactory_protocol::FileChange {
        path: "a.txt".to_owned(),
        base: None,
        content: Some(b"x".to_vec()),
    };
    let refused = project
        .write(scoped(&job), Work::Files(batch("push", vec![change])))
        .await
        .unwrap_err();
    assert!(
        matches!(refused, minifactory_protocol::Refusal::Forbidden { .. }),
        "{refused:?}"
    );
}
