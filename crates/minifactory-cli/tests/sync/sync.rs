//! The tests of the sync thread (MIS-0164, milestone 1).

#[path = "../support/mod.rs"]
mod support;

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use minifactory_cli::client::{Changes, Client, Outcome, Sync, SyncConfig, cache_path};
use minifactory_model::stored::Record;
use minifactory_model::{Decision, DecisionEvent, DecisionId, EntityId, HumanForm, Role};
use minifactory_protocol::{
    Append, Command, Create, Definition, Event, Numbering, SyncGroup, TokenKind,
};
use support::Served;
use tempfile::TempDir;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const SLUG: &str = "demo";
const LONG: Duration = Duration::from_secs(15);

/// A TCP proxy between the sync thread and the server that a test can cut, refuse and
/// hold back, to play the network.
struct Proxy {
    address: SocketAddr,
    down: Arc<AtomicBool>,
    hold: Arc<AtomicBool>,
    open: Arc<Mutex<Vec<TcpStream>>>,
}

impl Proxy {
    fn start(upstream: &str) -> Self {
        let upstream = upstream.trim_start_matches("http://").to_owned();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let proxy = Self {
            address,
            down: Arc::new(AtomicBool::new(false)),
            hold: Arc::new(AtomicBool::new(false)),
            open: Arc::new(Mutex::new(Vec::new())),
        };
        let (down, hold, open) = (
            Arc::clone(&proxy.down),
            Arc::clone(&proxy.hold),
            Arc::clone(&proxy.open),
        );
        std::thread::spawn(move || {
            for client in listener.incoming().flatten() {
                if down.load(Ordering::SeqCst) {
                    client.shutdown(Shutdown::Both).ok();
                    continue;
                }
                let Ok(server) = TcpStream::connect(&upstream) else {
                    continue;
                };
                open.lock().unwrap().push(client.try_clone().unwrap());
                open.lock().unwrap().push(server.try_clone().unwrap());
                let (mut from_client, mut to_server) =
                    (client.try_clone().unwrap(), server.try_clone().unwrap());
                std::thread::spawn(move || copy(&mut from_client, &mut to_server, None));
                let (mut from_server, mut to_client) = (server, client);
                let hold = Arc::clone(&hold);
                std::thread::spawn(move || copy(&mut from_server, &mut to_client, Some(hold)));
            }
        });
        proxy
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// Closes every connection now.
    fn cut(&self) {
        for stream in self.open.lock().unwrap().drain(..) {
            stream.shutdown(Shutdown::Both).ok();
        }
    }

    /// The network is gone (true), or back (false).
    fn set_down(&self, down: bool) {
        self.down.store(down, Ordering::SeqCst);
        if down {
            self.cut();
        }
    }

    /// What the server sends is held back (true) or let through (false).
    fn set_hold(&self, hold: bool) {
        self.hold.store(hold, Ordering::SeqCst);
    }
}

fn copy(from: &mut TcpStream, to: &mut TcpStream, hold: Option<Arc<AtomicBool>>) {
    let mut buffer = [0_u8; 8192];
    loop {
        let Ok(read) = from.read(&mut buffer) else {
            break;
        };
        if read == 0 {
            break;
        }
        while hold
            .as_ref()
            .is_some_and(|hold| hold.load(Ordering::SeqCst))
        {
            std::thread::sleep(Duration::from_millis(5));
        }
        if to.write_all(&buffer[..read]).is_err() {
            break;
        }
    }
    to.shutdown(Shutdown::Both).ok();
    from.shutdown(Shutdown::Both).ok();
}

struct Fixture {
    served: Served,
    proxy: Proxy,
    token: String,
    data: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let served = Served::start(SLUG);
        let proxy = Proxy::start(&served.url);
        let token = served.token(TokenKind::Human, SLUG);
        Self {
            served,
            proxy,
            token,
            data: tempfile::tempdir().unwrap(),
        }
    }

    fn client(&self) -> Client {
        self.served.client(SLUG, &self.token)
    }

    fn cache(&self) -> PathBuf {
        cache_path(self.data.path(), &self.proxy.url(), SLUG)
    }

    fn config(&self) -> SyncConfig {
        let mut config = SyncConfig::new(
            &self.proxy.url(),
            SLUG,
            &self.token,
            self.cache(),
            vec![SyncGroup::Project],
        );
        config.retry_min = Duration::from_millis(50);
        config.retry_max = Duration::from_millis(200);
        config
    }

    fn sync(&self) -> Sync {
        let sync = Sync::start(self.config()).unwrap();
        assert!(sync.wait_synced(LONG), "synced: {:?}", sync.last_error());
        sync
    }

    /// A decision created on the server, not yet accepted.
    fn decision(&self) -> DecisionId {
        let client = self.client();
        let id = client.allocate::<DecisionId>().unwrap();
        client
            .append::<Decision>(
                id,
                None,
                &Record::Created(Decision::new(id, "Served")),
                HUMAN,
            )
            .unwrap();
        id
    }

    /// The events written on `id` so far, creation included.
    fn written(&self, id: DecisionId) -> usize {
        self.client().history::<Decision>(id).unwrap().len()
    }
}

fn accept(id: DecisionId, sequence: u64) -> Command {
    Command::Append(Append {
        actor: HUMAN,
        id: EntityId::Decision(id),
        sequence,
        event: Event::Decision(DecisionEvent::Accepted { decision: id }),
    })
}

fn create(id: DecisionId) -> Command {
    Command::Create(Create {
        actor: HUMAN,
        numbering: Numbering::Allocated,
        definition: Definition::Decision(Decision::new(id, "Queued")),
    })
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + LONG;
    while !done() {
        assert!(Instant::now() < deadline, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn shown(sync: &Sync, id: DecisionId) -> minifactory_cli::client::Cached {
    sync.read(EntityId::Decision(id)).unwrap().unwrap()
}

#[test]
fn a_write_returns_before_its_delta_and_shows_pending_then_confirmed() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    fixture.proxy.set_hold(true);

    let before = Instant::now();
    let write = sync.write(accept(id, 1)).unwrap();
    let returned = before.elapsed();
    assert!(shown(&sync, id).pending);
    assert_eq!(write.outcome(), Outcome::Pending);
    assert_eq!(write.wait(Duration::from_millis(300)), Outcome::Pending);

    fixture.proxy.set_hold(false);
    assert_eq!(write.wait(LONG), Outcome::Confirmed);
    let confirmed = before.elapsed();
    until("the cache confirms", || !shown(&sync, id).pending);
    assert_eq!(shown(&sync, id).versioned.sequence, 2);
    assert_eq!(fixture.written(id), 2);
    println!("write returned in {returned:?}, confirmed in {confirmed:?} (held 300 ms)");
}

#[test]
fn a_write_the_server_refuses_leaves_the_cache_with_the_servers_message() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    // Another actor moves the decision; the cache holds it at sequence 2 and a write that
    // read sequence 1 has no local effect, so only the server can refuse it.
    fixture
        .client()
        .append::<Decision>(
            id,
            Some(fixture.client().head(id).unwrap().unwrap()),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN,
        )
        .unwrap();
    until("the cache sees the move", || {
        shown(&sync, id).versioned.sequence == 2
    });
    let write = sync.write(accept(id, 1)).unwrap();
    let Outcome::Refused(refusal) = write.wait(LONG) else {
        unreachable!("the server refuses a write on a moved entity");
    };
    assert!(refusal.to_string().contains("moved"), "{refusal}");
    assert!(!shown(&sync, id).pending);
    assert_eq!(fixture.written(id), 2);
}

#[test]
fn a_connection_cut_after_mutate_and_before_the_delta_applies_the_write_once() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    fixture.proxy.set_hold(true);
    let write = sync.write(accept(id, 1)).unwrap();
    until("the server applied it", || fixture.written(id) == 2);

    // The delta is on the wire side of the proxy, never delivered: the connection dies.
    fixture.proxy.cut();
    fixture.proxy.set_hold(false);

    assert_eq!(write.wait(LONG), Outcome::Confirmed);
    until("the cache confirms", || !shown(&sync, id).pending);
    assert_eq!(fixture.written(id), 2, "applied exactly once");
}

#[test]
fn writes_made_while_the_server_is_unreachable_are_applied_in_order_on_return() {
    let fixture = Fixture::new();
    let (first, second) = {
        let client = fixture.client();
        (
            client.allocate::<DecisionId>().unwrap(),
            client.allocate::<DecisionId>().unwrap(),
        )
    };
    let sync = fixture.sync();
    fixture.proxy.set_down(true);
    until("the thread notices", || !sync.is_connected());

    // The acceptance only holds if the creation came first.
    let writes = [
        sync.write(create(first)).unwrap(),
        sync.write(accept(first, 1)).unwrap(),
        sync.write(create(second)).unwrap(),
    ];
    assert!(shown(&sync, first).pending);
    assert!(writes.iter().all(|w| w.outcome() == Outcome::Pending));

    fixture.proxy.set_down(false);
    for write in &writes {
        assert_eq!(write.wait(LONG), Outcome::Confirmed);
    }
    assert_eq!(fixture.written(first), 2);
    assert_eq!(fixture.written(second), 1);
}

#[test]
fn a_queued_gate_on_an_entity_another_actor_moved_is_refused_and_removed() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    fixture.proxy.set_down(true);
    until("the thread notices", || !sync.is_connected());

    let write = sync.write(accept(id, 1)).unwrap();
    assert!(shown(&sync, id).pending);
    fixture
        .client()
        .append::<Decision>(
            id,
            Some(fixture.client().head(id).unwrap().unwrap()),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN,
        )
        .unwrap();

    fixture.proxy.set_down(false);
    assert!(matches!(write.wait(LONG), Outcome::Refused(_)));
    until("the cache catches up", || {
        let cached = shown(&sync, id);
        !cached.pending && cached.versioned.sequence == 2
    });
    assert_eq!(fixture.written(id), 2);
}

#[test]
fn a_write_queued_by_one_process_is_sent_by_the_next() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    {
        let sync = fixture.sync();
        fixture.proxy.set_down(true);
        until("the thread notices", || !sync.is_connected());
        sync.write(accept(id, 1)).unwrap();
    }
    assert_eq!(fixture.written(id), 1);
    fixture.proxy.set_down(false);
    let sync = fixture.sync();
    until("the cache confirms", || {
        let cached = shown(&sync, id);
        !cached.pending && cached.versioned.sequence == 2
    });
    assert_eq!(fixture.written(id), 2);
}

#[test]
fn the_cache_file_is_named_by_server_and_project() {
    let one = cache_path(
        std::path::Path::new("/d"),
        "https://a.example:8443/",
        "demo",
    );
    let two = cache_path(std::path::Path::new("/d"), "https://b.example", "demo");
    assert_ne!(one, two);
    assert!(one.starts_with("/d/cache"));
    assert!(
        one.to_string_lossy()
            .ends_with("a.example_8443-demo.sqlite")
    );
}

#[test]
fn a_store_with_a_sync_writes_events_through_the_cache_and_returns_the_confirmed_head() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let repo = tempfile::tempdir().unwrap();
    assert!(
        std::process::Command::new("git")
            .arg("init")
            .arg("-q")
            .arg(repo.path())
            .status()
            .unwrap()
            .success()
    );
    let store = fixture.served.connect(repo.path(), SLUG);
    let sync = fixture.sync();
    let store = store.with_sync(sync);
    let head = store
        .append::<Decision>(
            id,
            Some(minifactory_cli::state::Head::new(1)),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN,
        )
        .unwrap();
    assert_eq!(head.sequence(), 2);
    assert_eq!(fixture.written(id), 2);
    let sync = store.sync().unwrap();
    assert!(!shown(sync, id).pending);

    // A refusal comes back as the store's own error, and nothing is left pending.
    let refused = store.append::<Decision>(
        id,
        Some(minifactory_cli::state::Head::new(1)),
        &Record::Event(DecisionEvent::Accepted { decision: id }),
        HUMAN,
    );
    assert!(refused.is_err());
    assert!(!shown(sync, id).pending);
}

// MIS-0150 milestone 1: the cache tells its subscribers what each applied message changed.

#[test]
fn a_bootstrap_changes_everything_and_a_delta_names_the_entities_it_changed() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    assert!(
        sync.take_changes().is_all(),
        "a snapshot may change any entity"
    );
    assert!(sync.take_changes().is_empty(), "taken once");

    fixture
        .client()
        .append::<Decision>(
            id,
            Some(fixture.client().head(id).unwrap().unwrap()),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN,
        )
        .unwrap();
    let mut seen = Changes::default();
    until("the delta is told", || {
        seen.merge(sync.take_changes());
        !seen.is_empty()
    });
    assert!(!seen.is_all());
    assert_eq!(
        seen.ids().copied().collect::<Vec<_>>(),
        vec![EntityId::Decision(id)]
    );
}

#[test]
fn a_refused_write_is_told_with_its_entity_and_the_servers_message() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    fixture
        .client()
        .append::<Decision>(
            id,
            Some(fixture.client().head(id).unwrap().unwrap()),
            &Record::Event(DecisionEvent::Accepted { decision: id }),
            HUMAN,
        )
        .unwrap();
    until("the cache sees the move", || {
        shown(&sync, id).versioned.sequence == 2
    });
    sync.take_changes();

    let write = sync.write(accept(id, 1)).unwrap();
    let Outcome::Refused(refusal) = write.wait(LONG) else {
        unreachable!("the server refuses a write on a moved entity");
    };
    let mut seen = Changes::default();
    until("the refusal is told", || {
        seen.merge(sync.take_changes());
        seen.ids().any(|seen| *seen == EntityId::Decision(id))
    });
    assert_eq!(sync.take_refused(), vec![refusal.to_string()]);
    assert!(sync.take_refused().is_empty(), "taken once");
}

#[test]
fn the_entities_with_a_write_the_server_has_not_answered_are_named() {
    let fixture = Fixture::new();
    let id = fixture.decision();
    let sync = fixture.sync();
    assert!(sync.pending_ids().unwrap().is_empty());
    fixture.proxy.set_hold(true);
    let write = sync.write(accept(id, 1)).unwrap();
    assert_eq!(
        sync.pending_ids().unwrap().into_iter().collect::<Vec<_>>(),
        vec![EntityId::Decision(id)]
    );
    fixture.proxy.set_hold(false);
    assert_eq!(write.wait(LONG), Outcome::Confirmed);
    assert!(sync.pending_ids().unwrap().is_empty());
}

#[test]
fn the_time_of_the_last_applied_message_is_kept_across_a_cut() {
    let fixture = Fixture::new();
    let sync = fixture.sync();
    let at = sync.last_delta().expect("the bootstrap was applied");
    fixture.proxy.set_down(true);
    until("the thread notices", || !sync.is_connected());
    assert_eq!(sync.last_delta(), Some(at));
}

#[test]
fn widening_the_groups_bootstraps_again_and_is_kept_for_a_reconnection() {
    let fixture = Fixture::new();
    let sync = fixture.sync();
    assert_eq!(sync.groups(), vec![SyncGroup::Project]);
    sync.take_changes();
    let wider = vec![
        SyncGroup::Project,
        SyncGroup::Mission {
            mission: "MIS-0001".parse().unwrap(),
        },
    ];
    sync.set_groups(wider.clone()).unwrap();
    assert_eq!(sync.groups(), wider);
    let mut seen = Changes::default();
    until("the new bootstrap is applied", || {
        seen.merge(sync.take_changes());
        seen.is_all()
    });
    fixture.proxy.cut();
    until("the thread notices", || !sync.is_synced());
    until("the thread is back", || sync.is_synced());
    assert_eq!(sync.groups(), wider);
}
