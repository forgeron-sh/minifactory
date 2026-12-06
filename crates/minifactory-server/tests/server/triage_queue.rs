//! MIS-0285 milestone 2: the server queues the triage job. Tickets that enter triage
//! together make one job after the settle time, never while a job is queued or running,
//! with the oldest tickets that carry no recommendation and were not offered before. The
//! clock is the tests': a tick names the second it happens at.

use minifactory_model::note::Priority;
use minifactory_model::schedule::JobKind;
use minifactory_model::{
    Advice, Dispatch, Ending, EntityId, Role, SessionEvent, Setting, TicketEvent, TicketId,
    Timestamp,
};
use minifactory_protocol::{
    Append, ChangeSettings, Command, EndSession, Event, Finish, Job, Outcome, Release, TokenKind,
};
use minifactory_server::{Caller, JobInfo, Project, Work};

use crate::jobs::{anything, claim, jobs, ready, runner, setting};
use crate::triage_job::{at, bug, scoped, written};
use crate::writer::{create, human, opened};

async fn tick(project: &Project, seconds: u64) {
    project
        .write(runner(0), Work::Expire { at: seconds })
        .await
        .unwrap();
}

async fn triage_jobs(project: &Project) -> Vec<JobInfo> {
    jobs(project)
        .await
        .into_iter()
        .filter(|job| job.kind == JobKind::Triage)
        .collect()
}

async fn claim_triage(project: &Project, seconds: u64) -> Option<Job> {
    claim(project, &runner(1), anything(), seconds)
        .await
        .unwrap()
        .filter(|job| job.kind == JobKind::Triage)
}

async fn end(project: &Project, job: &Job, outcome: Outcome, seconds: u64) {
    let sequence = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let end = EndSession {
        actor: Role::Triage,
        id: job.session,
        sequence,
        event: SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(seconds),
            how: Ending::Exited {
                code: i32::from(outcome == Outcome::Failed),
            },
        },
        log_actor: Role::Triage,
    };
    let work = Work::Finish {
        job: job.id,
        finish: Finish { outcome, end },
        log: Vec::new(),
        at: seconds,
    };
    project.write(scoped(job), work).await.unwrap();
}

async fn tickets(project: &Project, numbers: std::ops::RangeInclusive<u32>) {
    for number in numbers {
        create(project, written(number)).await.unwrap();
    }
}

fn batch(job: &Job) -> Vec<u32> {
    job.batch.iter().map(|ticket| ticket.number()).collect()
}

#[tokio::test]
async fn five_tickets_entering_triage_together_queue_one_job_after_the_settle_time() {
    let opened = opened();
    let project = &opened.project;
    // The tickets were written at seconds 11 to 15; the settle time is a minute.
    tickets(project, 1..=5).await;
    tick(project, 20).await;
    tick(project, 70).await;
    assert!(triage_jobs(project).await.is_empty(), "not before the wait");
    tick(project, 71).await;
    assert_eq!(triage_jobs(project).await.len(), 1);
    // More ticks, and a claim, make no second job.
    tick(project, 500).await;
    let job = claim_triage(project, 501)
        .await
        .expect("the job is claimed");
    assert_eq!(batch(&job), vec![1, 2, 3, 4, 5]);
    tick(project, 900).await;
    assert_eq!(triage_jobs(project).await.len(), 1);
}

#[tokio::test]
async fn no_second_job_while_one_lives_and_the_next_batch_is_the_next_oldest() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::TriageBatch(2)).await;
    tickets(project, 1..=5).await;
    tick(project, 100).await;
    let first = claim_triage(project, 101).await.expect("a first job");
    assert_eq!(batch(&first), vec![1, 2], "the oldest two");
    // A ticket written while the job runs waits for the job to end.
    create(project, written(6)).await.unwrap();
    tick(project, 150).await;
    assert_eq!(triage_jobs(project).await.len(), 1);
    end(project, &first, Outcome::Done, 160).await;
    // Tickets 1 and 2 stay in triage with no recommendation: they were offered, not again.
    tick(project, 161).await;
    let second = claim_triage(project, 162).await.expect("a second job");
    assert_eq!(batch(&second), vec![3, 4]);
    end(project, &second, Outcome::Done, 170).await;
    tick(project, 171).await;
    let third = claim_triage(project, 172).await.expect("a third job");
    assert_eq!(batch(&third), vec![5, 6]);
    end(project, &third, Outcome::Done, 180).await;
    tick(project, 181).await;
    assert_eq!(
        triage_jobs(project).await.len(),
        3,
        "nothing is left to offer"
    );
}

#[tokio::test]
async fn a_ticket_with_a_standing_recommendation_is_not_in_a_batch() {
    let opened = opened();
    let project = &opened.project;
    tickets(project, 1..=3).await;
    let sequence = project
        .entity(EntityId::Ticket(bug(2)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let recommend = Work::Command(Command::Append(Append {
        actor: Role::Triage,
        id: EntityId::Ticket(bug(2)),
        sequence,
        event: Event::Ticket(TicketEvent::Recommended {
            by: Role::Triage,
            at: at(30),
            advice: Advice::Accept {
                priority: Priority::Low,
            },
        }),
    }));
    project
        .write(Caller::new("tok-triage", TokenKind::Runner), recommend)
        .await
        .unwrap();
    tick(project, 200).await;
    let job = claim_triage(project, 201).await.expect("the job");
    assert_eq!(batch(&job), vec![1, 3]);
}

#[tokio::test]
async fn the_tickets_of_a_failed_job_are_offered_again() {
    let opened = opened();
    let project = &opened.project;
    tickets(project, 1..=2).await;
    tick(project, 200).await;
    let first = claim_triage(project, 201).await.expect("the job");
    end(project, &first, Outcome::Failed, 202).await;
    tick(project, 203).await;
    let second = claim_triage(project, 204).await.expect("a job again");
    assert_eq!(batch(&second), vec![1, 2]);
}

#[tokio::test]
async fn under_manual_the_job_waits_held_and_run_triage_releases_it() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Triage(Dispatch::Manual)).await;
    ready(project, 1, |_| {}).await;
    tickets(project, 1..=2).await;
    tick(project, 200).await;
    let waiting = triage_jobs(project).await;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].state, "held");
    // The flow's dispatch is its own: the mission's job goes, the triage job does not.
    let flow = claim(project, &runner(1), anything(), 201)
        .await
        .unwrap()
        .expect("the mission's job");
    assert_eq!(flow.kind, JobKind::Flow);
    assert!(
        claim(project, &runner(2), anything(), 202)
            .await
            .unwrap()
            .is_none()
    );
    let release = Release {
        missions: Vec::new(),
        triage: true,
    };
    project
        .write(human(), Work::Release(release))
        .await
        .unwrap();
    assert_eq!(triage_jobs(project).await[0].state, "queued");
    let job = claim_triage(project, 203).await.expect("released");
    assert_eq!(batch(&job), vec![1, 2]);
}

#[tokio::test]
async fn under_auto_triage_a_manual_dispatch_holds_the_flow_and_not_the_triage_job() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Dispatch(Dispatch::Manual)).await;
    tickets(project, 1..=1).await;
    tick(project, 200).await;
    assert!(claim_triage(project, 201).await.is_some());
}

#[tokio::test]
async fn run_triage_makes_the_job_at_once_whatever_the_settle_time() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::TriageSettle(3_600)).await;
    tickets(project, 1..=2).await;
    tick(project, 200).await;
    assert!(triage_jobs(project).await.is_empty());
    let release = Release {
        missions: Vec::new(),
        triage: true,
    };
    project
        .write(human(), Work::Release(release))
        .await
        .unwrap();
    assert_eq!(triage_jobs(project).await.len(), 1);
    // Only the human releases it.
    let refused = project
        .write(
            runner(1),
            Work::Release(Release {
                missions: Vec::new(),
                triage: true,
            }),
        )
        .await;
    assert!(refused.is_err());
    let settings = ChangeSettings {
        actor: Role::Triage,
        setting: Setting::TriageBatch(1),
    };
    assert!(
        project
            .write(runner(1), Work::Command(Command::ChangeSettings(settings)))
            .await
            .is_err()
    );
}
