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
        assert_eq!(
            state(project).await.0,
            MissionState::Running,
            "round {round}"
        );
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
