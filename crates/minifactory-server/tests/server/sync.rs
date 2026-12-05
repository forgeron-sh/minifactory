//! Milestone 1 of MIS-0162: the sync WebSocket, driven by a blocking client as the CLI
//! will be, against a server started in the test process.

use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use minifactory_model::{EntityId, Role, SessionEvent, SessionId};
use minifactory_protocol::{
    Append, ClientMessage, Command, Create, Definition, Delta, Event, Numbering, ServerMessage,
    SyncGroup, TokenKind, Versioned,
};
use minifactory_server::{Caller, Done, Server, SyncLimits, Work};
use tempfile::TempDir;
use tungstenite::client::IntoClientRequest;
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};

use crate::common::*;

struct Running {
    _dir: TempDir,
    server: Arc<Server>,
    addr: SocketAddr,
    token: String,
    _runtime: tokio::runtime::Runtime,
}

fn running(limits: SyncLimits) -> Running {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let mut server = Server::open(&data).unwrap();
    server.set_sync_limits(limits);
    server.create_project("demo", None).unwrap();
    let token = server
        .mint(TokenKind::Human, "human", &["demo".to_owned()], None)
        .unwrap()
        .token;
    let server = Arc::new(server);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let addr = listener.local_addr().unwrap();
    runtime.spawn(minifactory_server::http::serve_plain(
        listener,
        Arc::clone(&server),
        std::future::pending(),
    ));
    Running {
        _dir: dir,
        server,
        addr,
        token,
        _runtime: runtime,
    }
}

impl Running {
    fn connect(&self) -> Client {
        let mut request = format!("ws://{}/p/demo/sync", self.addr)
            .into_client_request()
            .unwrap();
        request.headers_mut().insert(
            "authorization",
            format!("Bearer {}", self.token).parse().unwrap(),
        );
        let (socket, _) = tungstenite::connect(request).unwrap();
        let mut client = Client { socket };
        client.timeout(Duration::from_secs(10));
        client
    }

    fn caller(&self) -> Caller {
        Caller::new("tok_test", TokenKind::Human)
    }
}

struct Client {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
}

impl Client {
    fn timeout(&mut self, limit: Duration) {
        match self.socket.get_mut() {
            MaybeTlsStream::Plain(stream) => stream.set_read_timeout(Some(limit)).unwrap(),
            _ => unreachable!("the tests speak plain HTTP"),
        }
    }

    fn send(&mut self, message: &ClientMessage) {
        let text = serde_json::to_string(message).unwrap();
        self.socket.send(Message::text(text)).unwrap();
    }

    /// The next message of the server, pings aside.
    fn next(&mut self) -> ServerMessage {
        loop {
            match self.socket.read().unwrap() {
                Message::Text(text) => return serde_json::from_str(text.as_str()).unwrap(),
                Message::Ping(_) | Message::Pong(_) => {}
                other => panic!("unexpected frame {other:?}"),
            }
        }
    }

    fn bootstrap(&mut self, sync_id: Option<u64>, groups: &[SyncGroup]) -> ServerMessage {
        self.send(&ClientMessage::Bootstrap {
            sync_id,
            groups: groups.to_vec(),
        });
        self.next()
    }

    fn delta(&mut self) -> Delta {
        match self.next() {
            ServerMessage::Delta(delta) => delta,
            other => panic!("expected a delta, got {other:?}"),
        }
    }
}

fn decision_mutation(id: &str) -> ClientMessage {
    ClientMessage::Mutate {
        mutation: id.to_owned(),
        command: Command::Create(Create {
            actor: HUMAN,
            numbering: Numbering::Next,
            definition: Definition::Decision(decision(1)),
        }),
    }
}

fn ids(entities: &[Versioned]) -> Vec<String> {
    entities
        .iter()
        .map(|versioned| versioned.entity.id().to_string())
        .collect()
}

const PROJECT: &[SyncGroup] = &[SyncGroup::Project];

#[test]
fn a_bootstrap_gets_snapshots_without_a_sync_id_and_only_what_changed_with_a_recent_one() {
    let running = running(SyncLimits::default());
    let mut writer = running.connect();
    writer.bootstrap(None, PROJECT);
    for n in 1..=3 {
        writer.send(&decision_mutation(&format!("m{n}")));
        assert_eq!(writer.delta().sync_id, n);
    }

    let mut fresh = running.connect();
    match fresh.bootstrap(None, PROJECT) {
        ServerMessage::Snapshot { sync_id, entities } => {
            assert_eq!(sync_id, 3);
            assert_eq!(ids(&entities), ["DEC-0001", "DEC-0002", "DEC-0003"]);
        }
        other => panic!("{other:?}"),
    }
    match fresh.bootstrap(Some(2), PROJECT) {
        ServerMessage::Since { sync_id, entities } => {
            assert_eq!(sync_id, 3);
            assert_eq!(ids(&entities), ["DEC-0003"]);
        }
        other => panic!("{other:?}"),
    }
    match fresh.bootstrap(Some(3), PROJECT) {
        ServerMessage::Since { sync_id, entities } => {
            assert_eq!((sync_id, entities.len()), (3, 0));
        }
        other => panic!("{other:?}"),
    }
    // A `syncId` the project has not reached cannot be continued from.
    assert!(matches!(
        fresh.bootstrap(Some(99), PROJECT),
        ServerMessage::Snapshot { .. }
    ));
    // The groups bound what is sent: a mission nobody wrote holds nothing.
    let mission = SyncGroup::Mission { mission: mis(1) };
    match fresh.bootstrap(None, &[mission]) {
        ServerMessage::Snapshot { entities, .. } => assert!(entities.is_empty()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn two_clients_each_receive_the_others_mutation_as_a_delta_in_sync_id_order() {
    let running = running(SyncLimits::default());
    let groups = [SyncGroup::Project, SyncGroup::Mission { mission: mis(1) }];
    let mut first = running.connect();
    let mut second = running.connect();
    // Only on the mission's board, which the decisions are not on.
    let mut board = running.connect();
    first.bootstrap(None, &groups);
    second.bootstrap(None, &groups);
    board.bootstrap(None, &[SyncGroup::Mission { mission: mis(1) }]);

    // One after the other, each heard by both before the next is sent, so the order the
    // writer takes them in is the order sent.
    let (mut heard, mut overheard) = (Vec::new(), Vec::new());
    first.send(&decision_mutation("a1"));
    heard.push(first.delta());
    overheard.push(second.delta());
    second.send(&decision_mutation("b1"));
    overheard.push(second.delta());
    heard.push(first.delta());
    first.send(&decision_mutation("a2"));
    heard.push(first.delta());
    overheard.push(second.delta());
    assert_eq!(
        heard.iter().map(|delta| delta.sync_id).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(
        overheard
            .iter()
            .map(|delta| delta.sync_id)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    let mine = |deltas: &[Delta]| -> Vec<Option<String>> {
        deltas.iter().map(|delta| delta.mutation.clone()).collect()
    };
    assert_eq!(
        mine(&heard),
        [Some("a1".to_owned()), None, Some("a2".to_owned())]
    );
    assert_eq!(mine(&overheard), [None, Some("b1".to_owned()), None]);
    assert!(heard.iter().all(|delta| delta.entities.len() == 1));

    // The board's client sees every `syncId` without a gap, and none of the entities.
    let silent: Vec<Delta> = (0..3).map(|_| board.delta()).collect();
    assert_eq!(
        silent.iter().map(|delta| delta.sync_id).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert!(silent.iter().all(|delta| delta.entities.is_empty()));
}

#[test]
fn a_mutation_sent_twice_writes_once_and_both_sends_get_the_same_delta() {
    let running = running(SyncLimits::default());
    let mut client = running.connect();
    client.bootstrap(None, PROJECT);
    client.send(&decision_mutation("once"));
    let original = client.delta();
    client.send(&decision_mutation("once"));
    let again = client.delta();
    assert_eq!(again, original);
    assert_eq!(original.mutation.as_deref(), Some("once"));

    // From another connection of the same token, as after a reconnect.
    let mut other = running.connect();
    other.bootstrap(None, PROJECT);
    other.send(&decision_mutation("once"));
    assert_eq!(other.delta(), original);

    let project = running.server.project("demo").unwrap();
    let synced = running.server.project("demo").unwrap();
    drop(synced);
    let sync_id = running._runtime.block_on(project.sync_id()).unwrap();
    assert_eq!(sync_id, 1);
    let decisions = running
        ._runtime
        .block_on(project.entities(minifactory_protocol::Kind::Decision))
        .unwrap();
    assert_eq!(decisions.len(), 1);
}

#[test]
fn a_mutation_the_model_refuses_is_refused_and_a_write_before_a_bootstrap_too() {
    let running = running(SyncLimits::default());
    let mut client = running.connect();
    client.send(&decision_mutation("early"));
    match client.next() {
        ServerMessage::Refused { mutation, .. } => assert_eq!(mutation.as_deref(), Some("early")),
        other => panic!("{other:?}"),
    }
    client.bootstrap(None, PROJECT);
    client.send(&ClientMessage::Mutate {
        mutation: "gone".to_owned(),
        command: Command::Append(Append {
            actor: Role::Coder,
            id: EntityId::Session(SessionId::new(9)),
            sequence: 1,
            event: Event::Session(SessionEvent::Heartbeat { at: t(1) }),
        }),
    });
    match client.next() {
        ServerMessage::Refused { mutation, refusal } => {
            assert_eq!(mutation.as_deref(), Some("gone"));
            assert!(refusal.to_string().contains("SES-0009"), "{refusal}");
        }
        other => panic!("{other:?}"),
    }
}

/// A session whose host is large, so each heartbeat's delta is too and a client that does
/// not read fills the kernel's buffers long before the writes end.
fn heavy_session() -> minifactory_model::Session {
    minifactory_model::Session::start(
        SessionId::new(1),
        mis(1),
        Role::Coder,
        "h".repeat(8 * 1024),
        t(0),
        300,
    )
    .unwrap()
}

/// Writes `count` heartbeats straight to the project, as fast as its writer takes them,
/// and returns how long that took.
fn heartbeats(running: &Running, count: u64, from: u64) -> Duration {
    let project = running.server.project("demo").unwrap();
    let started = Instant::now();
    for sequence in from..from + count {
        let work = Work::Command(Command::Append(Append {
            actor: Role::Coder,
            id: EntityId::Session(SessionId::new(1)),
            sequence,
            event: Event::Session(SessionEvent::Heartbeat { at: t(sequence) }),
        }));
        let done = running
            ._runtime
            .block_on(project.write(running.caller(), work))
            .unwrap();
        assert!(matches!(done, Done::Written(_)));
    }
    started.elapsed()
}

#[test]
fn a_client_that_stops_reading_is_disconnected_and_the_writer_does_not_slow_down() {
    let limits = SyncLimits {
        send_timeout: Duration::from_secs(1),
        ..SyncLimits::default()
    };
    let running = running(limits);
    let mut maker = running.connect();
    maker.bootstrap(None, PROJECT);
    maker.send(&ClientMessage::Mutate {
        mutation: "session".to_owned(),
        command: Command::Create(Create {
            actor: Role::Coder,
            numbering: Numbering::Next,
            definition: Definition::Session(heavy_session()),
        }),
    });
    maker.delta();
    drop(maker);

    // The writer alone, with nobody listening.
    let baseline = heartbeats(&running, 2_000, 1);
    let baseline_rate = 2_000.0 / baseline.as_secs_f64();

    let mut stalled = running.connect();
    stalled.bootstrap(None, PROJECT);
    // It reads nothing from here on, while 10,000 deltas go out.
    let elapsed = heartbeats(&running, 10_000, 2_001);
    let rate = 10_000.0 / elapsed.as_secs_f64();
    eprintln!(
        "writer: {baseline_rate:.0} writes/s alone, {rate:.0} writes/s with a stalled client"
    );
    assert!(
        rate > baseline_rate * 0.5,
        "{rate:.0} writes/s against {baseline_rate:.0} alone"
    );

    // What it had been sent is still in its buffers; then the connection ends.
    stalled.timeout(Duration::from_secs(10));
    let mut received = 0_u32;
    let ended = loop {
        match stalled.socket.read() {
            Ok(Message::Text(_)) => received += 1,
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            Ok(Message::Close(_)) | Err(tungstenite::Error::ConnectionClosed) => break true,
            Ok(other) => panic!("{other:?}"),
            Err(tungstenite::Error::Io(err))
                if err.kind() == std::io::ErrorKind::WouldBlock
                    || err.kind() == std::io::ErrorKind::TimedOut =>
            {
                break false;
            }
            Err(_) => break true,
        }
    };
    assert!(
        ended,
        "the connection was still open after {received} messages"
    );
    assert!(received < 10_000, "it was sent every delta: {received}");
}

/// Prints the server process's memory with 1,000 idle connections, for the report.
/// Run with `--nocapture` to see it.
#[test]
fn idle_connections_memory() {
    use std::process::{Command, Stdio};
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let binary = env!("CARGO_BIN_EXE_minifactory-server");
    let init = Command::new(binary)
        .arg("init")
        .arg(&data)
        .output()
        .unwrap();
    let token = String::from_utf8(init.stdout).unwrap().trim().to_owned();
    assert!(
        Command::new(binary)
            .args(["--data"])
            .arg(&data)
            .args(["project", "create", "demo"])
            .status()
            .unwrap()
            .success()
    );
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::fs::write(
        data.join("server.toml"),
        format!("listen = \"127.0.0.1:{port}\"\n"),
    )
    .unwrap();
    let mut child = Command::new(binary)
        .args(["--data"])
        .arg(&data)
        .arg("serve")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let rss = |pid: u32| -> u64 {
        std::fs::read_to_string(format!("/proc/{pid}/status"))
            .unwrap()
            .lines()
            .find_map(|line| line.strip_prefix("VmRSS:"))
            .and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse().ok())
            .unwrap()
    };
    let started = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(started.elapsed() < Duration::from_secs(20), "no server");
        std::thread::sleep(Duration::from_millis(50));
    }
    let pid = child.id();
    let before = rss(pid);
    let mut open = Vec::new();
    for _ in 0..1000 {
        let mut request = format!("ws://127.0.0.1:{port}/p/demo/sync")
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        let (mut socket, _) = tungstenite::connect(request).unwrap();
        let text = serde_json::to_string(&ClientMessage::Bootstrap {
            sync_id: None,
            groups: vec![SyncGroup::Project],
        })
        .unwrap();
        socket.send(Message::text(text)).unwrap();
        socket.read().unwrap();
        open.push(socket);
    }
    std::thread::sleep(Duration::from_secs(1));
    let after = rss(pid);
    eprintln!(
        "memory: {before} kB before, {after} kB with 1000 idle connections, {} bytes each",
        (after - before) * 1024 / 1000
    );
    child.kill().ok();
    child.wait().ok();
}

// MIS-0251: the policy is the server's sweep, never a request.
#[test]
fn a_mutation_cannot_write_as_the_policy_over_the_socket() {
    let running = running(SyncLimits::default());
    let mut client = running.connect();
    client.bootstrap(None, PROJECT);
    client.send(&ClientMessage::Mutate {
        mutation: "q".to_owned(),
        command: Command::Create(Create {
            actor: Role::Coder,
            numbering: Numbering::Next,
            definition: Definition::Question(question(1)),
        }),
    });
    assert_eq!(client.delta().sync_id, 1);
    for (n, actor) in [Role::Policy, HUMAN].into_iter().enumerate() {
        client.send(&ClientMessage::Mutate {
            mutation: format!("a{n}"),
            command: Command::Append(Append {
                actor,
                id: EntityId::Question(minifactory_model::QuestionId::new(1)),
                sequence: 1,
                event: Event::Question(minifactory_model::QuestionEvent::Assumed { at: t(9) }),
            }),
        });
        assert!(matches!(client.next(), ServerMessage::Refused { .. }));
    }
}
