//! MIS-0166 milestone 1: jobs created by the writer, claimed on a lease with a job token,
//! matched by needs, priority and budget. The clock is the tests': every claim, heartbeat
//! and expiry names the second it happens at.

use std::sync::Arc;

use minifactory_model::schedule::{Account, Billing, Isolation, LEASE_SECONDS, Offer, Pool};
use minifactory_model::{AgentRole, Effort};
use minifactory_model::{
    Change, Difficulty, Ending, EntityId, Group, MilestoneEvent, MissionEvent, ModelName, Role,
    SessionEnd, SessionEvent, SessionId, Setting, Timestamp,
};
use minifactory_protocol::{
    ChangeSettings, Claim, Command, Definition, EndSession, Entity, Finish, Job, JobScope, Outcome,
    Refusal, TokenKind, Usage,
};
use minifactory_server::{Caller, Done, JobInfo, Project, Server, Work};

use crate::common::*;
use crate::writer::{create, human, opened};

/// 2026-12-05, a Saturday, in the middle of the month.
pub(crate) const T: u64 = 1_796_083_200 + 4 * 86_400;

pub(crate) fn runner(n: u32) -> Caller {
    Caller::new(format!("tok-runner-{n}"), TokenKind::Runner)
}

fn model(name: &str) -> ModelName {
    ModelName::try_from(name.to_owned()).unwrap()
}

fn offer(tools: &[&str], models: &[&str], builds: bool) -> Offer {
    Offer {
        agent_tools: tools.iter().map(|tool| (*tool).to_owned()).collect(),
        models: models.iter().map(|name| model(name)).collect(),
        builds,
        ..Offer::default()
    }
}

pub(crate) fn anything() -> Offer {
    offer(&["claude"], &[], true)
}

pub(crate) async fn claim(
    project: &Project,
    caller: &Caller,
    offer: Offer,
    at: u64,
) -> Result<Option<Job>, Refusal> {
    let claim = Claim {
        offer,
        host: "laptop".to_owned(),
    };
    match project
        .write(caller.clone(), Work::Claim { claim, at })
        .await?
    {
        Done::Claimed { taken, .. } => Ok(taken.map(|taken| taken.job)),
        other => panic!("a claim answered {other:?}"),
    }
}

pub(crate) fn scoped(job: &Job) -> Caller {
    Caller::job(
        format!("tok-job-{}", job.id),
        JobScope {
            job: job.id,
            mission: job.mission,
            session: job.session,
        },
    )
}

async fn heartbeat(project: &Project, job: &Job, cost: u64, at: u64) -> Result<u64, Refusal> {
    let usage = Usage {
        cost_micros_usd: cost,
        ..Usage::default()
    };
    match project
        .write(
            scoped(job),
            Work::Heartbeat {
                job: job.id,
                usage,
                at,
            },
        )
        .await?
    {
        Done::Leased { lease, .. } => Ok(lease.lease_expires),
        other => panic!("a heartbeat answered {other:?}"),
    }
}

async fn expire(project: &Project, at: u64) -> bool {
    match project.write(runner(0), Work::Expire { at }).await.unwrap() {
        Done::Expired(written) => written.is_some(),
        other => panic!("an expiry answered {other:?}"),
    }
}

/// A mission made ready by its human: the flow then calls for a coder.
pub(crate) async fn ready(
    project: &Project,
    number: u32,
    configure: impl FnOnce(&mut minifactory_model::Mission),
) {
    let mut mission = mission(number, &[number]);
    configure(&mut mission);
    create(project, Definition::Mission(mission)).await.unwrap();
    // Each mission has one milestone, at position 1, which the plan needs.
    let first = minifactory_model::Milestone::new(
        mil(number),
        mis(number),
        std::num::NonZeroU32::new(1).unwrap(),
        "first",
    );
    create(project, Definition::Milestone(first)).await.unwrap();
    let work = Work::Command(Command::Group(minifactory_protocol::GroupWrite {
        actor: HUMAN,
        mission: mis(number),
        changes: Group::new(vec![Change::Mission(MissionEvent::Validated {
            mission: mis(number),
        })]),
        read: Vec::new(),
    }));
    project.write(human(), work).await.unwrap();
}

pub(crate) async fn setting(project: &Project, setting: Setting) {
    let work = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: HUMAN,
        setting,
    }));
    project.write(human(), work).await.unwrap();
}

pub(crate) async fn jobs(project: &Project) -> Vec<JobInfo> {
    project.jobs().await.unwrap()
}

pub(crate) fn state_of(jobs: &[JobInfo], id: u64) -> String {
    jobs.iter().find(|job| job.id == id).unwrap().state.clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn twenty_claims_for_five_jobs_give_each_job_to_one_runner() {
    let opened = opened();
    for number in 1..=5 {
        ready(&opened.project, number, |_| {}).await;
    }
    let mut tasks = Vec::new();
    for n in 1..=20 {
        let project = Arc::clone(&opened.project);
        tasks.push(tokio::spawn(async move {
            claim(&project, &runner(n), anything(), T).await.unwrap()
        }));
    }
    let mut got = Vec::new();
    for task in tasks {
        got.push(task.await.unwrap());
    }
    let mut taken: Vec<&Job> = got.iter().flatten().collect();
    assert_eq!(taken.len(), 5, "five claims get a job and fifteen get none");
    taken.sort_by_key(|job| job.id);
    taken.dedup_by_key(|job| job.id);
    assert_eq!(taken.len(), 5, "no job went to two runners");
    let mut sessions: Vec<SessionId> = taken.iter().map(|job| job.session).collect();
    sessions.sort();
    sessions.dedup();
    assert_eq!(sessions.len(), 5, "each job has its own session");
    assert!(
        jobs(&opened.project)
            .await
            .iter()
            .all(|job| job.state == "leased")
    );
}

async fn human_writes(project: &Project, number: u32, event: MissionEvent) {
    let work = Work::Command(Command::Group(minifactory_protocol::GroupWrite {
        actor: HUMAN,
        mission: mis(number),
        changes: Group::new(vec![Change::Mission(event)]),
        read: Vec::new(),
    }));
    project.write(human(), work).await.unwrap();
}

pub(crate) fn open_jobs(all: &[JobInfo]) -> usize {
    all.iter()
        .filter(|job| job.state == "queued" || job.state == "leased")
        .count()
}

#[tokio::test]
async fn a_mission_has_one_open_job_and_a_job_nobody_wants_any_more_is_cancelled() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    let all = jobs(project).await;
    assert_eq!((all.len(), open_jobs(&all)), (1, 1), "{all:?}");
    assert_eq!(all[0].role, "coder");
    // Held: the flow calls for nothing, so the waiting job goes and no runner takes it.
    let held = MissionEvent::Held {
        mission: mis(1),
        reason: "wait".to_owned(),
        next: "release".to_owned(),
    };
    human_writes(project, 1, held).await;
    let all = jobs(project).await;
    assert_eq!(state_of(&all, 1), "cancelled");
    assert_eq!(open_jobs(&all), 0);
    assert!(
        claim(project, &runner(1), anything(), T)
            .await
            .unwrap()
            .is_none()
    );
    // Released: the mission is ready again and gets a new job, still only one open.
    human_writes(project, 1, MissionEvent::Released { mission: mis(1) }).await;
    let all = jobs(project).await;
    assert_eq!((all.len(), open_jobs(&all)), (2, 1), "{all:?}");
    assert_eq!(state_of(&all, 2), "queued");
    human_writes(project, 1, MissionEvent::Abandoned { mission: mis(1) }).await;
    assert_eq!(open_jobs(&jobs(project).await), 0);
}

#[tokio::test]
async fn a_job_token_writes_its_own_mission_and_session_and_nothing_else() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    ready(project, 2, |_| {}).await;
    let job = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(job.mission, Some(mis(1)));
    let token = scoped(&job);
    let started = |number: u32, caller: &Caller| {
        let work = Work::Command(Command::Group(minifactory_protocol::GroupWrite {
            actor: Role::Coder,
            mission: mis(number),
            changes: Group::new(vec![
                Change::Mission(MissionEvent::Started {
                    mission: mis(number),
                }),
                Change::Milestone(MilestoneEvent::Started {
                    milestone: mil(number),
                }),
            ]),
            read: Vec::new(),
        }));
        (caller.clone(), work)
    };
    let (caller, work) = started(1, &token);
    project.write(caller, work).await.unwrap();
    // The mission runs on, and its leased job is still the only one it has.
    let own: Vec<_> = jobs(project)
        .await
        .into_iter()
        .filter(|j| j.mission == Some(mis(1)))
        .collect();
    assert_eq!(own.len(), 1, "{own:?}");
    // The entity of another mission.
    let (caller, work) = started(2, &token);
    let refused = project.write(caller, work).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // A gate: the human's record, even on its own mission.
    let work = Work::Command(Command::Group(minifactory_protocol::GroupWrite {
        actor: HUMAN,
        mission: mis(1),
        changes: Group::new(vec![Change::Mission(MissionEvent::Abandoned {
            mission: mis(1),
        })]),
        read: Vec::new(),
    }));
    let refused = project.write(token.clone(), work).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    assert!(refused.to_string().contains("human"), "{refused}");
    // Nothing that is not its mission's or its session's: a decision, a setting.
    let refused = project
        .write(
            token.clone(),
            Work::Command(Command::ChangeSettings(ChangeSettings {
                actor: Role::Coder,
                setting: Setting::FixRounds(1),
            })),
        )
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    let refused = project
        .write(
            token.clone(),
            Work::Command(Command::Create(minifactory_protocol::Create {
                actor: Role::Coder,
                numbering: minifactory_protocol::Numbering::Next,
                definition: Definition::Decision(decision(1)),
            })),
        )
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // A job token claims nothing and heartbeats no other job.
    let refused = claim(project, &token, anything(), T).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    let other = claim(project, &runner(2), anything(), T)
        .await
        .unwrap()
        .unwrap();
    let refused = project
        .write(
            token,
            Work::Heartbeat {
                job: other.id,
                usage: Usage::default(),
                at: T,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // And a runner token does not heartbeat a job by its number.
    let refused = project
        .write(
            runner(1),
            Work::Heartbeat {
                job: job.id,
                usage: Usage::default(),
                at: T,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
}

#[tokio::test]
async fn a_job_token_gives_its_lease_back_and_the_job_waits_again_with_its_session_interrupted() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    let job = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
    // Not the job's own token: a runner's token cannot give a job back.
    let refused = project
        .write(
            runner(1),
            Work::GiveBack {
                job: job.id,
                at: T + 5,
            },
        )
        .await;
    assert!(refused.is_err(), "{refused:?}");
    project
        .write(
            scoped(&job),
            Work::GiveBack {
                job: job.id,
                at: T + 5,
            },
        )
        .await
        .unwrap();
    assert_eq!(state_of(&jobs(project).await, job.id), "queued");
    let Entity::Session(session) = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap()
        .entity
    else {
        panic!("a session")
    };
    assert!(
        matches!(
            session.end,
            Some(SessionEnd::Ended {
                how: Ending::Interrupted,
                ..
            })
        ),
        "{session:?}"
    );
    // The job is handed out again, and the old token no longer writes for it.
    let again = claim(project, &runner(2), anything(), T + 10)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(again.id, job.id);
    assert_ne!(again.session, job.session);
    let stale = project
        .write(
            scoped(&job),
            Work::GiveBack {
                job: job.id,
                at: T + 11,
            },
        )
        .await;
    assert!(stale.is_err(), "{stale:?}");
}

#[tokio::test]
async fn the_pools_a_runner_offered_are_listed_with_the_sessions_busy_in_each() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    ready(project, 2, |_| {}).await;
    let offer = with_pools(vec![
        pool("one", "max", Some(4), Billing::Subscription, &[]),
        pool("two", "api", None, Billing::Metered, &["fast"]),
    ]);
    let first = claim(project, &runner(1), offer.clone(), T)
        .await
        .unwrap()
        .unwrap();
    let listed = project.machines().await.unwrap();
    let busy: Vec<(String, u32)> = listed
        .iter()
        .map(|known| (known.pool.name.clone(), known.busy))
        .collect();
    // The pool with no account limit is the one a claim takes first.
    assert_eq!(busy, [("one".to_owned(), 0), ("two".to_owned(), 1)]);
    // A job ended, or put back, leaves no busy slot.
    project
        .write(
            scoped(&first),
            Work::GiveBack {
                job: first.id,
                at: T + 1,
            },
        )
        .await
        .unwrap();
    let busy: u32 = project
        .machines()
        .await
        .unwrap()
        .iter()
        .map(|known| known.busy)
        .sum();
    assert_eq!(busy, 0);
}

#[tokio::test]
async fn a_lease_not_renewed_for_five_minutes_requeues_its_job_and_loses_its_session() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    ready(project, 2, |_| {}).await;
    let silent = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
    let kept = claim(project, &runner(2), anything(), T)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(silent.lease_expires, T + LEASE_SECONDS);
    // The second job is renewed at the second minute, the first is not.
    let renewed = heartbeat(project, &kept, 0, T + 120).await.unwrap();
    assert_eq!(renewed, T + 120 + LEASE_SECONDS);
    assert!(!expire(project, T + LEASE_SECONDS - 1).await);
    assert_eq!(state_of(&jobs(project).await, silent.id), "leased");
    assert!(expire(project, T + LEASE_SECONDS).await);
    let all = jobs(project).await;
    assert_eq!(state_of(&all, silent.id), "queued");
    assert_eq!(state_of(&all, kept.id), "leased");
    let Entity::Session(session) = project
        .entity(EntityId::Session(silent.session))
        .await
        .unwrap()
        .unwrap()
        .entity
    else {
        panic!("a session")
    };
    assert!(
        matches!(session.end, Some(SessionEnd::Lost { .. })),
        "{session:?}"
    );
    let Entity::Session(session) = project
        .entity(EntityId::Session(kept.session))
        .await
        .unwrap()
        .unwrap()
        .entity
    else {
        panic!("a session")
    };
    assert_eq!(session.end, None);
    // The lost job goes to the next runner, in a session of its own, and the token of the
    // lost lease writes no more.
    let again = claim(project, &runner(3), anything(), T + LEASE_SECONDS)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(again.id, silent.id);
    assert_ne!(again.session, silent.session);
    let refused = heartbeat(project, &silent, 0, T + LEASE_SECONDS + 1)
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // The renewed lease ends at last, five minutes after its heartbeat.
    assert!(expire(project, T + 120 + LEASE_SECONDS).await);
    assert_eq!(state_of(&jobs(project).await, kept.id), "queued");
}

#[tokio::test]
async fn a_job_ends_with_its_session_and_its_log_in_one_write() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    let job = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
    let sequence = project
        .entity(EntityId::Session(job.session))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let end = EndSession {
        actor: Role::Coder,
        id: job.session,
        sequence,
        event: SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(T + 60),
            how: Ending::Exited { code: 0 },
        },
        log_actor: Role::Coder,
    };
    let finish = Finish {
        outcome: Outcome::Done,
        end,
    };
    // Another job's token cannot end it.
    let refused = project
        .write(
            runner(1),
            Work::Finish {
                job: job.id,
                finish: finish.clone(),
                log: b"line\n".to_vec(),
                at: T + 60,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    project
        .write(
            scoped(&job),
            Work::Finish {
                job: job.id,
                finish,
                log: b"line\n".to_vec(),
                at: T + 60,
            },
        )
        .await
        .unwrap();
    assert_eq!(state_of(&jobs(project).await, job.id), "done");
    assert_eq!(project.log(job.session).await.unwrap().unwrap(), b"line\n");
    // Done is final: the token writes no more and no lease puts the job back.
    assert!(!expire(project, T + 10 * LEASE_SECONDS).await);
    let refused = heartbeat(project, &job, 0, T + 61).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
}

#[tokio::test]
async fn a_job_carries_the_model_and_effort_of_settings_when_it_is_made() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Model(AgentRole::Coder, model("sonnet"))).await;
    setting(project, Setting::Effort(AgentRole::Coder, Effort::High)).await;
    ready(project, 1, |mission| {
        mission.difficulty = Some(Difficulty::High)
    })
    .await;
    // Settings change after the first job was made.
    setting(project, Setting::Model(AgentRole::Coder, model("opus"))).await;
    setting(project, Setting::Effort(AgentRole::Coder, Effort::Low)).await;
    ready(project, 2, |mission| {
        mission.difficulty = Some(Difficulty::High)
    })
    .await;
    let all = jobs(project).await;
    assert_eq!(all[0].needs.model, Some(model("sonnet")));
    assert_eq!(all[0].needs.effort, Some(Effort::High));
    assert_eq!(all[1].needs.model, Some(model("opus")));
    assert_eq!(all[1].needs.effort, Some(Effort::Low));
    // And the claim hands out the job as it was made.
    let job = claim(
        project,
        &runner(1),
        offer(&["claude"], &["sonnet"], true),
        T,
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(job.mission, Some(mis(1)));
    assert_eq!(job.needs.model, Some(model("sonnet")));
    assert_eq!(job.needs.effort, Some(Effort::High));
}

#[tokio::test]
async fn a_claim_whose_offer_lacks_a_need_gets_another_job_or_none() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |mission| mission.model = Some(model("sonnet"))).await;
    ready(project, 2, |mission| mission.model = Some(model("haiku"))).await;
    ready(project, 3, |_| {}).await;
    // A coder builds: a runner that cannot build gets none of the three.
    let none = claim(
        project,
        &runner(1),
        offer(&["claude"], &["sonnet", "haiku"], false),
        T,
    )
    .await
    .unwrap();
    assert!(none.is_none());
    // Nor does a runner without the agent tool.
    let none = claim(
        project,
        &runner(1),
        offer(&["codex"], &["sonnet", "haiku"], true),
        T,
    )
    .await
    .unwrap();
    assert!(none.is_none());
    // The oldest job needs sonnet: a runner with haiku only gets the next one it can run.
    let second = claim(project, &runner(1), offer(&["claude"], &["haiku"], true), T)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second.mission, Some(mis(2)));
    // A job that names no model takes any runner.
    let third = claim(project, &runner(2), offer(&["claude"], &[], true), T)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(third.mission, Some(mis(3)));
    let first = claim(
        project,
        &runner(3),
        offer(&["claude"], &["sonnet"], true),
        T,
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(first.mission, Some(mis(1)));
}

#[tokio::test]
async fn once_the_budget_is_spent_claims_get_no_job_and_the_inbox_says_so_once() {
    let opened = opened();
    let project = &opened.project;
    // 100 cents is one million millionths of a dollar.
    setting(project, Setting::MonthlyBudget(Some(100))).await;
    ready(project, 1, |_| {}).await;
    ready(project, 2, |_| {}).await;
    let job = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
    heartbeat(project, &job, 999_999, T + 60).await.unwrap();
    // Just under the budget: the next job is still handed out.
    let second = claim(project, &runner(2), anything(), T + 61)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second.mission, Some(mis(2)));
    heartbeat(project, &job, 1_000_000, T + 120).await.unwrap();
    ready(project, 3, |_| {}).await;
    assert!(
        claim(project, &runner(3), anything(), T + 121)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        claim(project, &runner(4), anything(), T + 122)
            .await
            .unwrap()
            .is_none()
    );
    let inbox = project.inbox().await.unwrap();
    assert_eq!(inbox.len(), 1, "{inbox:?}");
    assert!(inbox[0].text.contains("budget"), "{inbox:?}");
    // The budget is monthly: the first claim of the next month gets the job.
    let next_month = T + 31 * 86_400;
    assert!(
        claim(project, &runner(3), anything(), next_month)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn a_claim_mints_a_job_token_that_reaches_its_project_and_carries_its_scope() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let owner = Server::init(&data).unwrap();
    let server = Server::open(&data).unwrap();
    server.create_project("demo", None).unwrap();
    let project = server.project("demo").unwrap();
    ready(&project, 1, |_| {}).await;
    let runner = server
        .mint(TokenKind::Runner, "runner", &["demo".to_owned()], None)
        .unwrap();
    let caller = server
        .authenticate(Some(&format!("Bearer {}", runner.token)))
        .unwrap()
        .caller();
    let job = claim(&project, &caller, anything(), T)
        .await
        .unwrap()
        .unwrap();
    let minted = server.mint_job("demo", &job).unwrap();
    let token = server
        .authorize(Some(&format!("Bearer {}", minted.token)), "demo")
        .unwrap();
    assert_eq!(token.kind, TokenKind::Job);
    assert_eq!(
        token.scope,
        Some(JobScope {
            job: job.id,
            mission: job.mission,
            session: job.session,
        })
    );
    // Not another project, and a job token is not minted on request.
    server.create_project("other", None).unwrap();
    assert!(matches!(
        server
            .authorize(Some(&format!("Bearer {}", minted.token)), "other")
            .unwrap_err(),
        Refusal::Forbidden { .. }
    ));
    assert!(
        server
            .mint(TokenKind::Job, "x", &["demo".to_owned()], None)
            .is_err()
    );
    // The owner token the init printed is still the owner's.
    assert_eq!(
        server
            .authenticate(Some(&format!("Bearer {}", owner.token)))
            .unwrap()
            .kind,
        TokenKind::Owner
    );
}

#[tokio::test]
async fn a_runner_that_ends_its_session_without_finish_does_not_see_its_job_again() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    let job = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .unwrap();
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
            at: Timestamp::from_unix_seconds(T + 30),
            how: Ending::Exited { code: 1 },
        },
        log_actor: Role::Coder,
    };
    project
        .write(
            scoped(&job),
            Work::EndSession {
                command,
                log: Vec::new(),
            },
        )
        .await
        .unwrap();
    assert_eq!(state_of(&jobs(project).await, job.id), "failed");
    assert!(!expire(project, T + 10 * LEASE_SECONDS).await);
    // The mission is asked again: the flow still calls for a coder, so a new job exists.
    let next = claim(project, &runner(2), anything(), T + 10 * LEASE_SECONDS)
        .await
        .unwrap()
        .unwrap();
    assert_ne!(next.id, job.id);
}

fn pool(name: &str, account: &str, slots: Option<u32>, billing: Billing, tags: &[&str]) -> Pool {
    Pool {
        name: name.to_owned(),
        agent: "claude".to_owned(),
        account: Account {
            name: account.to_owned(),
            billing,
            slots,
        },
        models: vec![model("opus")],
        isolation: Isolation::Worktree,
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        builds: true,
    }
}

fn with_pools(pools: Vec<Pool>) -> Offer {
    Offer {
        pools,
        ..Offer::default()
    }
}

#[tokio::test]
async fn jobs_needing_a_model_a_billing_and_a_tag_go_to_the_runner_that_offers_each() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Model(AgentRole::Coder, model("large"))).await;
    ready(project, 1, |_| {}).await;
    setting(
        project,
        Setting::Billing(AgentRole::Coder, Some(Billing::Subscription)),
    )
    .await;
    ready(project, 2, |_| {}).await;
    setting(project, Setting::Billing(AgentRole::Coder, None)).await;
    setting(
        project,
        Setting::Tags(AgentRole::Coder, vec!["gpu".to_owned()]),
    )
    .await;
    ready(project, 3, |_| {}).await;
    let offer = with_pools(vec![pool(
        "local",
        "max",
        Some(4),
        Billing::Subscription,
        &[],
    )]);
    let mut got = Vec::new();
    for n in 1..=3 {
        got.push(claim(project, &runner(n), offer.clone(), T).await.unwrap());
    }
    let missions: Vec<_> = got.iter().flatten().map(|job| job.mission).collect();
    assert_eq!(
        missions,
        vec![Some(mis(1)), Some(mis(2))],
        "the gpu job went to nobody"
    );
    // A metered pool takes the first job but never the one that needs a subscription.
    let other = crate::writer::opened();
    let project = &other.project;
    setting(project, Setting::Model(AgentRole::Coder, model("large"))).await;
    setting(
        project,
        Setting::Billing(AgentRole::Coder, Some(Billing::Subscription)),
    )
    .await;
    ready(project, 1, |_| {}).await;
    let metered = with_pools(vec![pool("api", "api", None, Billing::Metered, &[])]);
    assert!(
        claim(project, &runner(1), metered, T)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn a_job_whose_first_model_nobody_offers_goes_to_a_pool_offering_its_fallback() {
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::Model(AgentRole::Coder, model("haiku"))).await;
    ready(project, 1, |_| {}).await;
    setting(
        project,
        Setting::Fallback(AgentRole::Coder, vec![model("opus")]),
    )
    .await;
    ready(project, 2, |_| {}).await;
    let offer = with_pools(vec![pool("local", "max", None, Billing::Subscription, &[])]);
    let job = claim(project, &runner(1), offer.clone(), T)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(job.mission, Some(mis(2)));
    assert!(
        claim(project, &runner(2), offer, T)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn two_runners_on_one_account_hold_no_more_leases_than_its_slots() {
    let opened = opened();
    let project = &opened.project;
    for number in 1..=5 {
        ready(project, number, |_| {}).await;
    }
    let offer = with_pools(vec![pool(
        "local",
        "max",
        Some(2),
        Billing::Subscription,
        &[],
    )]);
    let mut taken = Vec::new();
    for n in 1..=5 {
        let got = claim(project, &runner(n % 2), offer.clone(), T)
            .await
            .unwrap();
        taken.push(got);
    }
    assert_eq!(taken.iter().flatten().count(), 2, "{taken:?}");
    // Another account is not held back by it.
    let api = with_pools(vec![pool("api", "api", None, Billing::Metered, &[])]);
    assert!(claim(project, &runner(9), api, T).await.unwrap().is_some());
    // A lease that lapses gives its slot back.
    assert!(
        claim(project, &runner(1), offer, T + LEASE_SECONDS + 1)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn a_job_no_registered_pool_could_meet_makes_one_inbox_entry_naming_what_is_missing() {
    let opened = opened();
    let project = &opened.project;
    setting(
        project,
        Setting::Tags(AgentRole::Coder, vec!["gpu".to_owned()]),
    )
    .await;
    ready(project, 1, |_| {}).await;
    // Nothing is said while no pool is registered.
    assert!(
        claim(project, &runner(1), anything(), T)
            .await
            .unwrap()
            .is_none()
    );
    assert!(project.inbox().await.unwrap().is_empty());
    let offer = with_pools(vec![pool("local", "max", None, Billing::Subscription, &[])]);
    assert!(
        claim(project, &runner(1), offer.clone(), T)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        claim(project, &runner(2), offer, T + 1)
            .await
            .unwrap()
            .is_none()
    );
    let inbox = project.inbox().await.unwrap();
    assert_eq!(inbox.len(), 1, "{inbox:?}");
    assert!(inbox[0].text.contains("gpu"), "{inbox:?}");
    // A pool that offers the tag is given the job, and the entry stays as it was.
    let gpu = with_pools(vec![pool(
        "rig",
        "max",
        None,
        Billing::Subscription,
        &["gpu"],
    )]);
    assert!(
        claim(project, &runner(3), gpu, T + 2)
            .await
            .unwrap()
            .is_some()
    );
    assert_eq!(project.inbox().await.unwrap().len(), 1);
}

fn gpu_job_setup_offer() -> Offer {
    with_pools(vec![pool("local", "max", None, Billing::Subscription, &[])])
}

/// The Inbox entry of a job that only waited for a pool that has gone shows again.
#[tokio::test]
async fn a_job_that_waited_only_for_a_dropped_pool_shows_its_inbox_entry() {
    use minifactory_server::sweep::sweep;
    let opened = opened();
    let project = &opened.project;
    setting(
        project,
        Setting::Tags(AgentRole::Coder, vec!["gpu".to_owned()]),
    )
    .await;
    setting(project, Setting::PoolMargin(600)).await;
    ready(project, 1, |_| {}).await;
    let gpu = with_pools(vec![pool(
        "rig",
        "max",
        None,
        Billing::Subscription,
        &["gpu"],
    )]);
    // The rig takes the job and then goes silent; another runner's pool, which lacks the
    // tag, stays seen. While the rig's pool is registered no entry is written.
    claim(project, &runner(3), gpu, T).await.unwrap().unwrap();
    let later = T + LEASE_SECONDS + 600 + 1;
    claim(project, &runner(2), gpu_job_setup_offer(), later - 1)
        .await
        .unwrap();
    assert!(project.inbox().await.unwrap().is_empty());
    sweep(
        project,
        minifactory_model::Timestamp::from_unix_seconds(later),
    )
    .await
    .unwrap();
    assert_eq!(project.machines().await.unwrap().len(), 1);
    let inbox = project.inbox().await.unwrap();
    assert_eq!(inbox.len(), 1, "{inbox:?}");
    assert!(inbox[0].text.contains("gpu"), "{inbox:?}");
}

#[tokio::test]
async fn a_pool_unseen_is_dropped_but_a_runner_with_a_live_lease_keeps_its_pools() {
    use minifactory_server::sweep::sweep;
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::PoolMargin(600)).await;
    ready(project, 1, |_| {}).await;
    let job = claim(
        project,
        &runner(1),
        with_pools(vec![pool("a", "max", None, Billing::Subscription, &[])]),
        T,
    )
    .await
    .unwrap()
    .unwrap();
    // Heartbeats keep the lease, and with it the pool, alive far past the margin.
    let mut now = T;
    for _ in 0..10 {
        now += 200;
        heartbeat(project, &job, 0, now).await.unwrap();
    }
    sweep(
        project,
        minifactory_model::Timestamp::from_unix_seconds(now + 1),
    )
    .await
    .unwrap();
    assert_eq!(project.machines().await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_runner_that_claims_again_registers_its_pools_again() {
    use minifactory_server::sweep::sweep;
    let opened = opened();
    let project = &opened.project;
    setting(project, Setting::PoolMargin(600)).await;
    let offer = with_pools(vec![pool("a", "max", None, Billing::Subscription, &[])]);
    claim(project, &runner(1), offer.clone(), T).await.unwrap();
    let later = T + LEASE_SECONDS + 601;
    sweep(
        project,
        minifactory_model::Timestamp::from_unix_seconds(later),
    )
    .await
    .unwrap();
    assert!(project.machines().await.unwrap().is_empty());
    claim(project, &runner(1), offer, later + 1).await.unwrap();
    assert_eq!(project.machines().await.unwrap().len(), 1);
}
