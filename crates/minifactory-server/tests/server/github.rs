//! MIS-0155: a mission whose coder is done gets one change on the code host, labelled,
//! and moves to `checks`. GitHub is never called: a stub answers the recorded requests
//! the real API takes, and the tests read what the server sent.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use minifactory_model::{
    Board, ChangeId, ChangeText, ChecksOutcome, Declaration, EntityId, Head, Mergeability,
    MilestoneEvent, Mission, MissionEvent, MissionState,
};
use minifactory_protocol::{Command, Definition, Entity, Event, GroupWrite, Recorded, Version};
use minifactory_server::Project;
use minifactory_server::Work;
use minifactory_server::change_flow::{open_change_for, watch};
use minifactory_server::code::{CodeBackend, CodeError};
use minifactory_server::github::GitHub;
use serde_json::{Value, json};

use crate::common::*;
use crate::writer::{Opened, create, human, opened};

const KEY: &str = include_str!("github_test_key.pem");

#[derive(Debug, Clone)]
struct Seen {
    method: String,
    path: String,
    authorization: String,
    body: Value,
}

struct Stub {
    api: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

type Route = (&'static str, &'static str, u16, Value);

/// Serves `routes` in order of match: the first whose method is the request's and whose
/// path the request's starts with. Anything else is a 404, so a call the test did not
/// expect shows in the record.
fn stub(routes: Vec<Route>) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let api = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let mut parts = line.split_whitespace();
            let method = parts.next().unwrap_or_default().to_owned();
            let path = parts.next().unwrap_or_default().to_owned();
            let (mut length, mut authorization) = (0, String::new());
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                let header = header.trim_end().to_owned();
                if header.is_empty() {
                    break;
                }
                let lower = header.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if lower.starts_with("authorization:") {
                    header
                        .split_once(':')
                        .unwrap()
                        .1
                        .trim()
                        .clone_into(&mut authorization);
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            record.lock().unwrap().push(Seen {
                method: method.clone(),
                path: path.clone(),
                authorization,
                body: serde_json::from_slice(&body).unwrap_or(Value::Null),
            });
            let (status, answer) = routes
                .iter()
                .find(|(m, p, _, _)| *m == method && path.starts_with(p))
                .map_or(
                    (404, json!({"message": "no such route"})),
                    |(_, _, s, b)| (*s, b.clone()),
                );
            let text = if answer.is_string() {
                answer.as_str().unwrap_or_default().to_owned()
            } else {
                answer.to_string()
            };
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                text.len()
            )
            .unwrap();
        }
    });
    Stub { api, seen }
}

impl Stub {
    fn requests(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    fn posted(&self, path: &str) -> Vec<Seen> {
        self.requests()
            .into_iter()
            .filter(|seen| seen.method == "POST" && seen.path.starts_with(path))
            .collect()
    }

    fn github(&self) -> GitHub {
        GitHub::from_pem(123, 9, KEY, self.api.clone()).unwrap()
    }
}

fn token() -> Route {
    (
        "POST",
        "/app/installations/9/access_tokens",
        201,
        json!({"token": "inst-token", "expires_at": "2099-01-01T00:00:00Z"}),
    )
}

fn pull(number: u64, sha: &str, mergeable: Value) -> Value {
    json!({"number": number, "head": {"sha": sha}, "mergeable": mergeable})
}

/// Where a coder's done leaves mission 1: validated, its one milestone through its four
/// steps, and the review requested by the last of them, each as the board writes it.
pub(crate) async fn drive_to_review(project: &Project) {
    drive_to_review_of(project, mission(1, &[1])).await;
}

/// The same for a mission of the caller's making, such as one that asks for a human.
pub(crate) async fn drive_to_review_of(project: &Project, of: Mission) {
    create(project, Definition::Mission(of.clone()))
        .await
        .unwrap();
    create(project, Definition::Milestone(milestone(1, 1)))
        .await
        .unwrap();
    let id = mil(1);
    let hash = |text: &str| text.parse().unwrap();
    let mut board = Board::new(of, vec![milestone(1, 1)]).unwrap();
    for declaration in [
        Declaration::Validate,
        Declaration::Milestone(MilestoneEvent::Started { milestone: id }),
        Declaration::Milestone(MilestoneEvent::TestsWritten {
            milestone: id,
            tests: hash("aa"),
        }),
        Declaration::Milestone(MilestoneEvent::ImplementationDone {
            milestone: id,
            tree: hash("bb"),
        }),
        Declaration::Milestone(MilestoneEvent::Done {
            milestone: id,
            at: t(10),
        }),
    ] {
        let (group, next) = board.declare(&declaration).unwrap();
        let mut read = Vec::new();
        for entity in group.entities() {
            let sequence = project
                .entity(entity)
                .await
                .unwrap()
                .map_or(0, |v| v.sequence);
            read.push(Version {
                id: entity,
                sequence,
            });
        }
        let work = Work::Command(Command::Group(GroupWrite {
            actor: HUMAN,
            mission: mis(1),
            changes: group,
            read,
        }));
        project.write(human(), work).await.unwrap();
        board = next;
    }
}

async fn in_review() -> Opened {
    let opened = opened();
    drive_to_review(&opened.project).await;
    opened
}

pub(crate) async fn state(project: &Project) -> MissionState {
    match project
        .entity(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .unwrap()
        .entity
    {
        Entity::Mission(snapshot) => snapshot.state,
        other => panic!("{other:?}"),
    }
}

async fn change_events(project: &Project) -> Vec<ChangeId> {
    project
        .history(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .into_iter()
        .filter_map(|logged| match logged.record {
            Recorded::Event(Event::Mission(MissionEvent::ChangeOpened { change, .. })) => {
                Some(change)
            }
            _ => None,
        })
        .collect()
}

fn repository_routes() -> Vec<Route> {
    vec![
        token(),
        ("GET", "/repos/acme/app/pulls?", 200, json!([])),
        (
            "GET",
            "/repos/acme/app",
            200,
            json!({"default_branch": "main"}),
        ),
        (
            "POST",
            "/repos/acme/app/pulls",
            201,
            pull(7, "abc", Value::Null),
        ),
        ("POST", "/repos/acme/app/issues/7/labels", 200, json!([])),
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn a_done_coder_gets_one_labelled_change_and_the_mission_moves_to_checks() {
    let opened = in_review().await;
    let stub = stub(repository_routes());
    let backend: Arc<dyn CodeBackend> = Arc::new(stub.github());

    let first = open_change_for(&opened.project, &backend, "acme/app", mis(1))
        .await
        .unwrap();
    let second = open_change_for(&opened.project, &backend, "acme/app", mis(1))
        .await
        .unwrap();

    assert!(first);
    assert!(!second, "a mission in checks gets no second change");
    assert_eq!(state(&opened.project).await, MissionState::Checks);
    assert_eq!(
        change_events(&opened.project).await,
        vec![ChangeId::new("7").unwrap()]
    );
    let created = stub.posted("/repos/acme/app/pulls");
    assert_eq!(created.len(), 1);
    let body = &created[0].body;
    assert_eq!(body["head"], "minifactory/MIS-0001");
    assert_eq!(body["base"], "main");
    assert_eq!(body["title"], "MIS-0001: Server");
    let text = body["body"].as_str().unwrap();
    assert!(text.contains("1. milestone 1"));
    let labels = stub.posted("/repos/acme/app/issues/7/labels");
    assert_eq!(labels[0].body, json!({"labels": ["minifactory"]}));
    assert_eq!(created[0].authorization, "Bearer inst-token");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_installation_token_is_asked_for_with_a_signed_app_jwt() {
    let stub = stub(vec![
        token(),
        (
            "GET",
            "/repos/acme/app",
            200,
            json!({"default_branch": "main"}),
        ),
    ]);
    assert_eq!(stub.github().base("acme/app").unwrap(), "main");
    let requests = stub.requests();
    let jwt = requests[0].authorization.strip_prefix("Bearer ").unwrap();
    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3);
    use base64::Engine;
    let decode = |part: &str| -> Value {
        serde_json::from_slice(
            &base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(part)
                .unwrap(),
        )
        .unwrap()
    };
    assert_eq!(decode(parts[0])["alg"], "RS256");
    let claims = decode(parts[1]);
    assert_eq!(claims["iss"], "123");
    assert!(claims["exp"].as_u64().unwrap() - claims["iat"].as_u64().unwrap() <= 600);
    // The token is kept: a second call asks for none.
    stub.github().base("acme/app").unwrap();
    assert_eq!(stub.posted("/app/installations").len(), 2, "one per client");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_already_open_for_the_branch_is_reused_not_opened_twice() {
    let opened = in_review().await;
    let mut routes = repository_routes();
    routes.insert(
        1,
        (
            "GET",
            "/repos/acme/app/pulls?",
            200,
            json!([pull(3, "def", Value::Null)]),
        ),
    );
    routes.push(("POST", "/repos/acme/app/issues/3/labels", 200, json!([])));
    let stub = stub(routes);
    let backend: Arc<dyn CodeBackend> = Arc::new(stub.github());
    open_change_for(&opened.project, &backend, "acme/app", mis(1))
        .await
        .unwrap();
    assert!(stub.posted("/repos/acme/app/pulls").is_empty());
    assert_eq!(
        change_events(&opened.project).await,
        vec![ChangeId::new("3").unwrap()]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refusal_of_the_host_leaves_the_mission_in_review_and_says_why() {
    let opened = in_review().await;
    let mut routes = repository_routes();
    routes.insert(
        3,
        (
            "POST",
            "/repos/acme/app/pulls",
            422,
            json!({"message": "head branch is missing"}),
        ),
    );
    let stub = stub(routes);
    let backend: Arc<dyn CodeBackend> = Arc::new(stub.github());
    let err = open_change_for(&opened.project, &backend, "acme/app", mis(1))
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("422 head branch is missing"),
        "{err}"
    );
    assert_eq!(state(&opened.project).await, MissionState::Review);
    assert!(change_events(&opened.project).await.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_watch_opens_the_change_of_a_mission_that_reaches_review_later() {
    let opened = opened();
    let stub = stub(repository_routes());
    let backend: Arc<dyn CodeBackend> = Arc::new(stub.github());
    let handle = watch(Arc::clone(&opened.project), backend, "acme/app".to_owned());
    let project = &opened.project;
    drive_to_review(project).await;
    for _ in 0..100 {
        if state(project).await == MissionState::Checks {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(state(project).await, MissionState::Checks);
    handle.abort();
}

fn runs(entries: Value) -> Route {
    (
        "GET",
        "/repos/acme/app/commits/abc/check-runs",
        200,
        json!({"check_runs": entries}),
    )
}

#[test]
fn checks_are_read_at_the_head_and_a_failed_job_brings_the_end_of_its_log() {
    let long_log = format!("{}\nerror: the test failed", "noise\n".repeat(2000));
    let stub = stub(vec![
        token(),
        (
            "GET",
            "/repos/acme/app/pulls/7",
            200,
            pull(7, "abc", json!(true)),
        ),
        runs(json!([
            {"id": 1, "name": "check", "status": "completed", "conclusion": "failure"},
            {"id": 2, "name": "lint", "status": "completed", "conclusion": "success"},
        ])),
        (
            "GET",
            "/repos/acme/app/actions/jobs/1/logs",
            200,
            json!(long_log),
        ),
    ]);
    let checks = stub
        .github()
        .checks("acme/app", &ChangeId::new("7").unwrap())
        .unwrap();
    assert_eq!(checks.head, Head("abc".to_owned()));
    let ChecksOutcome::Failed(jobs) = checks.outcome else {
        panic!("expected a failure");
    };
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].name, "check");
    assert!(jobs[0].log_tail.ends_with("error: the test failed"));
    assert!(jobs[0].log_tail.len() <= 4000);
}

#[test]
fn the_runs_of_a_head_are_grouped_by_the_number_their_page_names() {
    let stub = stub(vec![
        token(),
        (
            "GET",
            "/repos/acme/app/pulls/7",
            200,
            pull(7, "abc", json!(true)),
        ),
        runs(json!([
            {"id": 1, "name": "check", "status": "completed", "conclusion": "success",
             "details_url": "https://github.com/acme/app/actions/runs/55/job/1"},
            {"id": 2, "name": "lint", "status": "in_progress", "conclusion": null,
             "details_url": "https://github.com/acme/app/actions/runs/55/job/2"},
            {"id": 3, "name": "other", "status": "completed", "conclusion": "failure"},
        ])),
    ]);
    let found = stub
        .github()
        .runs("acme/app", &ChangeId::new("7").unwrap())
        .unwrap();
    assert_eq!(found.head, Head("abc".to_owned()));
    assert_eq!(found.runs.len(), 2);
    assert_eq!((found.runs[0].run, found.runs[0].jobs.len()), (55, 2));
    assert_eq!(found.runs[0].state(), minifactory_model::RunState::Pending);
    assert_eq!(found.runs[1].run, 3);
    assert_eq!(found.runs[1].state(), minifactory_model::RunState::Failed);
}

#[test]
fn passed_pending_and_absent_runs_are_told_apart() {
    for (entries, expected) in [
        (
            json!([{"id": 1, "name": "c", "status": "completed", "conclusion": "success"}]),
            ChecksOutcome::Passed,
        ),
        (
            json!([{"id": 1, "name": "c", "status": "in_progress", "conclusion": null}]),
            ChecksOutcome::Pending,
        ),
        (json!([]), ChecksOutcome::Pending),
    ] {
        let stub = stub(vec![
            token(),
            (
                "GET",
                "/repos/acme/app/pulls/7",
                200,
                pull(7, "abc", json!(true)),
            ),
            runs(entries),
        ]);
        let checks = stub
            .github()
            .checks("acme/app", &ChangeId::new("7").unwrap())
            .unwrap();
        assert_eq!(checks.outcome, expected);
    }
}

#[test]
fn a_merge_is_a_squash_at_the_head_and_mergeability_has_three_answers() {
    let stub = stub(vec![
        token(),
        (
            "PUT",
            "/repos/acme/app/pulls/7/merge",
            200,
            json!({"merged": true}),
        ),
        (
            "GET",
            "/repos/acme/app/pulls/7",
            200,
            pull(7, "abc", Value::Null),
        ),
        (
            "GET",
            "/repos/acme/app/pulls/8",
            200,
            pull(8, "abc", json!(false)),
        ),
    ]);
    let github = stub.github();
    let seven = ChangeId::new("7").unwrap();
    github
        .merge("acme/app", &seven, &Head("abc".to_owned()))
        .unwrap();
    let merge = stub
        .requests()
        .into_iter()
        .find(|s| s.method == "PUT")
        .unwrap();
    assert_eq!(merge.body, json!({"merge_method": "squash", "sha": "abc"}));
    assert_eq!(
        github.mergeability("acme/app", &seven).unwrap(),
        Mergeability::Unknown
    );
    assert_eq!(
        github
            .mergeability("acme/app", &ChangeId::new("8").unwrap())
            .unwrap(),
        Mergeability::Conflicting
    );
    let text = ChangeText {
        title: "t".to_owned(),
        body: "b".to_owned(),
    };
    let refused = github.update_change("acme/app", &ChangeId::new("9").unwrap(), &text);
    assert!(matches!(
        refused,
        Err(CodeError::Refused { status: 404, .. })
    ));
}

#[test]
fn a_key_that_is_not_an_rsa_key_is_refused_with_one_line() {
    let err = GitHub::from_pem(
        1,
        1,
        "-----BEGIN RSA PRIVATE KEY-----\nAAAA\n-----END RSA PRIVATE KEY-----",
        "http://x".to_owned(),
    );
    assert!(matches!(err, Err(CodeError::Credentials { .. })));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_token_cannot_open_a_change_or_pass_the_checks() {
    let opened = in_review().await;
    let work = Work::Command(Command::Group(GroupWrite {
        actor: minifactory_model::Role::Coder,
        mission: mis(1),
        changes: minifactory_model::Group::new(vec![minifactory_model::Change::Mission(
            MissionEvent::ChangeOpened {
                mission: mis(1),
                change: ChangeId::new("1").unwrap(),
            },
        )]),
        read: Vec::new(),
    }));
    let refused = opened.project.write(human(), work).await.unwrap_err();
    assert!(refused.to_string().contains("server alone"), "{refused}");
    assert_eq!(state(&opened.project).await, MissionState::Review);
}
