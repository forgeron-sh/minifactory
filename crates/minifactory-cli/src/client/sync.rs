//! The sync thread of the CLI (DEC-0105): one WebSocket per process, owned by a thread
//! that bootstraps the cache, sends the writes the server has not answered, and applies
//! what comes back. A caller writes through [`Sync::write`], which returns once the write
//! is pending in the cache, and reads the cache.

use std::collections::{BTreeSet, HashMap};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use minifactory_model::{EntityId, Timestamp};
use minifactory_protocol::{ClientMessage, Command, Refusal, ServerMessage, SyncGroup, Versioned};
use thiserror::Error;
use tungstenite::{Error as WsError, Message};

use super::cache::{Applied, Cache, CacheError, Cached};
use super::ws::{self, Socket};

/// Why the sync thread or a call on it failed.
#[derive(Debug, Error)]
pub enum SyncError {
    #[error(transparent)]
    Cache(#[from] CacheError),
    /// The server cannot be reached or does not take the connection.
    #[error("cannot connect to {0}")]
    Connect(String),
    #[error("connection lost: {0}")]
    Lost(String),
    #[error("the sync thread could not start: {0}")]
    Thread(String),
    #[error("a message the server sent cannot be read: {0}")]
    Message(String),
}

/// What became of a write.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Applied to the cache, not yet answered.
    Pending,
    /// The server applied it.
    Confirmed,
    /// The server refused it. The cache has dropped it and its local effect.
    Refused(Refusal),
}

/// How a [`Sync`] connects and retries.
#[derive(Debug, Clone)]
pub struct SyncConfig {
    /// The server, as `http(s)://host[:port]`.
    pub url: String,
    pub slug: String,
    pub token: String,
    /// The cache file of the project, see [`cache_path`].
    pub cache: PathBuf,
    /// What to keep in step: the project, and the missions the caller opens.
    pub groups: Vec<SyncGroup>,
    /// A ping this often (DEC-0105: 30 seconds).
    pub ping: Duration,
    /// The wait before the first reconnection, doubled up to `retry_max`.
    pub retry_min: Duration,
    pub retry_max: Duration,
}

impl SyncConfig {
    pub fn new(url: &str, slug: &str, token: &str, cache: PathBuf, groups: Vec<SyncGroup>) -> Self {
        Self {
            url: url.trim_end_matches('/').to_owned(),
            slug: slug.to_owned(),
            token: token.to_owned(),
            cache,
            groups,
            ping: Duration::from_secs(30),
            retry_min: Duration::from_millis(250),
            retry_max: Duration::from_secs(10),
        }
    }
}

/// The cache file of project `slug` on the server `url`, under the user's data directory
/// `data`. The server is part of the name: two servers may both have a project `demo`.
pub fn cache_path(data: &Path, url: &str, slug: &str) -> PathBuf {
    let server: String = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let slug: String = slug
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    data.join("cache").join(format!("{server}-{slug}.sqlite"))
}

/// What the messages applied since the last [`Sync::take_changes`] changed, for a reader
/// that redraws only what a change reaches.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    /// A bootstrap replaced the cache: any entity may have changed.
    all: bool,
    ids: BTreeSet<EntityId>,
}

impl Changes {
    /// A change to any entity.
    pub fn all() -> Self {
        Self {
            all: true,
            ids: BTreeSet::new(),
        }
    }

    /// A change to these entities.
    pub fn of(ids: impl IntoIterator<Item = EntityId>) -> Self {
        Self {
            all: false,
            ids: ids.into_iter().collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.all && self.ids.is_empty()
    }

    pub fn is_all(&self) -> bool {
        self.all
    }

    /// The entities named, which is not all of them when [`Changes::is_all`].
    pub fn ids(&self) -> impl Iterator<Item = &EntityId> {
        self.ids.iter()
    }

    pub fn merge(&mut self, other: Self) {
        self.all |= other.all;
        self.ids.extend(other.ids);
    }
}

/// The entity a write is about, when the client can tell before the server answers.
fn entity_of(command: &Command) -> Option<EntityId> {
    match command {
        Command::Append(append) => Some(append.id),
        Command::Create(create) => Some(create.definition.id()),
        Command::Group(_)
        | Command::Allocate(_)
        | Command::CreateWithDrive(_)
        | Command::Activate(_)
        | Command::CleanDrive(_)
        | Command::ChangeSettings(_) => None,
    }
}

fn clock_now() -> Timestamp {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    Timestamp::from_unix_seconds(seconds)
}

fn ids_of(entities: &[Versioned]) -> impl Iterator<Item = EntityId> + '_ {
    entities.iter().map(|versioned| versioned.entity.id())
}

#[derive(Default)]
struct State {
    connected: bool,
    /// A snapshot or an incremental answer was applied on the current connection.
    synced: bool,
    outcomes: HashMap<String, Outcome>,
    /// The last thing that went wrong, for a caller that waits in vain.
    error: Option<String>,
    changes: Changes,
    /// The server's messages that refused a write, not yet taken.
    refused: Vec<String>,
    /// When the last message of the server was applied.
    last_delta: Option<Timestamp>,
}

struct Shared {
    cache: Mutex<Cache>,
    /// What the thread asks the server for, which a caller can widen.
    groups: Mutex<Vec<SyncGroup>>,
    state: Mutex<State>,
    changed: Condvar,
    stop: AtomicBool,
    counter: AtomicU64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A thread that panicked left the data as it was between two statements; the cache
    // is a SQLite transaction and the state is flags, so going on is safe.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    fn update(&self, change: impl FnOnce(&mut State)) {
        change(&mut lock(&self.state));
        self.changed.notify_all();
    }
}

/// A running sync: the cache, and the thread that keeps it in step with the server.
pub struct Sync {
    shared: Arc<Shared>,
    outgoing: Sender<ClientMessage>,
    thread: Option<JoinHandle<()>>,
}

/// A write made through [`Sync::write`].
pub struct Mutation {
    id: String,
    shared: Arc<Shared>,
}

impl Mutation {
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Where the write stands now.
    pub fn outcome(&self) -> Outcome {
        lock(&self.shared.state)
            .outcomes
            .get(&self.id)
            .cloned()
            .unwrap_or(Outcome::Pending)
    }

    /// Waits for the server's answer, up to `timeout`; `Pending` if none came.
    pub fn wait(&self, timeout: Duration) -> Outcome {
        let deadline = Instant::now() + timeout;
        let mut state = lock(&self.shared.state);
        loop {
            match state.outcomes.get(&self.id) {
                Some(Outcome::Pending) | None => {}
                Some(done) => return done.clone(),
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Outcome::Pending;
            }
            state = self
                .shared
                .changed
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

impl Sync {
    /// Opens the cache and starts the thread. It returns at once: the connection is made
    /// in the background, and reads show the cache as it was left until it answers.
    pub fn start(config: SyncConfig) -> Result<Self, SyncError> {
        if let Some(parent) = config.cache.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| SyncError::Thread(format!("{}: {err}", parent.display())))?;
        }
        let cache = Cache::open(&config.cache)?;
        let shared = Arc::new(Shared {
            cache: Mutex::new(cache),
            groups: Mutex::new(config.groups.clone()),
            state: Mutex::new(State::default()),
            changed: Condvar::new(),
            stop: AtomicBool::new(false),
            counter: AtomicU64::new(0),
        });
        let (outgoing, incoming) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("minifactory-sync".to_owned())
            .spawn({
                let shared = Arc::clone(&shared);
                move || run(&shared, &config, &incoming)
            })
            .map_err(|err| SyncError::Thread(err.to_string()))?;
        Ok(Self {
            shared,
            outgoing,
            thread: Some(thread),
        })
    }

    /// Queues `command` and returns once it is pending in the cache; the server's answer
    /// comes through the returned [`Mutation`]. Offline, the write waits in the cache and
    /// is sent in order when the connection returns, even after this process ends.
    pub fn write(&self, command: Command) -> Result<Mutation, SyncError> {
        let id = self.next_id();
        // Pending is recorded before the write is queued: once queued, a reconnection can
        // send and settle it, and a later insert would erase the answer.
        self.shared.update(|state| {
            state.outcomes.insert(id.clone(), Outcome::Pending);
        });
        // The cache lock is held across the queue and the send, so the channel carries
        // writes in the order the cache queued them.
        let queued = {
            let cache = lock(&self.shared.cache);
            cache.mutate(&id, command).inspect(|message| {
                // The thread owns the receiver while it runs; a send that fails means it
                // ended, and the write stays queued in the cache for the next start.
                self.outgoing.send(message.clone()).ok();
            })
        };
        if let Err(err) = queued {
            self.shared.update(|state| {
                state.outcomes.remove(&id);
            });
            return Err(err.into());
        }
        Ok(Mutation {
            id,
            shared: Arc::clone(&self.shared),
        })
    }

    fn next_id(&self) -> String {
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let mut random = [0_u8; 4];
        // A failure leaves zeros: the counter and the clock still tell two writes apart.
        getrandom::fill(&mut random).ok();
        format!(
            "{at:x}-{:x}-{:08x}",
            self.shared.counter.fetch_add(1, Ordering::Relaxed),
            u32::from_le_bytes(random)
        )
    }

    /// The entity as a reader sees it: confirmed state, pending writes on top.
    pub fn read(&self, id: EntityId) -> Result<Option<Cached>, SyncError> {
        Ok(lock(&self.shared.cache).read(id)?)
    }

    pub fn entities(&self) -> Result<Vec<Cached>, SyncError> {
        Ok(lock(&self.shared.cache).entities()?)
    }

    /// Whether the cache holds the groups' state as of this connection.
    pub fn is_synced(&self) -> bool {
        lock(&self.shared.state).synced
    }

    /// Whether the socket is open now.
    pub fn is_connected(&self) -> bool {
        lock(&self.shared.state).connected
    }

    /// The last connection error, kept until a connection succeeds.
    pub fn last_error(&self) -> Option<String> {
        lock(&self.shared.state).error.clone()
    }

    /// What changed since the last call, and nothing more until the next message.
    pub fn take_changes(&self) -> Changes {
        std::mem::take(&mut lock(&self.shared.state).changes)
    }

    /// The server's messages that refused a write since the last call: the cache has
    /// already dropped those writes and their local effect.
    pub fn take_refused(&self) -> Vec<String> {
        std::mem::take(&mut lock(&self.shared.state).refused)
    }

    /// The entities a write the server has not answered is about.
    pub fn pending_ids(&self) -> Result<BTreeSet<EntityId>, SyncError> {
        Ok(lock(&self.shared.cache)
            .pending()?
            .iter()
            .filter_map(|pending| entity_of(&pending.command))
            .collect())
    }

    /// When the last message of the server was applied, kept while the connection is gone.
    pub fn last_delta(&self) -> Option<Timestamp> {
        lock(&self.shared.state).last_delta
    }

    /// What the thread keeps in step.
    pub fn groups(&self) -> Vec<SyncGroup> {
        lock(&self.shared.groups).clone()
    }

    /// Asks for `groups` from now on, and again after each reconnection. A cache that
    /// holds other groups is bootstrapped from nothing, as the cache decides.
    pub fn set_groups(&self, groups: Vec<SyncGroup>) -> Result<(), SyncError> {
        // The cache lock first, as the connection takes them: the other order could leave
        // this call and a reconnecting thread each holding what the other waits for.
        let cache = lock(&self.shared.cache);
        let mut held = lock(&self.shared.groups);
        if *held == groups {
            return Ok(());
        }
        let message = cache.bootstrap(&groups)?;
        *held = groups;
        self.shared.update(|state| state.synced = false);
        self.outgoing.send(message).ok();
        Ok(())
    }

    /// Waits until the cache is in step with the server; false if `timeout` passed first.
    pub fn wait_synced(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let mut state = lock(&self.shared.state);
        while !state.synced {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            state = self
                .shared
                .changed
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        true
    }
}

impl Drop for Sync {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

fn run(shared: &Arc<Shared>, config: &SyncConfig, incoming: &Receiver<ClientMessage>) {
    let mut delay = config.retry_min;
    while !shared.stop.load(Ordering::Relaxed) {
        let started = Instant::now();
        let ended = session(shared, config, incoming);
        shared.update(|state| {
            state.connected = false;
            state.synced = false;
            if let Err(err) = &ended {
                state.error = Some(err.to_string());
            }
        });
        // A connection that held for a while starts the backoff over.
        if started.elapsed() > config.retry_max {
            delay = config.retry_min;
        }
        let until = Instant::now() + delay;
        while Instant::now() < until && !shared.stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(20));
        }
        delay = (delay * 2).min(config.retry_max);
    }
}

fn send(socket: &mut Socket, message: &ClientMessage) -> Result<(), SyncError> {
    let text = serde_json::to_string(message).map_err(|err| SyncError::Message(err.to_string()))?;
    socket
        .send(Message::text(text))
        .map_err(|err| SyncError::Lost(err.to_string()))
}

/// One connection, from the handshake to its end. Ok when the thread was told to stop.
fn session(
    shared: &Arc<Shared>,
    config: &SyncConfig,
    incoming: &Receiver<ClientMessage>,
) -> Result<(), SyncError> {
    let mut socket = ws::connect(&config.url, &config.slug, &config.token)?;
    shared.update(|state| {
        state.connected = true;
        state.error = None;
    });
    let mut silent_since = Instant::now();
    let mut last_ping = Instant::now();

    // The queue is read after the channel is emptied: a write made between the two is in
    // the queue, one made after is in the channel, so none is missed. A write sent twice
    // is answered by the server with its first delta, which the cache settles once.
    while incoming.try_recv().is_ok() {}
    let (bootstrap, pending) = {
        let cache = lock(&shared.cache);
        (cache.bootstrap(&lock(&shared.groups))?, cache.pending()?)
    };
    send(&mut socket, &bootstrap)?;
    for write in pending {
        send(
            &mut socket,
            &ClientMessage::Mutate {
                mutation: write.mutation,
                command: write.command,
            },
        )?;
    }

    // A server that has said nothing for four of its pings (30 seconds apart) is gone.
    let silence = config.ping * 4;
    loop {
        if shared.stop.load(Ordering::Relaxed) {
            socket.close(None).ok();
            return Ok(());
        }
        while let Ok(message) = incoming.try_recv() {
            send(&mut socket, &message)?;
        }
        if last_ping.elapsed() >= config.ping {
            socket
                .send(Message::Ping(Vec::new().into()))
                .map_err(|err| SyncError::Lost(err.to_string()))?;
            last_ping = Instant::now();
        }
        if silent_since.elapsed() > silence {
            return Err(SyncError::Lost("the server went silent".to_owned()));
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                silent_since = Instant::now();
                let message: ServerMessage = serde_json::from_str(text.as_str())
                    .map_err(|err| SyncError::Message(err.to_string()))?;
                handle(shared, &mut socket, message)?;
            }
            Ok(Message::Close(_)) => {
                return Err(SyncError::Lost("closed by the server".to_owned()));
            }
            Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {
                silent_since = Instant::now();
            }
            Err(WsError::Io(err))
                if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(WsError::ConnectionClosed | WsError::AlreadyClosed) => {
                return Err(SyncError::Lost("closed".to_owned()));
            }
            Err(err) => return Err(SyncError::Lost(err.to_string())),
        }
    }
}

fn handle(
    shared: &Arc<Shared>,
    socket: &mut Socket,
    message: ServerMessage,
) -> Result<(), SyncError> {
    let bootstrapped = matches!(
        message,
        ServerMessage::Snapshot { .. } | ServerMessage::Since { .. }
    );
    // What the message changes, read before it is applied: a refusal changes what the
    // write it removes had shown.
    let changes = match &message {
        ServerMessage::Snapshot { .. } => Changes::all(),
        ServerMessage::Since { entities, .. } => Changes::of(ids_of(entities)),
        ServerMessage::Delta(delta) => Changes::of(ids_of(&delta.entities)),
        ServerMessage::Refused {
            mutation: Some(mutation),
            ..
        } => {
            let pending = lock(&shared.cache).pending()?;
            match pending.iter().find(|write| write.mutation == *mutation) {
                Some(write) => {
                    entity_of(&write.command).map_or_else(Changes::all, |id| Changes::of([id]))
                }
                None => Changes::default(),
            }
        }
        ServerMessage::Refused { mutation: None, .. } => Changes::default(),
        ServerMessage::Files(_)
        | ServerMessage::FilesDelta(_)
        | ServerMessage::FilesPage(_)
        | ServerMessage::FileChunk(_) => Changes::default(),
    };
    let applied = lock(&shared.cache).apply(message)?;
    match applied {
        Applied::Updated { settled, .. } => {
            shared.update(|state| {
                if bootstrapped {
                    state.synced = true;
                }
                if let Some(mutation) = settled {
                    state.outcomes.insert(mutation, Outcome::Confirmed);
                }
                state.last_delta = Some(clock_now());
                state.changes.merge(changes);
            });
        }
        Applied::Gap(bootstrap) => {
            shared.update(|state| state.synced = false);
            send(socket, &bootstrap)?;
        }
        Applied::Refused { mutation, refusal } => shared.update(|state| {
            state.last_delta = Some(clock_now());
            state.changes.merge(changes);
            match mutation {
                Some(mutation) => {
                    state.refused.push(refusal.to_string());
                    state.outcomes.insert(mutation, Outcome::Refused(refusal));
                }
                None => state.error = Some(refusal.to_string()),
            }
        }),
    }
    Ok(())
}
