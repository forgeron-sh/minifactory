//! MIS-0167 milestone 1: the server hands each job to a free runner by itself under
//! `dispatch = auto`, holds it under `manual` until the human releases it, and a mission
//! runs from `ready` to merged with fake runners. No runner starts a process here: the
//! server only decides who gets which job.

use std::sync::Arc;

use minifactory_model::{
    Declaration, Dispatch, Ending, EntityId, MilestoneEvent, MissionState, Role, SessionEvent,
    Setting, Timestamp,
};
use minifactory_protocol::{EndSession, Entity, Finish, Job, Outcome, Refusal, Release, Released};
use minifactory_server::change_flow::open_change_for;
use minifactory_server::checks_flow::{self, Seen};
use minifactory_server::code::CodeBackend;
use minifactory_server::merge_flow::{self, Merging};
use minifactory_server::{Done, Project, Work};

use crate::common::*;
use crate::github::state;
use crate::jobs::{T, anything, claim, jobs, open_jobs, ready, runner, scoped, setting, state_of};
use crate::merge::{Fake, declare, merged_events};
use crate::writer::{human, opened};

async fn release(project: &Project, missions: &[u32], triage: bool) -> Released {
    let release = Release {
        missions: missions.iter().map(|number| mis(*number)).collect(),
        triage,
    };
    match project
        .write(human(), Work::Release(release))
        .await
        .unwrap()
    {
        Done::Released(released) => released,
        other => panic!("a release answered {other:?}"),
    }
}

/// The job's session ends with its job, as a runner does when its agent exits.
async fn finish(project: &Project, job: &Job, role: Role, at: u64) {
    let sequence = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let end = EndSession {
        actor: role,
        id: job.session,
        sequence,
        event: SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(at),
            how: Ending::Exited { code: 0 },
        },
        log_actor: role,
    };
    let work = Work::Finish {
        job: job.id,
        finish: Finish {
            outcome: Outcome::Done,
            end,
        },
        log: Vec::new(),
        at,
    };
    project.write(scoped(job), work).await.unwrap();
}

#[tokio::test]
async fn under_auto_a_free_runner_takes_a_job_with_no_command() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    assert_eq!(state_of(&jobs(project).await, 1), "queued");
    let job = claim(project, &runner(1), anything(), T).await.unwrap();
    assert!(job.is_some(), "the job needed no `run`");
}

#[tokio::test]
async fn under_manual_a_job_waits_held_until_run_releases_it() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    ready(project, 1, |_| {}).await;
    assert_eq!(state_of(&jobs(project).await, 1), "held");
    assert!(
        claim(project, &runner(1), anything(), T)
            .await
            .unwrap()
            .is_none(),
        "a runner is free and still gets nothing"
    );

    let released = release(project, &[1], false).await;
    assert!(released.none.is_empty());
    assert_eq!(released.waiting.len(), 1);
    assert_eq!(released.waiting[0].state, "queued");
    assert_eq!(released.waiting[0].ahead, 0);
    assert_eq!(state_of(&jobs(project).await, 1), "queued");
    assert!(
        claim(project, &runner(1), anything(), T + 1)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn a_release_says_where_each_job_waits_and_leaves_the_others_held() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    for number in 1..=3 {
        ready(project, number, |_| {}).await;
    }
    let released = release(project, &[3, 2], false).await;
    let ahead: Vec<(String, u64)> = released
        .waiting
        .iter()
        .map(|job| (job.mission.unwrap().to_string(), job.ahead))
        .collect();
    assert_eq!(
        ahead,
        [("MIS-0003".to_owned(), 1), ("MIS-0002".to_owned(), 0)],
        "the older job goes first, and the held one is nobody's turn"
    );
    let all = jobs(project).await;
    assert_eq!(state_of(&all, 1), "held");
    assert_eq!(state_of(&all, 2), "queued");
    assert_eq!(state_of(&all, 3), "queued");
    let first = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.mission, Some(mis(2)));
}

#[tokio::test]
async fn a_release_of_a_mission_the_flow_calls_nothing_for_says_so() {
    let opened = opened();
    let project = &opened.project;
    let released = release(project, &[7], false).await;
    assert!(released.waiting.is_empty());
    assert_eq!(released.none, [mis(7)]);
}

#[tokio::test]
async fn setting_dispatch_back_to_auto_lets_held_jobs_go() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    ready(project, 1, |_| {}).await;
    assert_eq!(state_of(&jobs(project).await, 1), "held");
    setting(project, Setting::Dispatch(Dispatch::Auto)).await;
    assert_eq!(state_of(&jobs(project).await, 1), "queued");
    assert!(
        claim(project, &runner(1), anything(), T)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn a_job_queued_under_auto_is_held_when_the_setting_flips_to_manual() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    assert_eq!(state_of(&jobs(project).await, 1), "held");
    assert!(
        claim(project, &runner(1), anything(), T)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn a_release_naming_a_mission_with_no_job_releases_nothing() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    ready(project, 1, |_| {}).await;
    let released = release(project, &[1, 7], false).await;
    assert_eq!(released.none, [mis(7)]);
    assert!(released.waiting.is_empty());
    assert_eq!(state_of(&jobs(project).await, 1), "held");
}

#[tokio::test]
async fn only_the_human_releases_a_job() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    ready(project, 1, |_| {}).await;
    let work = Work::Release(Release {
        missions: vec![mis(1)],
        triage: false,
    });
    let refused = project.write(runner(1), work).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    assert_eq!(state_of(&jobs(project).await, 1), "held");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_mission_runs_from_ready_to_merged_on_two_fake_runners() {
    let opened = opened();
    let project = &opened.project;
    let fake = Fake::new();
    let backend: Arc<dyn CodeBackend> = fake.clone();
    ready(project, 1, |_| {}).await;

    // Two runners are free at once: one gets the coder's job and the other nothing.
    let (one, two) = (runner(1), runner(2));
    let (first, second) = tokio::join!(
        claim(project, &one, anything(), T),
        claim(project, &two, anything(), T)
    );
    let (first, second) = (first.unwrap(), second.unwrap());
    assert_eq!(
        usize::from(first.is_some()) + usize::from(second.is_some()),
        1,
        "the job went to one runner"
    );
    let coder = first.or(second).unwrap();
    assert_eq!(coder.needs.role, Role::Coder);

    let milestone = mil(1);
    let hash = |text: &str| text.parse().unwrap();
    for declaration in [
        Declaration::Milestone(MilestoneEvent::Started { milestone }),
        Declaration::Milestone(MilestoneEvent::TestsWritten {
            milestone,
            tests: hash("aa"),
        }),
        Declaration::Milestone(MilestoneEvent::ImplementationDone {
            milestone,
            tree: hash("bb"),
        }),
        Declaration::Milestone(MilestoneEvent::Done {
            milestone,
            at: t(10),
        }),
    ] {
        declare(project, scoped(&coder), Role::Coder, declaration).await;
    }
    assert_eq!(state(project).await, MissionState::Review);
    finish(project, &coder, Role::Coder, T + 60).await;

    // The change opens and its checks pass, as the server's own flows do on the host.
    assert!(
        open_change_for(project, &backend, "acme/app", mis(1))
            .await
            .unwrap()
    );
    let seen = checks_flow::refresh(project, &backend, "acme/app", mis(1), None)
        .await
        .unwrap();
    assert_eq!(seen, Seen::Passed);

    // The flow now calls for a reviewer, and the next free runner takes it.
    let reviewer = claim(project, &runner(2), anything(), T + 120)
        .await
        .unwrap()
        .expect("a reviewer job waits");
    assert_eq!(reviewer.needs.role, Role::Reviewer);
    // MIS-0277: the reviewer's token reads the pack of its own role, and not the coder's.
    project
        .workspace_for(&scoped(&reviewer), mis(1), Role::Reviewer)
        .await
        .unwrap();
    let refusal = project
        .workspace_for(&scoped(&reviewer), mis(1), Role::Coder)
        .await
        .unwrap_err()
        .to_string();
    assert!(
        refusal.contains("reviewer") && refusal.contains("coder"),
        "{refusal}"
    );
    declare(
        project,
        scoped(&reviewer),
        Role::Reviewer,
        Declaration::Valid,
    )
    .await;
    finish(project, &reviewer, Role::Reviewer, T + 180).await;

    let merging = merge_flow::merge_for(project, &backend, "acme/app", mis(1))
        .await
        .unwrap();
    assert_eq!(merging, Merging::Merged);
    assert_eq!(fake.merges(), 1);
    assert_eq!(merged_events(project).await, 1);
    assert_eq!(open_jobs(&jobs(project).await), 0, "nothing is left to run");
    let entity = project.entity(EntityId::Mission(mis(1))).await.unwrap();
    assert!(matches!(entity.unwrap().entity, Entity::Mission(_)));
}
