//! MIS-0150: the view on a server project, redrawn on each delta.

use minifactory_model::{DebtId, DecisionId, EntityId, MilestoneId, MissionId, NoteId};

use crate::view::live::shows;
use minifactory_cli::client::Changes;

fn of(ids: &[EntityId]) -> Changes {
    Changes::of(ids.iter().copied())
}

#[test]
fn a_delta_that_changes_only_entities_no_page_shows_causes_no_redraw() {
    let hidden = of(&[
        EntityId::Note(NoteId::new(1)),
        EntityId::Debt(DebtId::new(2)),
    ]);
    assert!(!shows(&hidden));
}

#[test]
fn a_delta_that_changes_one_entity_a_page_shows_redraws() {
    assert!(shows(&of(&[EntityId::Mission(MissionId::new(3))])));
    assert!(shows(&of(&[EntityId::Milestone(MilestoneId::new(3))])));
    assert!(shows(&of(&[
        EntityId::Note(NoteId::new(1)),
        EntityId::Decision(DecisionId::new(4)),
    ])));
}

#[test]
fn a_bootstrap_redraws_whatever_it_holds() {
    assert!(shows(&Changes::all()));
    assert!(!shows(&Changes::default()));
}

// MIS-0150 milestone 2: the view and the overview on the cache, end to end.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, VecDeque};
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_cli::client::{Client, Sync, SyncConfig, cache_path};
use minifactory_cli::state::{Head, Store};
use minifactory_model::stored::Record;
use minifactory_model::{Decision, DecisionEvent, HumanForm, MissionSnapshot, Role, Timestamp};
use minifactory_protocol::{SyncGroup, TokenKind};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::super::Live;
use super::super::act::Act;
use super::super::app::App;
use super::super::draw::draw;
use super::super::live::Link;
use super::super::look::Look;
use super::super::model::{Snapshot, read};
use super::super::pages::Page;
use super::super::screen_tests::{ctrl_c, key, screen_of};
use super::super::{Clock, Input, Next, World, event_loop_on};
use super::{Fixture, shell_keys};
use crate::failure::Failure;
use crate::session::Raised;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const LONG: Duration = Duration::from_secs(15);

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + LONG;
    while !done() {
        assert!(Instant::now() < deadline, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A TCP proxy that counts the HTTP requests that pass (the WebSocket upgrade is not
/// one), and that tests cut, refuse and hold back.
struct Proxy {
    address: SocketAddr,
    requests: Arc<AtomicUsize>,
    down: Arc<AtomicBool>,
    hold: Arc<AtomicBool>,
    open: Arc<Mutex<Vec<TcpStream>>>,
}

impl Proxy {
    fn start(upstream: &str) -> Self {
        let upstream = upstream.trim_start_matches("http://").to_owned();
        let listener = TcpListener::bind("127.0.0.1:0").expect("binds");
        let proxy = Self {
            address: listener.local_addr().expect("address"),
            requests: Arc::new(AtomicUsize::new(0)),
            down: Arc::new(AtomicBool::new(false)),
            hold: Arc::new(AtomicBool::new(false)),
            open: Arc::new(Mutex::new(Vec::new())),
        };
        let (requests, down, hold, open) = (
            Arc::clone(&proxy.requests),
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
                if let (Ok(a), Ok(b)) = (client.try_clone(), server.try_clone()) {
                    open.lock().expect("lock").extend([a, b]);
                }
                let (Ok(mut from_client), Ok(mut to_server)) =
                    (client.try_clone(), server.try_clone())
                else {
                    continue;
                };
                let requests = Arc::clone(&requests);
                let socket = Arc::new(AtomicBool::new(false));
                let marked = Arc::clone(&socket);
                std::thread::spawn(move || {
                    copy(
                        &mut from_client,
                        &mut to_server,
                        None,
                        Some((requests, marked)),
                    );
                });
                let (mut from_server, mut to_client) = (server, client);
                let hold = Arc::clone(&hold);
                std::thread::spawn(move || {
                    copy(&mut from_server, &mut to_client, Some((hold, socket)), None);
                });
            }
        });
        proxy
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    fn set_down(&self, down: bool) {
        self.down.store(down, Ordering::SeqCst);
        if down {
            for stream in self.open.lock().expect("lock").drain(..) {
                stream.shutdown(Shutdown::Both).ok();
            }
        }
    }

    fn set_hold(&self, hold: bool) {
        self.hold.store(hold, Ordering::SeqCst);
    }
}

fn copy(
    from: &mut TcpStream,
    to: &mut TcpStream,
    hold: Option<(Arc<AtomicBool>, Arc<AtomicBool>)>,
    requests: Option<(Arc<AtomicUsize>, Arc<AtomicBool>)>,
) {
    let mut buffer = [0_u8; 8192];
    while let Ok(read) = from.read(&mut buffer) {
        if read == 0 {
            break;
        }
        if let Some((requests, socket)) = &requests {
            let head = String::from_utf8_lossy(&buffer[..read]).to_ascii_lowercase();
            let starts = ["get ", "post ", "put ", "patch ", "delete "]
                .iter()
                .any(|method| head.starts_with(method));
            if starts && head.contains("upgrade: websocket") {
                socket.store(true, Ordering::SeqCst);
            } else if starts {
                requests.fetch_add(1, Ordering::SeqCst);
            }
        }
        // Only the WebSocket is held: the screen's own requests still pass.
        while hold.as_ref().is_some_and(|(hold, socket)| {
            hold.load(Ordering::SeqCst) && socket.load(Ordering::SeqCst)
        }) {
            std::thread::sleep(Duration::from_millis(5));
        }
        if to.write_all(&buffer[..read]).is_err() {
            break;
        }
    }
    to.shutdown(Shutdown::Both).ok();
    from.shutdown(Shutdown::Both).ok();
}

/// A fixture whose store reads through the cache, and whose requests pass the proxy.
struct Watched {
    f: Fixture,
    proxy: Proxy,
    store: Store,
    _data: tempfile::TempDir,
}

impl Watched {
    fn new(f: Fixture) -> Self {
        let proxy = Proxy::start(&f.served.url);
        let token = f.served.token(TokenKind::Human, "demo");
        let data = tempfile::tempdir().expect("tempdir");
        let mut groups = vec![SyncGroup::Project];
        for (id, _) in &f.store.read_all::<MissionSnapshot>().map_or_else(
            |_| Vec::new(),
            |all| {
                all.into_iter()
                    .map(|entry| (entry.snapshot.mission.id, ()))
                    .collect()
            },
        ) {
            groups.push(SyncGroup::Mission { mission: *id });
        }
        let mut config = SyncConfig::new(
            &proxy.url(),
            "demo",
            &token,
            cache_path(data.path(), &proxy.url(), "demo"),
            groups,
        );
        config.retry_min = Duration::from_millis(50);
        config.retry_max = Duration::from_millis(200);
        let sync = Sync::start(config).expect("starts");
        assert!(sync.wait_synced(LONG), "synced: {:?}", sync.last_error());
        let client = Client::new(&proxy.url(), "demo", &token).expect("client");
        let store = Store::open(f.path())
            .expect("opens")
            .with_client(client)
            .live(sync);
        Self {
            f,
            proxy,
            store,
            _data: data,
        }
    }

    /// A client of another actor, straight to the server.
    fn other_client(&self) -> Client {
        let token = self.f.served.token(TokenKind::Human, "demo");
        Client::new(&self.f.served.url, "demo", &token).expect("client")
    }

    fn world(&self) -> Live<'_> {
        Live::new(
            &self.store,
            crate::actor::Actor::Human,
            Err("no file".to_owned()),
            &|| Raised::NONE,
        )
    }

    /// A decision another client created, not yet accepted.
    fn decision(&self) -> minifactory_model::DecisionId {
        let id = self
            .f
            .store
            .allocate::<minifactory_model::DecisionId>(HUMAN)
            .expect("id");
        self.f
            .store
            .append::<Decision>(
                id,
                None,
                &Record::Created(Decision::new(id, "Served")),
                HUMAN,
            )
            .expect("created");
        id
    }
}

fn accepted(id: minifactory_model::DecisionId) -> Record<Decision, DecisionEvent> {
    Record::Event(DecisionEvent::Accepted { decision: id })
}

/// A world that wraps the live one and times its readings.
struct Probe<'a> {
    inner: Live<'a>,
    reads: Arc<Mutex<Vec<Instant>>>,
}

impl World for Probe<'_> {
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure> {
        self.reads.lock().expect("lock").push(Instant::now());
        self.inner.read(now)
    }
    fn carry(&mut self, act: &Act) -> anyhow::Result<crate::output::Output> {
        self.inner.carry(act)
    }
    fn raised(&self) -> Raised {
        self.inner.raised()
    }
    fn live(&self) -> bool {
        self.inner.live()
    }
    fn changes(&mut self) -> minifactory_cli::client::Changes {
        self.inner.changes()
    }
    fn pending(&self) -> BTreeSet<String> {
        self.inner.pending()
    }
    fn link(&self) -> Link {
        self.inner.link()
    }
    fn refused(&mut self) -> Vec<String> {
        self.inner.refused()
    }
}

/// Waits for real, in slices of what the loop asks, until told to end.
struct Waiting {
    done: Arc<AtomicBool>,
}

impl Input for Waiting {
    fn next(&mut self, wait: Duration) -> io::Result<Next> {
        std::thread::sleep(wait.min(Duration::from_millis(10)));
        Ok(if self.done.load(Ordering::SeqCst) {
            Next::Key(ctrl_c())
        } else {
            Next::Timeout
        })
    }
}

#[test]
fn a_step_written_by_another_client_shows_within_200_ms_and_nothing_is_requested_between_deltas() {
    let f = Fixture::empty();
    f.mission("Live", 1);
    let watched = Watched::new(f);
    let other = watched.other_client();
    let reads = Arc::new(Mutex::new(Vec::new()));
    let done = Arc::new(AtomicBool::new(false));
    let mut probe = Probe {
        inner: watched.world(),
        reads: Arc::clone(&reads),
    };
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).expect("terminal");
    let (idle, latency) = std::thread::scope(|scope| {
        let helper = scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            let before = watched.proxy.requests();
            std::thread::sleep(Duration::from_millis(400));
            let idle = watched.proxy.requests() - before;
            let id = other
                .allocate::<minifactory_model::DecisionId>()
                .expect("id");
            other
                .append::<Decision>(
                    id,
                    None,
                    &Record::Created(Decision::new(id, "Written elsewhere")),
                    HUMAN,
                )
                .expect("written");
            let written = Instant::now();
            until("the view reads again", || {
                reads.lock().expect("lock").len() >= 2
            });
            let again = reads.lock().expect("lock")[1];
            std::thread::sleep(Duration::from_millis(300));
            done.store(true, Ordering::SeqCst);
            (idle, again.saturating_duration_since(written))
        });
        let exit = event_loop_on(
            &mut terminal,
            &mut Waiting {
                done: Arc::clone(&done),
            },
            &mut probe,
            true,
            &super::super::Wall::new(),
        );
        assert!(exit.is_ok());
        helper.join().expect("joins")
    });
    println!("the view read again {latency:?} after the write");
    assert_eq!(idle, 0, "requests between two deltas");
    assert!(latency < Duration::from_millis(200), "{latency:?}");
    assert_eq!(
        reads.lock().expect("lock").len(),
        2,
        "one reading per delta"
    );
}

#[test]
fn the_store_of_a_live_view_reads_the_cache_and_asks_the_server_for_nothing() {
    let f = Fixture::empty();
    let (mission, _) = f.mission("Cached", 2);
    let watched = Watched::new(f);
    let before = watched.proxy.requests();
    let missions = watched.store.read_all::<MissionSnapshot>().expect("reads");
    assert_eq!(missions.len(), 1);
    let one = watched
        .store
        .read::<MissionSnapshot>(mission)
        .expect("reads");
    assert!(one.is_some());
    assert_eq!(
        watched.store.list::<MissionId>().expect("lists").ids,
        vec![mission]
    );
    assert!(watched.store.head(mission).expect("head").is_some());
    assert_eq!(watched.proxy.requests(), before);
}

/// What a scripted world is told, as the loop asks.
#[derive(Default)]
struct Script {
    changes: RefCell<minifactory_cli::client::Changes>,
    pending: RefCell<BTreeSet<String>>,
    refused: RefCell<Vec<String>>,
    link: Cell<Option<Link>>,
    reads: Cell<u32>,
}

struct Scripted<'a> {
    f: &'a Fixture,
    script: Rc<Script>,
}

impl World for Scripted<'_> {
    fn read(&mut self, _now: Timestamp) -> Result<Snapshot, Failure> {
        self.script.reads.set(self.script.reads.get() + 1);
        read(&self.f.store, self.f.now)
    }
    fn carry(&mut self, _act: &Act) -> anyhow::Result<crate::output::Output> {
        Err(anyhow::anyhow!("this world does not act"))
    }
    fn raised(&self) -> Raised {
        Raised::NONE
    }
    fn live(&self) -> bool {
        true
    }
    fn changes(&mut self) -> minifactory_cli::client::Changes {
        std::mem::take(&mut self.script.changes.borrow_mut())
    }
    fn pending(&self) -> BTreeSet<String> {
        self.script.pending.borrow().clone()
    }
    fn link(&self) -> Link {
        self.script.link.get().unwrap_or(Link::Online)
    }
    fn refused(&mut self) -> Vec<String> {
        std::mem::take(&mut self.script.refused.borrow_mut())
    }
    fn settings(&mut self, _snapshot: &Snapshot) -> super::super::settings::Settings {
        super::super::settings::Settings::in_memory()
    }
}

#[derive(Clone, Default)]
struct Fake(Rc<Cell<Duration>>);

impl Clock for Fake {
    fn now(&self) -> Duration {
        self.0.get()
    }
}

/// Ticks of the world's own pace, the keys first, then `on_tick` at each tick.
struct Ticks<'a> {
    clock: Fake,
    keys: VecDeque<KeyEvent>,
    tick: usize,
    total: usize,
    on_tick: Box<dyn FnMut(usize) + 'a>,
    waits: Vec<Duration>,
}

impl Input for Ticks<'_> {
    fn next(&mut self, wait: Duration) -> io::Result<Next> {
        if let Some(event) = self.keys.pop_front() {
            return Ok(Next::Key(event));
        }
        self.waits.push(wait);
        self.tick += 1;
        if self.tick > self.total {
            return Ok(Next::Key(ctrl_c()));
        }
        (self.on_tick)(self.tick);
        self.clock.0.set(self.clock.0.get() + wait);
        Ok(Next::Timeout)
    }
}

/// Runs the loop on the scripted world for `total` ticks and returns the last frame, with
/// the number of readings and the waits the loop asked for.
fn run(
    f: &Fixture,
    script: &Rc<Script>,
    keys: &str,
    total: usize,
    on_tick: impl FnMut(usize),
) -> (String, u32, Vec<Duration>) {
    let clock = Fake::default();
    let mut input = Ticks {
        clock: clock.clone(),
        keys: shell_keys(keys).into(),
        tick: 0,
        total,
        on_tick: Box::new(on_tick),
        waits: Vec::new(),
    };
    let mut world = Scripted {
        f,
        script: Rc::clone(script),
    };
    let mut terminal = Terminal::new(TestBackend::new(160, 40)).expect("terminal");
    let exit = event_loop_on(&mut terminal, &mut input, &mut world, true, &clock);
    assert!(exit.is_ok());
    (screen_of(&terminal), script.reads.get(), input.waits)
}

#[test]
fn the_loop_of_a_live_world_does_not_poll_and_reads_only_for_a_change_it_shows() {
    let f = Fixture::empty();
    f.mission("Shown", 1);
    // Ten seconds of nothing: the old loop read every two seconds.
    let script = Rc::new(Script::default());
    let (_, reads, waits) = run(&f, &script, "", 200, |_| {});
    assert_eq!(reads, 1, "no reading without a delta");
    assert!(waits.iter().all(|wait| *wait <= Duration::from_millis(100)));

    // A delta of entities no page shows.
    let script = Rc::new(Script::default());
    let hidden = Rc::clone(&script);
    let (_, reads, _) = run(&f, &script, "", 20, move |tick| {
        if tick == 3 {
            hidden
                .changes
                .borrow_mut()
                .merge(minifactory_cli::client::Changes::of([
                    minifactory_model::EntityId::Note(minifactory_model::NoteId::new(1)),
                ]));
        }
    });
    assert_eq!(reads, 1, "a change no page shows costs no redraw");

    // A delta of one that a page shows.
    let script = Rc::new(Script::default());
    let shown = Rc::clone(&script);
    let (_, reads, _) = run(&f, &script, "", 20, move |tick| {
        if tick == 3 {
            shown
                .changes
                .borrow_mut()
                .merge(minifactory_cli::client::Changes::of([
                    minifactory_model::EntityId::Mission(MissionId::new(1)),
                ]));
        }
    });
    assert_eq!(reads, 2);
}

#[test]
fn a_refused_action_shows_the_servers_message_and_the_pending_sign_goes() {
    let f = Fixture::empty();
    let script = Rc::new(Script::default());
    script.pending.borrow_mut().insert("DEC-0001".to_owned());
    let driver = Rc::clone(&script);
    let (frame, reads, _) = run(&f, &script, "", 12, move |tick| {
        if tick == 4 {
            driver.pending.borrow_mut().clear();
            driver
                .refused
                .borrow_mut()
                .push("DEC-0001 moved: expected 1, found 2".to_owned());
        }
    });
    assert!(
        frame.contains("DEC-0001 moved: expected 1, found 2"),
        "{frame}"
    );
    assert_eq!(reads, 2, "the screen returns to the confirmed state");
}

#[test]
fn with_the_connection_cut_the_status_line_gives_the_time_of_the_last_delta() {
    let f = Fixture::empty();
    let last = Timestamp::from_unix_seconds(1_800_000_000);
    let script = Rc::new(Script::default());
    let driver = Rc::clone(&script);
    let (offline, _, _) = run(&f, &script, "", 6, move |tick| {
        if tick == 2 {
            driver.link.set(Some(Link::Offline {
                last_delta: Some(last),
            }));
        }
    });
    assert!(offline.contains("offline"), "{offline}");
    assert!(offline.contains(&crate::time::utc(last)), "{offline}");

    let script = Rc::new(Script::default());
    let driver = Rc::clone(&script);
    let (back, _, _) = run(&f, &script, "", 10, move |tick| {
        if tick == 2 {
            driver.link.set(Some(Link::Offline {
                last_delta: Some(last),
            }));
        }
        if tick == 5 {
            driver.link.set(Some(Link::Online));
        }
    });
    assert!(!back.contains("offline"), "{back}");
}

fn decisions_page(world: &mut impl World) -> String {
    let now = Timestamp::from_unix_seconds(1_800_000_000);
    let mut app = App::new(world.read(now).expect("reads")).with_look(Look::still());
    app.page = Page::Decisions;
    app.pending = world.pending();
    let mut terminal = Terminal::new(TestBackend::new(160, 40)).expect("terminal");
    terminal.draw(|frame| draw(frame, &app)).expect("draws");
    screen_of(&terminal)
}

#[test]
fn an_action_shows_at_once_as_pending_and_is_confirmed_by_its_delta() {
    let watched = Watched::new(Fixture::empty());
    let id = watched.decision();
    until("the cache holds the decision", || {
        watched.store.head(id).ok().flatten().is_some()
    });
    let mut world = watched.world();
    watched.proxy.set_hold(true);

    let written = Instant::now();
    watched
        .store
        .append::<Decision>(id, Some(Head::new(1)), &accepted(id), HUMAN)
        .expect("queued, not awaited");
    assert!(
        written.elapsed() < Duration::from_secs(2),
        "the write waited for the server"
    );
    assert_eq!(world.pending(), BTreeSet::from([id.to_string()]));
    let held = decisions_page(&mut world);
    assert!(held.contains("pending"), "{held}");

    watched.proxy.set_hold(false);
    until("the delta confirms it", || world.pending().is_empty());
    let settled = decisions_page(&mut world);
    assert!(!settled.contains("pending"), "{settled}");
    assert!(settled.contains("accepted"), "{settled}");
}

#[test]
fn an_action_the_server_refuses_is_dropped_and_the_servers_message_is_told() {
    let watched = Watched::new(Fixture::empty());
    let id = watched.decision();
    let mut world = watched.world();
    until("the cache holds the decision", || {
        watched.store.head(id).ok().flatten().is_some()
    });
    // Another client moves the decision before the write is sent.
    watched.proxy.set_hold(true);
    let other = watched.other_client();
    other
        .append::<Decision>(id, Some(Head::new(1)), &accepted(id), HUMAN)
        .expect("moved");
    watched
        .store
        .append::<Decision>(id, Some(Head::new(1)), &accepted(id), HUMAN)
        .expect("queued");
    watched.proxy.set_hold(false);
    let mut told = Vec::new();
    until("the refusal comes", || {
        told.extend(world.refused());
        !told.is_empty()
    });
    assert!(told[0].contains("moved"), "{told:?}");
    assert!(world.pending().is_empty());
}

#[test]
fn a_cut_connection_is_a_link_that_remembers_the_last_delta_until_it_returns() {
    let watched = Watched::new(Fixture::empty());
    let world = watched.world();
    assert_eq!(world.link(), Link::Online);
    watched.proxy.set_down(true);
    until("the link is told offline", || {
        matches!(
            world.link(),
            Link::Offline {
                last_delta: Some(_)
            }
        )
    });
    watched.proxy.set_down(false);
    until("the link is back", || world.link() == Link::Online);
}

#[test]
fn the_overview_reads_every_project_from_its_cache() {
    use crate::overview::model::{open_live, read_with};
    use crate::overview::projects::Project;

    let (first, second) = (Fixture::empty(), Fixture::empty());
    first.mission("One", 1);
    second.mission("Two", 1);
    second.mission("Three", 1);
    let projects = vec![
        Project {
            name: "first".to_owned(),
            path: first.path().to_path_buf(),
        },
        Project {
            name: "second".to_owned(),
            path: second.path().to_path_buf(),
        },
    ];
    let data = tempfile::tempdir().expect("tempdir");
    let stores = open_live(&projects, data.path());
    for store in &stores {
        let store = store.as_ref().expect("opens");
        let sync = store.sync().expect("syncs");
        assert!(sync.wait_synced(LONG), "{:?}", sync.last_error());
    }
    let lines = read_with(&projects, &stores, crate::write::now());
    let waiting: Vec<_> = lines
        .iter()
        .map(|line| (line.name.clone(), line.state.clone().map(|_| ())))
        .collect();
    assert_eq!(
        waiting,
        vec![("first".to_owned(), Ok(())), ("second".to_owned(), Ok(()))]
    );
    let queued = |line: &crate::overview::model::Line| line.text();
    assert!(queued(&lines[0]).contains("first"), "{}", queued(&lines[0]));
    assert_ne!(queued(&lines[0]), queued(&lines[1]));

    // A mission written elsewhere reaches the cache of that project, and only that one.
    let store = stores[0].as_ref().expect("opens");
    crate::view::live::changes_of(store);
    crate::view::live::changes_of(stores[1].as_ref().expect("opens"));
    first.mission("Four", 1);
    let sync = store.sync().expect("syncs");
    until("the delta reaches the cache", || {
        crate::view::live::shows(&crate::view::live::changes_of(store))
    });
    assert!(sync.is_connected());
    assert!(
        crate::view::live::changes_of(stores[1].as_ref().expect("opens")).is_empty(),
        "the other project's cache heard nothing"
    );
}

fn _keys() -> KeyEvent {
    key(KeyCode::Char('q'))
}
