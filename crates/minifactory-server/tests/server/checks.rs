//! MIS-0156: the checks of a change reach the server by signed webhook or by poll, count
//! at the head only, and a passing run moves the mission to review. GitHub is never
//! called: a backend that answers what the test sets stands behind the trait.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use minifactory_model::{
    Board, Change, ChangeId, ChangeRuns, ChangeText, CheckJob, CheckRun, Checks, ChecksOutcome,
    Declaration, EntityId, FailedJob, FixEvent, Group, Head, HumanForm, Mergeability, MissionEvent,
    MissionState, Role, Setting,
};
use minifactory_protocol::{
    ChangeSettings, Command, Entity, Event, GroupWrite, Kind, Recorded, Version,
};
use minifactory_server::Project;
use minifactory_server::Server;
use minifactory_server::Work;
use minifactory_server::change_flow::open_change_for;
use minifactory_server::checks_flow::{self, ChecksSettings, Seen};
use minifactory_server::code::{CodeBackend, CodeError, OpenChange, WorkflowText};
use ring::hmac;

use crate::common::*;
use crate::github::{drive_to_review, state};
use crate::writer::{human, opened};

const HEAD: &str = "head1";
const SECRET: &str = "s3cret";

#[derive(Default)]
struct Fake {
    runs: Mutex<Option<ChangeRuns>>,
    /// The failed jobs the host reports with the end of their logs.
    logs: Mutex<Vec<FailedJob>>,
    /// Every title and body the server wrote to the change, oldest first.
    texts: Mutex<Vec<ChangeText>>,
    /// The full log the host keeps for every job.
    job_log: Mutex<String>,
    /// The runs the server asked the host to run again.
    reran: Mutex<Vec<u64>>,
}

impl Fake {
    fn answer(&self, head: &str, runs: Vec<CheckRun>) {
        *self.runs.lock().unwrap() = Some(ChangeRuns {
            head: Head(head.to_owned()),
            runs,
        });
    }
}

impl CodeBackend for Fake {
    fn close_issue(&self, _: &str, _: u64) -> Result<(), CodeError> {
        Ok(())
    }
    fn open_change(&self, _: &OpenChange<'_>) -> Result<ChangeId, CodeError> {
        Ok(ChangeId::new("7").unwrap())
    }
    fn update_change(&self, _: &str, _: &ChangeId, text: &ChangeText) -> Result<(), CodeError> {
        self.texts.lock().unwrap().push(text.clone());
        Ok(())
    }
    fn label_change(&self, _: &str, _: &ChangeId, _: &str) -> Result<(), CodeError> {
        Ok(())
    }
    fn checks(&self, _: &str, _: &ChangeId) -> Result<Checks, CodeError> {
        let head = self.runs.lock().unwrap().clone().map(|runs| runs.head);
        let logs = self.logs.lock().unwrap().clone();
        Ok(Checks {
            head: head.unwrap_or_else(|| Head(HEAD.to_owned())),
            outcome: if logs.is_empty() {
                ChecksOutcome::Pending
            } else {
                ChecksOutcome::Failed(logs)
            },
        })
    }
    fn runs(&self, _: &str, _: &ChangeId) -> Result<ChangeRuns, CodeError> {
        Ok(self.runs.lock().unwrap().clone().unwrap())
    }
    fn job_log(&self, _: &str, _: u64, _: &str) -> Result<String, CodeError> {
        Ok(self.job_log.lock().unwrap().clone())
    }
    fn workflow(&self, _: &str, _: u64) -> Result<WorkflowText, CodeError> {
        Ok(WorkflowText {
            path: ".github/workflows/ci.yml".to_owned(),
            text: "name: ci\njobs:\n  check:\n    runs-on: ubuntu-latest\n".to_owned(),
        })
    }
    fn rerun_failed(&self, _: &str, run: u64) -> Result<(), CodeError> {
        self.reran.lock().unwrap().push(run);
        Ok(())
    }
    fn merge(&self, _: &str, _: &ChangeId, _: &Head) -> Result<(), CodeError> {
        Ok(())
    }
    fn mergeability(&self, _: &str, _: &ChangeId) -> Result<Mergeability, CodeError> {
        Ok(Mergeability::Clean)
    }
    fn base(&self, _: &str) -> Result<String, CodeError> {
        Ok("main".to_owned())
    }
    fn changed_paths(
        &self,
        _: &str,
        _: &str,
    ) -> Result<minifactory_model::research::Changed, CodeError> {
        Ok(Default::default())
    }
}

fn run(number: u64, head: &str, jobs: &[(&str, minifactory_model::RunState)]) -> CheckRun {
    CheckRun {
        run: number,
        head: Head(head.to_owned()),
        jobs: jobs
            .iter()
            .map(|(name, state)| CheckJob {
                name: (*name).to_owned(),
                state: *state,
            })
            .collect(),
    }
}

use minifactory_model::RunState::{Failed, Passed, Pending};

/// A mission in `checks` with its change, and the fake host behind it.
async fn in_checks() -> (crate::writer::Opened, Arc<Fake>, Arc<dyn CodeBackend>) {
    let opened = opened();
    drive_to_review(&opened.project).await;
    let fake = Arc::new(Fake::default());
    let backend: Arc<dyn CodeBackend> = fake.clone();
    assert!(
        open_change_for(&opened.project, &backend, "acme/app", mis(1))
            .await
            .unwrap()
    );
    (opened, fake, backend)
}

async fn recorded(project: &Project) -> Vec<CheckRun> {
    project
        .history(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .into_iter()
        .filter_map(|logged| match logged.record {
            Recorded::Event(Event::Mission(MissionEvent::ChecksRecorded { run, .. })) => Some(run),
            _ => None,
        })
        .collect()
}

async fn look(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    seen: Option<&Head>,
) -> Result<Seen, minifactory_server::change_flow::FlowError> {
    checks_flow::refresh(project, backend, "acme/app", mis(1), seen).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_at_another_head_is_ignored_and_the_one_at_the_head_counts() {
    let (opened, fake, backend) = in_checks().await;
    fake.answer(
        HEAD,
        vec![
            run(1, "older", &[("check", Passed)]),
            run(2, HEAD, &[("check", Pending)]),
        ],
    );

    let seen = look(&opened.project, &backend, None).await.unwrap();

    assert_eq!(seen, Seen::Pending);
    let runs = recorded(&opened.project).await;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].run, 2);
    assert_eq!(state(&opened.project).await, MissionState::Checks);
    // A notice about a head that is no longer the change's changes nothing either.
    let other = look(&opened.project, &backend, Some(&Head("older".to_owned())))
        .await
        .unwrap();
    assert_eq!(other, Seen::OtherHead);
    assert_eq!(recorded(&opened.project).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pending_run_waits_a_failed_one_is_recorded_and_a_passing_one_moves_to_review() {
    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;

    fake.answer(HEAD, Vec::new());
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Pending);

    // A failed run is recorded, and since MIS-0157 it also opens a fix round.
    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Failed)])]);
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Failed);
    assert_eq!(state(project).await, MissionState::Running);
    assert_eq!(recorded(project).await[0].state(), Failed);

    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;
    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Pending)])]);
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Pending);
    assert_eq!(state(project).await, MissionState::Checks);

    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Passed)])]);
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Passed);
    assert_eq!(state(project).await, MissionState::Review);
    let runs = recorded(project).await;
    assert_eq!(
        runs.iter().map(CheckRun::state).collect::<Vec<_>>(),
        [Pending, Passed]
    );
    // Review is no longer waiting for checks.
    assert_eq!(
        look(project, &backend, None).await.unwrap(),
        Seen::NotWaiting
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_gating_jobs_decide_and_an_unchanged_run_is_recorded_once() {
    let (opened, fake, backend) = in_checks().await;
    fake.answer(
        HEAD,
        vec![run(2, HEAD, &[("check", Passed), ("lint", Failed)])],
    );
    let work = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: Role::Human(HumanForm::Terminal),
        setting: Setting::GatingWorkflow(Some("check".to_owned())),
    }));
    opened.project.write(human(), work).await.unwrap();

    let first = checks_flow::refresh(&opened.project, &backend, "acme/app", mis(1), None)
        .await
        .unwrap();
    assert_eq!(first, Seen::Passed);
    assert_eq!(recorded(&opened.project).await.len(), 1);
    assert_eq!(recorded(&opened.project).await[0].jobs.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn with_a_poll_and_no_webhook_a_passing_run_is_seen_within_one_interval() {
    let (opened, fake, backend) = in_checks().await;
    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Passed)])]);
    let every = Duration::from_secs(30);
    let handle = checks_flow::poll(
        Arc::clone(&opened.project),
        backend,
        "acme/app".to_owned(),
        every,
    );
    tokio::time::advance(every).await;
    for _ in 0..200 {
        if state(&opened.project).await == MissionState::Review {
            break;
        }
        tokio::task::yield_now().await;
        std::thread::sleep(Duration::from_millis(10));
    }
    handle.abort();
    assert_eq!(state(&opened.project).await, MissionState::Review);
}

fn sign(body: &[u8]) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, SECRET.as_bytes());
    let tag = hmac::sign(&key, body);
    let hex: String = tag
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("sha256={hex}")
}

#[test]
fn the_signature_is_checked_in_full() {
    let body = b"{}";
    assert!(checks_flow::signed(SECRET, body, &sign(body)));
    assert!(!checks_flow::signed(SECRET, b"{ }", &sign(body)));
    assert!(!checks_flow::signed("other", body, &sign(body)));
    assert!(!checks_flow::signed(SECRET, body, "sha256=zz"));
    assert!(!checks_flow::signed(SECRET, body, "nothing"));
}

#[test]
fn a_notice_names_the_change_and_the_head_of_each_event_kind() {
    let run = br#"{"check_run":{"head_sha":"h","pull_requests":[{"number":7}]}}"#;
    let notice = checks_flow::notice("check_run", run).unwrap();
    assert_eq!(
        (notice.changes, notice.head),
        (vec![7], Some(Head("h".into())))
    );
    let pull = br#"{"pull_request":{"number":8,"head":{"sha":"k"}}}"#;
    assert_eq!(
        checks_flow::notice("pull_request", pull).unwrap().changes,
        [8]
    );
    assert!(checks_flow::notice("push", run).is_none());
    assert!(checks_flow::notice("check_run", br#"{"check_run":{"pull_requests":[]}}"#).is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_webhook_with_a_wrong_signature_is_refused_with_401_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let mut server = Server::open(&data).unwrap();
    server.create_project("demo", Some("acme/app")).unwrap();
    let fake = Arc::new(Fake::default());
    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Passed)])]);
    server.set_code_backend(fake);
    server.set_checks(ChecksSettings {
        secret: Some(SECRET.to_owned()),
        ..ChecksSettings::default()
    });
    let server = Arc::new(server);
    let project = server.project("demo").unwrap();
    drive_to_review(&project).await;
    for _ in 0..200 {
        if state(&project).await == MissionState::Checks {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(state(&project).await, MissionState::Checks);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/p/demo/github", listener.local_addr().unwrap());
    tokio::spawn(minifactory_server::http::serve_plain(
        listener,
        server,
        std::future::pending(),
    ));
    let body = br#"{"check_run":{"head_sha":"head1","pull_requests":[{"number":7}]}}"#.to_vec();
    let send = move |signature: String| {
        let (url, body) = (url.clone(), body.clone());
        tokio::task::spawn_blocking(move || {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .http_status_as_error(false)
                .build()
                .into();
            agent
                .post(&url)
                .header("x-hub-signature-256", &signature)
                .header("x-github-event", "check_run")
                .send(&body[..])
                .unwrap()
                .status()
                .as_u16()
        })
    };

    let bad = send("sha256=00".to_owned()).await.unwrap();
    assert_eq!(bad, 401);
    assert_eq!(state(&project).await, MissionState::Checks);
    assert!(recorded(&project).await.is_empty());

    let good = send(sign(
        br#"{"check_run":{"head_sha":"head1","pull_requests":[{"number":7}]}}"#,
    ))
    .await
    .unwrap();
    assert_eq!(good, 202);
    assert_eq!(state(&project).await, MissionState::Review);
}

// MIS-0157: a failed run is a fix round.

fn log(name: &str, tail: &str) -> FailedJob {
    FailedJob {
        name: name.to_owned(),
        log_tail: tail.to_owned(),
    }
}

async fn board(project: &Project) -> Board {
    let Some(minifactory_protocol::Versioned {
        entity: Entity::Mission(mission),
        ..
    }) = project.entity(EntityId::Mission(mis(1))).await.unwrap()
    else {
        panic!("mission 1 is missing");
    };
    let mut milestones = Vec::new();
    for id in &mission.mission.milestones {
        if let Some(minifactory_protocol::Versioned {
            entity: Entity::Milestone(found),
            ..
        }) = project.entity(EntityId::Milestone(*id)).await.unwrap()
        {
            milestones.push(found);
        }
    }
    let mut fixes = Vec::new();
    for versioned in project.entities(Kind::Fix).await.unwrap() {
        if let Entity::Fix(fix) = versioned.entity {
            fixes.push(fix);
        }
    }
    Board::from_snapshots(mission, milestones, fixes).unwrap()
}

/// The fixer's part: every item of the open round started and done, as the board writes it.
async fn finish_round(project: &Project) {
    let round = board(project).await.mission().round;
    let items: Vec<_> = board(project)
        .await
        .fixes()
        .iter()
        .filter(|fix| fix.item.round == round)
        .map(|fix| fix.item.id)
        .collect();
    for item in items {
        for declaration in [
            Declaration::Fix(FixEvent::Started { item }),
            Declaration::Fix(FixEvent::Done { item, at: t(20) }),
        ] {
            let group = board(project).await.decide(&declaration).unwrap();
            let mut read = Vec::new();
            for id in group.entities() {
                let sequence = project.entity(id).await.unwrap().map_or(0, |v| v.sequence);
                read.push(Version { id, sequence });
            }
            let work = Work::Command(Command::Group(GroupWrite {
                actor: HUMAN,
                mission: mis(1),
                changes: group,
                read,
            }));
            project.write(human(), work).await.unwrap();
        }
    }
}

async fn fail_at(
    project: &Project,
    fake: &Fake,
    backend: &Arc<dyn CodeBackend>,
    head: &str,
    run_number: u64,
    jobs: &[(&str, FailedJob)],
) {
    fake.answer(
        head,
        vec![run(
            run_number,
            head,
            &jobs
                .iter()
                .map(|(name, _)| (*name, Failed))
                .collect::<Vec<_>>(),
        )],
    );
    *fake.logs.lock().unwrap() = jobs.iter().map(|(_, log)| log.clone()).collect();
    assert_eq!(look(project, backend, None).await.unwrap(), Seen::Failed);
}

async fn items(project: &Project) -> Vec<(u8, String, String)> {
    board(project)
        .await
        .fixes()
        .iter()
        .map(|fix| {
            (
                fix.item.round,
                fix.item.title.clone(),
                fix.item.body.clone(),
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_run_sends_the_mission_to_a_fix_round_with_the_failing_jobs_and_their_logs() {
    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;
    fail_at(
        project,
        &fake,
        &backend,
        HEAD,
        2,
        &[
            ("test", log("test", "assertion failed: left == right")),
            ("lint", log("lint", "")),
        ],
    )
    .await;

    assert_eq!(state(project).await, MissionState::Running);
    let board = board(project).await;
    assert_eq!(board.mission().round, 1);
    let found = items(project).await;
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|(round, ..)| *round == 1));
    assert_eq!(found[0].1, "Check failed: test");
    assert!(
        found[0].2.contains("assertion failed: left == right"),
        "{}",
        found[0].2
    );
    assert!(found[1].2.contains("kept no log"), "{}", found[1].2);
    assert_eq!(
        recorded(project).await.len(),
        1,
        "the failed run is recorded too"
    );
    // No agent read it and nobody is asked: the mission is not in problem.
    assert_ne!(state(project).await, MissionState::Problem);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_round_rewrites_the_change_text_and_lists_both_rounds_and_their_causes() {
    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;
    fail_at(
        project,
        &fake,
        &backend,
        HEAD,
        2,
        &[("test", log("test", "boom"))],
    )
    .await;
    {
        let texts = fake.texts.lock().unwrap();
        assert_eq!(texts.len(), 1);
        assert!(texts[0].body.contains("fix rounds: 1"), "{}", texts[0].body);
        assert!(
            texts[0]
                .body
                .contains("fix round 1, from the checks: Check failed: test"),
            "{}",
            texts[0].body
        );
    }

    finish_round(project).await;
    assert_eq!(
        state(project).await,
        MissionState::Checks,
        "the new head is checked, not reviewed"
    );
    fail_at(
        project,
        &fake,
        &backend,
        "head2",
        3,
        &[("lint", log("lint", "unused"))],
    )
    .await;

    let texts = fake.texts.lock().unwrap();
    assert_eq!(texts.len(), 2);
    let body = &texts[1].body;
    assert!(body.contains("fix rounds: 2"), "{body}");
    let first = body
        .find("fix round 1, from the checks: Check failed: test")
        .unwrap();
    let second = body
        .find("fix round 2, from the checks: Check failed: lint")
        .unwrap();
    assert!(first < second, "{body}");
    assert!(body.contains("1. "), "the earlier content stays: {body}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_third_failure_makes_the_last_round_and_the_fourth_stops_the_mission_in_problem() {
    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;
    for round in 1..=3_u64 {
        let head = format!("head{round}");
        fail_at(
            project,
            &fake,
            &backend,
            &head,
            round,
            &[("test", log("test", "boom"))],
        )
        .await;
        assert_eq!(state(project).await, MissionState::Running);
        assert_eq!(board(project).await.mission().round as u64, round);
        finish_round(project).await;
        assert_eq!(state(project).await, MissionState::Checks);
    }

    fail_at(
        project,
        &fake,
        &backend,
        "head4",
        4,
        &[("test", log("test", "boom"))],
    )
    .await;

    assert_eq!(state(project).await, MissionState::Problem);
    assert_eq!(
        items(project).await.len(),
        3,
        "the fourth failure makes no item"
    );
    let history = project.history(EntityId::Mission(mis(1))).await.unwrap();
    let last = history
        .iter()
        .rev()
        .find_map(|logged| match &logged.record {
            Recorded::Event(Event::Mission(MissionEvent::ChecksFailed { findings, .. })) => {
                Some(findings.clone())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(last.len(), 1, "the failure is kept for the human");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_still_failed_in_a_later_look_does_not_open_another_round() {
    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;
    fail_at(
        project,
        &fake,
        &backend,
        HEAD,
        2,
        &[("test", log("test", "boom"))],
    )
    .await;
    // The mission left `checks`, so a poll or a webhook for the same head finds nothing.
    assert_eq!(
        look(project, &backend, None).await.unwrap(),
        Seen::NotWaiting
    );
    assert_eq!(board(project).await.mission().round, 1);
    assert_eq!(items(project).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_server_alone_writes_a_failure() {
    let (opened, _fake, _backend) = in_checks().await;
    let project = &opened.project;
    let group = Group::new(vec![Change::Mission(MissionEvent::ChecksFailed {
        mission: mis(1),
        fixes: Vec::new(),
        findings: Vec::new(),
    })]);
    let refused = project
        .write(
            human(),
            Work::Command(Command::Group(GroupWrite {
                actor: HUMAN,
                mission: mis(1),
                changes: group,
                read: Vec::new(),
            })),
        )
        .await;
    assert!(refused.is_err());
    assert_eq!(state(project).await, MissionState::Checks);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_old_head_after_a_finished_round_waits_for_the_push_and_opens_no_round() {
    let (opened, fake, backend) = in_checks().await;
    let project = &opened.project;
    fail_at(
        project,
        &fake,
        &backend,
        HEAD,
        2,
        &[("test", log("test", "boom"))],
    )
    .await;
    finish_round(project).await;
    assert_eq!(state(project).await, MissionState::Checks);

    // The host still shows the head that failed: nothing new yet.
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Pending);
    assert_eq!(board(project).await.mission().round, 1);
    assert_eq!(state(project).await, MissionState::Checks);
}

/// What the warehouse holds of source `checks`, as (type, run, head, mission, job).
fn warehoused(project: &Project) -> Vec<(String, u64, String, String, Option<String>)> {
    let table = project
        .warehouse()
        .query(
            "select type, data->>'run', data->>'head', mission, data->>'job' from events \
             where source like 'checks://%' order by type, data->>'job'",
        )
        .unwrap();
    table
        .rows
        .iter()
        .map(|row| {
            (
                row[0].as_str().unwrap().to_owned(),
                row[1].as_str().unwrap().parse().unwrap(),
                row[2].as_str().unwrap().to_owned(),
                row[3].as_str().unwrap().to_owned(),
                row[4].as_str().map(str::to_owned),
            )
        })
        .collect()
}

/// The part of JSON Schema the registered schemas use: `required`, `type` and `enum`.
fn conforms(schema: &serde_json::Value, data: &serde_json::Value) -> Result<(), String> {
    let object = data.as_object().ok_or("data is not an object")?;
    for key in schema["required"].as_array().into_iter().flatten() {
        let key = key.as_str().unwrap();
        if !object.contains_key(key) {
            return Err(format!("`{key}` is missing"));
        }
    }
    for (key, value) in object {
        let Some(property) = schema["properties"].get(key) else {
            return Err(format!("`{key}` is not in the schema"));
        };
        let typed = match property["type"].as_str() {
            Some("string") => value.is_string(),
            Some("integer") => value.is_u64() || value.is_i64(),
            Some(other) => return Err(format!("`{key}` has the unsupported type {other}")),
            None => true,
        };
        if !typed {
            return Err(format!("`{key}` is {value}"));
        }
        if let Some(allowed) = property["enum"].as_array()
            && !allowed.contains(value)
        {
            return Err(format!("`{key}` is {value}, not one of {allowed:?}"));
        }
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_events_of_a_run_are_registered_and_match_their_schemas() {
    let (opened, fake, backend) = in_checks().await;
    fake.answer(
        HEAD,
        vec![run(2, HEAD, &[("check", Pending), ("lint", Failed)])],
    );
    look(&opened.project, &backend, None).await.unwrap();
    let table = opened
        .project
        .warehouse()
        .query("select type, cast(data as varchar) from events where source like 'checks://%'")
        .unwrap();
    assert_eq!(table.rows.len(), 3, "{:?}", table.rows);
    for row in &table.rows {
        let name = row[0].as_str().unwrap();
        let known = minifactory_model::event::registered(name)
            .unwrap_or_else(|| panic!("{name} is emitted but not registered"));
        let schema: serde_json::Value = serde_json::from_str(known.schema).unwrap();
        let data: serde_json::Value = serde_json::from_str(row[1].as_str().unwrap()).unwrap();
        conforms(&schema, &data).unwrap_or_else(|why| panic!("{name}: {why}: {data}"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_with_four_jobs_enters_the_warehouse_as_five_events_once() {
    let (opened, fake, backend) = in_checks().await;
    fake.answer(
        HEAD,
        vec![run(
            2,
            HEAD,
            &[
                ("check", Pending),
                ("lint", Passed),
                ("test", Passed),
                ("docs", Passed),
            ],
        )],
    );

    look(&opened.project, &backend, None).await.unwrap();
    let events = warehoused(&opened.project);
    assert_eq!(events.len(), 5, "{events:?}");
    assert!(events.iter().all(|event| event.1 == 2 && event.2 == HEAD));
    assert!(events.iter().all(|event| event.3 == "MIS-0001"));
    assert_eq!(events.iter().filter(|event| event.4.is_none()).count(), 1);

    // The same webhook again records nothing, so the warehouse gains nothing.
    look(&opened.project, &backend, None).await.unwrap();
    assert_eq!(warehoused(&opened.project).len(), 5);
}

/// A running server with a mission in `checks` whose run 2 is recorded, and a token of
/// each kind: the owner's, a human's and a runner's.
struct Served {
    fake: Arc<Fake>,
    url: String,
    owner: String,
    human: String,
    runner: String,
}

async fn served(first: minifactory_model::RunState) -> Served {
    let dir = tempfile::tempdir().unwrap().keep();
    let data = dir.join("data");
    let owner = Server::init(&data).unwrap();
    let mut server = Server::open(&data).unwrap();
    server.create_project("demo", Some("acme/app")).unwrap();
    let fake = Arc::new(Fake::default());
    fake.answer(HEAD, vec![run(2, HEAD, &[("check", first)])]);
    server.set_code_backend(fake.clone());
    let mint = |kind, name: &str| {
        server
            .mint(kind, name, &["demo".to_owned()], Some(&owner.id))
            .unwrap()
            .token
    };
    let human = mint(minifactory_protocol::TokenKind::Human, "ely");
    let runner = mint(minifactory_protocol::TokenKind::Runner, "job");
    let server = Arc::new(server);
    let project = server.project("demo").unwrap();
    drive_to_review(&project).await;
    for _ in 0..200 {
        if state(&project).await == MissionState::Checks {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let backend: Arc<dyn CodeBackend> = fake.clone();
    checks_flow::refresh(&project, &backend, "acme/app", &[], mis(1), None)
        .await
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/p/demo", listener.local_addr().unwrap());
    tokio::spawn(minifactory_server::http::serve_plain(
        listener,
        server,
        std::future::pending(),
    ));
    Served {
        fake,
        url,
        owner: owner.token,
        human,
        runner,
    }
}

/// One request as `token`: the status and the body.
async fn ask(
    token: &str,
    method: &'static str,
    url: String,
    body: Option<String>,
) -> (u16, String) {
    let token = token.to_owned();
    tokio::task::spawn_blocking(move || {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build()
            .into();
        let bearer = format!("Bearer {token}");
        let mut response = if method == "GET" {
            agent.get(&url).header("authorization", &bearer).call()
        } else {
            agent
                .post(&url)
                .header("authorization", &bearer)
                .send(body.unwrap_or_default().as_bytes())
        }
        .unwrap();
        let status = response.status().as_u16();
        (status, response.body_mut().read_to_string().unwrap())
    })
    .await
    .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_log_window_and_the_workflow_are_served_from_the_recorded_run() {
    let served = served(Pending).await;
    let log: String = (0..300)
        .map(|n| format!("\u{1b}[32mline {n}\u{1b}[0m\n"))
        .collect();
    *served.fake.job_log.lock().unwrap() = log;

    let (status, body) = ask(
        &served.runner,
        "GET",
        format!(
            "{}/runs/MIS-0001/2/log?job=check&start=290&limit=50",
            served.url
        ),
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let window: minifactory_model::LogWindow = serde_json::from_str(&body).unwrap();
    assert_eq!(
        (window.total, window.start, window.lines.len()),
        (300, 290, 10)
    );
    assert_eq!(window.lines[0], "line 290");
    assert!(!body.contains("\\u001b"));

    let (status, body) = ask(
        &served.owner,
        "GET",
        format!("{}/runs/MIS-0001/2/workflow", served.url),
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let file: minifactory_protocol::RunWorkflow = serde_json::from_str(&body).unwrap();
    assert_eq!(file.path, ".github/workflows/ci.yml");
    assert!(file.text.starts_with("name: ci"));

    let (status, body) = ask(
        &served.runner,
        "GET",
        format!("{}/runs/MIS-0001/2/log?job=check&limit=2", served.url),
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let tail: minifactory_model::LogWindow = serde_json::from_str(&body).unwrap();
    assert_eq!(tail.lines, ["line 298", "line 299"]);

    // A run the mission never recorded, and a job it does not have, are not read.
    let (status, _) = ask(
        &served.owner,
        "GET",
        format!("{}/runs/MIS-0001/99/log?job=check", served.url),
        None,
    )
    .await;
    assert_eq!(status, 404);
    let (status, _) = ask(
        &served.owner,
        "GET",
        format!("{}/runs/MIS-0001/2/log?job=nope", served.url),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_token_cannot_rerun_and_a_human_can() {
    let served = served(Failed).await;
    let body = |actor: &str| format!(r#"{{"actor":{actor},"mission":"MIS-0001","run":2}}"#);
    let human = serde_json::to_string(&minifactory_model::Role::Human(
        minifactory_model::HumanForm::Terminal,
    ))
    .unwrap();

    let (status, _) = ask(
        &served.runner,
        "POST",
        format!("{}/rerun", served.url),
        Some(body(&human)),
    )
    .await;
    assert_eq!(status, 403);
    assert!(served.fake.reran.lock().unwrap().is_empty());

    let (status, text) = ask(
        &served.human,
        "POST",
        format!("{}/rerun", served.url),
        Some(body(&human)),
    )
    .await;
    assert_eq!(status, 204, "{text}");
    assert_eq!(*served.fake.reran.lock().unwrap(), vec![2]);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_a_failed_run_is_run_again() {
    let served = served(Pending).await;
    let human = serde_json::to_string(&minifactory_model::Role::Human(
        minifactory_model::HumanForm::Terminal,
    ))
    .unwrap();
    let body = format!(r#"{{"actor":{human},"mission":"MIS-0001","run":2}}"#);
    let (status, text) = ask(
        &served.human,
        "POST",
        format!("{}/rerun", served.url),
        Some(body),
    )
    .await;
    assert_eq!(status, 400, "{text}");
    assert!(served.fake.reran.lock().unwrap().is_empty());
}
