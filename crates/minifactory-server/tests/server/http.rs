//! Milestone 4: the server started in the test process on a temporary directory, each
//! route driven over HTTP, and the configuration that refuses plain HTTP off loopback.

use std::sync::Arc;
use std::time::Instant;

use minifactory_model::{
    Change, DecisionEvent, DecisionId, EntityId, Group, MissionEvent, SessionEvent, SessionId,
};
use minifactory_protocol::{
    Allocate, Allocated, Append, Bundle, BundleFile, Create, CreateProject, Definition, Event,
    GroupWrite, Kind, Logged, MintToken, Minted, Numbering, Refusal, RevokeToken, SaveInfo, Saved,
    SyncId, TokenKind, Versioned, Written,
};
use minifactory_server::Server;
use minifactory_server::config::{Config, ConfigError};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tempfile::TempDir;

use crate::common::*;

struct Running {
    _dir: TempDir,
    url: String,
    owner: String,
    agent: ureq::Agent,
    /// Serves until the test ends.
    _runtime: tokio::runtime::Runtime,
}

fn running() -> Running {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let owner = Server::init(&data).unwrap().token;
    let server = Arc::new(Server::open(&data).unwrap());
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    runtime.spawn(minifactory_server::http::serve_plain(
        listener,
        server,
        std::future::pending(),
    ));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    Running {
        _dir: dir,
        url,
        owner,
        agent,
        _runtime: runtime,
    }
}

struct Answer {
    status: u16,
    body: Vec<u8>,
}

impl Answer {
    fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|err| panic!("{err}: {}", String::from_utf8_lossy(&self.body)))
    }

    fn ok<T: DeserializeOwned>(&self) -> T {
        assert_eq!(self.status, 200, "{}", String::from_utf8_lossy(&self.body));
        self.json()
    }

    fn refused(&self, status: u16) -> Refusal {
        assert_eq!(
            self.status,
            status,
            "{}",
            String::from_utf8_lossy(&self.body)
        );
        self.json()
    }
}

impl Running {
    fn send(&self, method: &str, path: &str, token: Option<&str>, body: Option<Vec<u8>>) -> Answer {
        let url = format!("{}{path}", self.url);
        let mut response = match (method, body) {
            ("GET", _) => {
                let mut request = self.agent.get(&url);
                if let Some(token) = token {
                    request = request.header("Authorization", &format!("Bearer {token}"));
                }
                request.call().unwrap()
            }
            (_, body) => {
                let mut request = self.agent.post(&url);
                if let Some(token) = token {
                    request = request.header("Authorization", &format!("Bearer {token}"));
                }
                request.send(body.unwrap_or_default()).unwrap()
            }
        };
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(64 * 1024 * 1024)
            .read_to_vec()
            .unwrap();
        Answer { status, body }
    }

    fn get(&self, path: &str, token: &str) -> Answer {
        self.send("GET", path, Some(token), None)
    }

    fn post(&self, path: &str, token: &str, body: &impl Serialize) -> Answer {
        self.send(
            "POST",
            path,
            Some(token),
            Some(serde_json::to_vec(body).unwrap()),
        )
    }

    /// A project and a token of `kind` for it.
    fn project(&self, slug: &str, kind: TokenKind) -> String {
        let created = self.post(
            "/server/create_project",
            &self.owner,
            &CreateProject {
                slug: slug.to_owned(),
                repository: None,
            },
        );
        assert_eq!(created.status, 200);
        self.mint(slug, kind).token
    }

    fn mint(&self, slug: &str, kind: TokenKind) -> Minted {
        self.post(
            "/server/mint_token",
            &self.owner,
            &MintToken {
                kind,
                name: "test".to_owned(),
                projects: vec![slug.to_owned()],
            },
        )
        .ok()
    }
}

fn create_decision(actor: minifactory_model::Role) -> Create {
    Create {
        actor,
        numbering: Numbering::Next,
        definition: Definition::Decision(decision(1)),
    }
}

#[test]
fn health_needs_no_token() {
    let running = running();
    let answer = running.send("GET", "/health", None, None);
    assert_eq!(answer.status, 200);
    assert_eq!(answer.body, b"ok");
}

#[test]
fn every_command_and_query_route_answers_over_http() {
    let running = running();
    let token = running.project("demo", TokenKind::Human);

    // create, entity, entities, history, sync_id
    let written: Written = running
        .post("/p/demo/create", &token, &create_decision(HUMAN))
        .ok();
    assert_eq!(written.sync_id, 1);
    let found: Versioned = running.get("/p/demo/entity/DEC-0001", &token).ok();
    assert_eq!(found.sequence, 1);
    assert_eq!(found.entity.id(), EntityId::Decision(DecisionId::new(1)));
    let listed: Vec<Versioned> = running.get("/p/demo/entities/decision", &token).ok();
    assert_eq!(listed.len(), 1);
    let missing = running.get("/p/demo/entity/DEC-0009", &token).refused(404);
    assert!(matches!(missing, Refusal::NotFound { .. }));

    // append, its moved and its model refusals
    let accept = Append {
        actor: HUMAN,
        id: EntityId::Decision(DecisionId::new(1)),
        sequence: 1,
        event: Event::Decision(DecisionEvent::Accepted {
            decision: DecisionId::new(1),
        }),
    };
    let appended: Written = running.post("/p/demo/append", &token, &accept).ok();
    assert_eq!(appended.sync_id, 2);
    let moved = running.post("/p/demo/append", &token, &accept).refused(409);
    assert!(moved.to_string().contains("now at 2"), "{moved}");
    let again = Append {
        sequence: 2,
        ..accept
    };
    let model = running.post("/p/demo/append", &token, &again).refused(422);
    assert!(matches!(model, Refusal::Model { .. }));
    let history: Vec<Logged> = running.get("/p/demo/history/DEC-0001", &token).ok();
    assert_eq!(history.len(), 2);
    let synced: SyncId = running.get("/p/demo/sync_id", &token).ok();
    assert_eq!(synced.sync_id, 2);

    // allocate and a group
    for kind in [Kind::Mission, Kind::Milestone] {
        let allocated: Allocated = running
            .post(
                "/p/demo/allocate",
                &token,
                &Allocate {
                    kind,
                    ticket_type: None,
                },
            )
            .ok();
        assert!(allocated.sync_id > 2);
    }
    for definition in [
        Definition::Mission(mission(1, &[1])),
        Definition::Milestone(milestone(1, 1)),
    ] {
        let create = Create {
            actor: HUMAN,
            numbering: Numbering::Allocated,
            definition,
        };
        let _: Written = running.post("/p/demo/create", &token, &create).ok();
    }
    let validate = GroupWrite {
        actor: HUMAN,
        mission: mis(1),
        changes: Group::new(vec![Change::Mission(MissionEvent::Validated {
            mission: mis(1),
        })]),
        read: Vec::new(),
    };
    let grouped: Written = running.post("/p/demo/group", &token, &validate).ok();
    assert_eq!(grouped.entities.len(), 1);

    // a body that is no command, and a protocol version this server does not speak
    let bad = running.send("POST", "/p/demo/create", Some(&token), Some(b"{".to_vec()));
    assert!(matches!(bad.refused(400), Refusal::BadRequest { .. }));
    let url = format!("{}/p/demo/sync_id", running.url);
    let mut response = running
        .agent
        .get(&url)
        .header("Authorization", &format!("Bearer {token}"))
        .header("minifactory-protocol", "99")
        .call()
        .unwrap();
    assert_eq!(response.status().as_u16(), 400);
    let refusal: Refusal =
        serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(
        refusal.to_string(),
        "the client speaks protocol 99, this server speaks 1"
    );
}

#[test]
fn the_routes_of_a_drives_files_answer_for_a_drive_with_none() {
    let running = running();
    let token = running.project("demo", TokenKind::Human);
    let _: Written = running
        .post(
            "/p/demo/create",
            &token,
            &Create {
                actor: minifactory_model::Role::Human(minifactory_model::HumanForm::Terminal),
                numbering: Numbering::Next,
                definition: Definition::Drive(drive(1)),
            },
        )
        .ok();
    let saved: Saved = running
        .send(
            "POST",
            "/p/demo/drives/DRV-0001/files/save?actor=human&message=empty",
            Some(&token),
            Some(Vec::new()),
        )
        .ok();
    assert_eq!((saved.save.save, saved.save.files), (1, 0));
    let listed = running.get("/p/demo/export/files?until=100", &token);
    assert_eq!(listed.status, 200);
    assert_eq!(listed.body, b"[]");
    let bundle = running.get("/p/demo/export/files/DRV-0001?until=100", &token);
    assert_eq!(bundle.status, 200);
    assert!(Bundle::decode(&bundle.body).unwrap().files.is_empty());
    running
        .send(
            "POST",
            "/p/demo/drives/DRV-0001/files/restore?actor=human&batch=r1&session=SES-0001&save=9&since=0",
            Some(&token),
            Some(Vec::new()),
        )
        .refused(404);
}

#[test]
fn drive_files_and_logs_go_up_and_come_down() {
    let running = running();
    let token = running.project("demo", TokenKind::Runner);
    let mut written_by_reviewer = drive(1);
    written_by_reviewer.writers = vec![minifactory_model::Role::Reviewer];
    let _: Written = running
        .post(
            "/p/demo/create",
            &token,
            &Create {
                actor: minifactory_model::Role::Author,
                numbering: Numbering::Next,
                definition: Definition::Drive(written_by_reviewer),
            },
        )
        .ok();
    let bundle = Bundle {
        files: vec![BundleFile {
            path: "notes/a.md".to_owned(),
            bytes: b"# A\n".to_vec(),
        }],
    };
    let saved: Saved = running
        .send(
            "POST",
            "/p/demo/drives/DRV-0001/saves?actor=reviewer",
            Some(&token),
            Some(bundle.encode().unwrap()),
        )
        .ok();
    assert_eq!(saved.save.save, 1);
    let listed: Vec<SaveInfo> = running.get("/p/demo/drives/DRV-0001/saves", &token).ok();
    assert_eq!(listed, vec![saved.save]);
    let files = running.get("/p/demo/drives/DRV-0001/saves/1", &token);
    assert_eq!(files.status, 200);
    assert_eq!(Bundle::decode(&files.body).unwrap(), bundle);
    running
        .get("/p/demo/drives/DRV-0001/saves/2", &token)
        .refused(404);

    // A runner saving as the human is refused.
    let refused = running.send(
        "POST",
        "/p/demo/drives/DRV-0001/saves?actor=human",
        Some(&token),
        Some(bundle.encode().unwrap()),
    );
    assert!(matches!(refused.refused(403), Refusal::Forbidden { .. }));

    let session = Create {
        actor: minifactory_model::Role::Coder,
        numbering: Numbering::Next,
        definition: Definition::Session(super::common::session(1)),
    };
    let _: Written = running.post("/p/demo/create", &token, &session).ok();
    for chunk in ["one\n", "two\n"] {
        let answer = running.send(
            "POST",
            "/p/demo/logs/SES-0001?actor=coder",
            Some(&token),
            Some(chunk.as_bytes().to_vec()),
        );
        assert_eq!(answer.status, 200);
    }
    let log = running.get("/p/demo/logs/SES-0001", &token);
    assert_eq!(log.status, 200);
    assert_eq!(log.body, b"one\ntwo\n");
}

#[test]
fn no_token_an_unknown_or_a_revoked_one_gets_401_and_another_project_403() {
    let running = running();
    let token = running.project("demo", TokenKind::Human);
    let _other = running.project("other", TokenKind::Human);
    let missing = running.send("GET", "/p/demo/sync_id", None, None);
    assert!(matches!(missing.refused(401), Refusal::Unauthorized { .. }));
    // The token is checked before the body is read.
    let unread = running.send("POST", "/p/demo/create", None, Some(b"{".to_vec()));
    assert!(matches!(unread.refused(401), Refusal::Unauthorized { .. }));
    let unknown = running.get("/p/demo/sync_id", "mf_nobody");
    assert!(matches!(unknown.refused(401), Refusal::Unauthorized { .. }));
    let elsewhere = running.get("/p/other/sync_id", &token);
    assert!(matches!(elsewhere.refused(403), Refusal::Forbidden { .. }));
    let not_owner = running.post(
        "/server/create_project",
        &token,
        &CreateProject {
            slug: "mine".to_owned(),
            repository: None,
        },
    );
    assert!(matches!(not_owner.refused(403), Refusal::Forbidden { .. }));

    let minted = running.mint("demo", TokenKind::Human);
    assert_eq!(running.get("/p/demo/sync_id", &minted.token).status, 200);
    let _: minifactory_protocol::Revoked = running
        .post(
            "/server/revoke_token",
            &running.owner,
            &RevokeToken {
                id: minted.id.clone(),
            },
        )
        .ok();
    let revoked = running.get("/p/demo/sync_id", &minted.token);
    assert!(matches!(revoked.refused(401), Refusal::Unauthorized { .. }));
}

#[test]
fn a_runner_token_writing_as_the_human_gets_403_alone_and_in_a_group() {
    let running = running();
    let runner = running.project("demo", TokenKind::Runner);
    let human = running.mint("demo", TokenKind::Human);
    let refused = running
        .post("/p/demo/create", &runner, &create_decision(HUMAN))
        .refused(403);
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    let group = GroupWrite {
        actor: HUMAN,
        mission: mis(1),
        changes: Group::new(vec![Change::Mission(MissionEvent::Validated {
            mission: mis(1),
        })]),
        read: Vec::new(),
    };
    running.post("/p/demo/group", &runner, &group).refused(403);
    let written: Written = running
        .post("/p/demo/create", &human.token, &create_decision(HUMAN))
        .ok();
    assert_eq!(written.sync_id, 1);
    let history: Vec<Logged> = running.get("/p/demo/history/DEC-0001", &human.token).ok();
    assert_eq!(history.first().unwrap().token, human.id);
}

#[test]
fn plain_http_is_refused_off_loopback_and_served_on_it() {
    let refused = Config::parse("listen = \"0.0.0.0:8080\"\n").unwrap_err();
    assert_eq!(
        refused,
        ConfigError::PlainOutsideLoopback("0.0.0.0:8080".parse().unwrap())
    );
    let line = refused.to_string();
    assert!(
        line.contains("0.0.0.0:8080") && !line.contains('\n'),
        "{line}"
    );
    Config::parse("listen = \"127.0.0.1:8080\"\n").unwrap();
    Config::parse("listen = \"[::1]:8080\"\n").unwrap();
    let with_tls =
        Config::parse("listen = \"0.0.0.0:443\"\n[tls]\ncert = \"c.pem\"\nkey = \"k.pem\"\n")
            .unwrap();
    assert!(with_tls.tls.is_some());
    assert!(matches!(
        Config::parse("listen = \"localhost\"\n").unwrap_err(),
        ConfigError::Unreadable(_)
    ));
}

#[test]
fn serve_refuses_plain_http_off_loopback_before_it_listens() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let server = Arc::new(Server::open(&data).unwrap());
    let config = Config {
        github: None,
        listen: "0.0.0.0:0".parse().unwrap(),
        tls: None,
        projects: Default::default(),
        sweep: Default::default(),
    };
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let refused = runtime
        .block_on(minifactory_server::http::serve(
            server,
            &config,
            std::future::pending(),
        ))
        .unwrap_err();
    assert!(refused.to_string().contains("0.0.0.0:0"), "{refused}");
}

/// The time of 1,000 appends one after the other, and of 1,000 from 16 clients at once,
/// over HTTP on loopback with `synchronous = FULL`. Printed for the report; CI runs it
/// with `--nocapture`.
#[test]
fn timing_of_appends() {
    let running = Arc::new(running());
    let token = running.project("demo", TokenKind::Human);
    for _ in 0..17 {
        let create = Create {
            actor: minifactory_model::Role::Coder,
            numbering: Numbering::Next,
            definition: Definition::Session(super::common::session(1)),
        };
        let _: Written = running.post("/p/demo/create", &token, &create).ok();
    }
    let heartbeat = |session: u32, sequence: u64| Append {
        actor: minifactory_model::Role::Coder,
        id: EntityId::Session(SessionId::new(session)),
        sequence,
        event: Event::Session(SessionEvent::Heartbeat { at: t(sequence) }),
    };

    let started = Instant::now();
    for sequence in 1..=1000 {
        let _: Written = running
            .post("/p/demo/append", &token, &heartbeat(17, sequence))
            .ok();
    }
    let sequential = started.elapsed();

    let started = Instant::now();
    let threads: Vec<_> = (1..=16)
        .map(|session| {
            let running = Arc::clone(&running);
            let token = token.clone();
            std::thread::spawn(move || {
                // 1,000 over 16 clients: 8 send 63 and 8 send 62.
                let count = if session <= 8 { 63 } else { 62 };
                for sequence in 1..=count {
                    let _: Written = running
                        .post("/p/demo/append", &token, &heartbeat(session, sequence))
                        .ok();
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let concurrent = started.elapsed();
    let synced: SyncId = running.get("/p/demo/sync_id", &token).ok();
    assert_eq!(synced.sync_id, 17 + 1000 + 1000);
    eprintln!(
        "timing: 1000 sequential appends in {} ms; 1000 appends from 16 clients in {} ms",
        sequential.as_millis(),
        concurrent.as_millis()
    );
}

#[test]
fn a_batch_of_events_is_acknowledged_and_a_replay_is_counted_as_held() {
    use minifactory_protocol::{EventsAck, EventsBatch};

    let running = running();
    let token = running.project("demo", TokenKind::Runner);
    let other = running.project("other", TokenKind::Runner);
    let mut event: minifactory_model::event::Envelope<serde_json::Value> =
        minifactory_model::event::Envelope::new(
            minifactory_model::event::Ulid::from_parts(1_796_464_800_000, 1),
            "test://a",
            "test.event.v1",
            "2026-12-05T10:00:00Z",
        );
    event.data = Some(serde_json::json!({"n": 1}));
    let batch = EventsBatch {
        events: vec![event],
    };
    let first: EventsAck = running.post("/p/demo/events", &token, &batch).ok();
    assert_eq!((first.accepted, first.duplicates), (1, 0));
    let replay: EventsAck = running.post("/p/demo/events", &token, &batch).ok();
    assert_eq!((replay.accepted, replay.duplicates), (0, 1));
    running.post("/p/demo/events", &other, &batch).refused(403);
}

// MIS-0251: the policy is the server's sweep, never a request.
#[test]
fn no_token_kind_writes_as_the_policy_or_assumes_by_hand_over_http() {
    let running = running();
    let human = running.project("demo", TokenKind::Human);
    let owner = running.mint("demo", TokenKind::Owner).token;
    let runner = running.mint("demo", TokenKind::Runner).token;
    let create = Create {
        actor: minifactory_model::Role::Coder,
        numbering: Numbering::Next,
        definition: Definition::Question(question(1)),
    };
    let _: Written = running.post("/p/demo/create", &human, &create).ok();
    for token in [&human, &owner, &runner] {
        for actor in [minifactory_model::Role::Policy, HUMAN] {
            let assume = Append {
                actor,
                id: EntityId::Question(minifactory_model::QuestionId::new(1)),
                sequence: 1,
                event: Event::Question(minifactory_model::QuestionEvent::Assumed { at: t(9) }),
            };
            let answer = running.post("/p/demo/append", token, &assume);
            assert!(
                answer.status == 403 || answer.status == 422,
                "{actor}: {}",
                answer.status
            );
        }
    }
}

#[test]
fn a_query_runs_on_the_server_and_a_query_that_writes_is_refused() {
    use minifactory_protocol::{EventsBatch, EventsQuery, EventsTable};

    let running = running();
    let token = running.project("demo", TokenKind::Runner);
    let other = running.project("other", TokenKind::Runner);
    let mut event: minifactory_model::event::Envelope<serde_json::Value> =
        minifactory_model::event::Envelope::new(
            minifactory_model::event::Ulid::from_parts(1_796_464_800_000, 1),
            "test://a",
            "test.event.v1",
            "2026-12-05T10:00:00Z",
        );
    event.data = Some(serde_json::json!({"n": 1}));
    let batch = EventsBatch {
        events: vec![event],
    };
    running
        .post("/p/demo/events", &token, &batch)
        .ok::<minifactory_protocol::EventsAck>();
    let table: EventsTable = running
        .post(
            "/p/demo/events/query",
            &token,
            &EventsQuery {
                sql: "select count(*) as n from events".to_owned(),
            },
        )
        .ok();
    assert_eq!(table.columns, ["n"]);
    assert_eq!(table.rows, [[serde_json::json!(1)]]);
    let write = EventsQuery {
        sql: "insert into events select * from events".to_owned(),
    };
    let refusal = running
        .post("/p/demo/events/query", &token, &write)
        .refused(400);
    assert!(matches!(&refusal, Refusal::BadRequest { message } if !message.contains('\n')));
    running
        .post("/p/demo/events/query", &other, &write)
        .refused(403);
}
