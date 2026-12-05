//! MIS-0156: the checks of a change reach the server by signed webhook or by poll, count
//! at the head only, and a passing run moves the mission to review. GitHub is never
//! called: a backend that answers what the test sets stands behind the trait.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use minifactory_model::{
    ChangeId, ChangeRuns, ChangeText, CheckJob, CheckRun, Checks, ChecksOutcome, EntityId, Head,
    Mergeability, MissionEvent, MissionState,
};
use minifactory_protocol::{Event, Recorded};
use minifactory_server::Project;
use minifactory_server::Server;
use minifactory_server::change_flow::open_change_for;
use minifactory_server::checks_flow::{self, ChecksSettings, Seen};
use minifactory_server::code::{CodeBackend, CodeError, OpenChange};
use ring::hmac;

use crate::common::*;
use crate::github::{drive_to_review, state};
use crate::writer::opened;

const HEAD: &str = "head1";
const SECRET: &str = "s3cret";

#[derive(Default)]
struct Fake {
    runs: Mutex<Option<ChangeRuns>>,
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
    fn open_change(&self, _: &OpenChange<'_>) -> Result<ChangeId, CodeError> {
        Ok(ChangeId::new("7").unwrap())
    }
    fn update_change(&self, _: &str, _: &ChangeId, _: &ChangeText) -> Result<(), CodeError> {
        Ok(())
    }
    fn label_change(&self, _: &str, _: &ChangeId, _: &str) -> Result<(), CodeError> {
        Ok(())
    }
    fn checks(&self, _: &str, _: &ChangeId) -> Result<Checks, CodeError> {
        Ok(Checks {
            head: Head(HEAD.to_owned()),
            outcome: ChecksOutcome::Pending,
        })
    }
    fn runs(&self, _: &str, _: &ChangeId) -> Result<ChangeRuns, CodeError> {
        Ok(self.runs.lock().unwrap().clone().unwrap())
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
    checks_flow::refresh(project, backend, "acme/app", &[], mis(1), seen).await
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

    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Failed)])]);
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Failed);
    assert_eq!(state(project).await, MissionState::Checks);

    fake.answer(HEAD, vec![run(2, HEAD, &[("check", Passed)])]);
    assert_eq!(look(project, &backend, None).await.unwrap(), Seen::Passed);
    assert_eq!(state(project).await, MissionState::Review);
    let runs = recorded(project).await;
    assert_eq!(
        runs.iter().map(CheckRun::state).collect::<Vec<_>>(),
        [Failed, Passed]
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
    let gate = ["check".to_owned()];

    let first = checks_flow::refresh(&opened.project, &backend, "acme/app", &gate, mis(1), None)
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
        Vec::new(),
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
