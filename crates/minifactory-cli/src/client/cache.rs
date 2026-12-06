//! The CLI's cache of one project (DEC-0105): the entities the client asked the server
//! for, the last `syncId` it applied, and the writes the server has not answered yet.
//!
//! The cache does no network I/O. It turns what the server sends into changes of its own
//! state and tells the caller what to send back: the caller owns the socket.

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_model::architecture::Architecture;
use minifactory_model::bench::Bench;
use minifactory_model::plain_note::Note;
use minifactory_model::product::Product;
use minifactory_model::research::Research;
use minifactory_model::stored::{Record, RecordOf, Stored};
use minifactory_model::trap::Trap;
use minifactory_model::{
    Decision, Delivery, Drive, EntityId, FixSnapshot, Initiative, MilestoneSnapshot,
    MissionSnapshot, Question, Session, Snapshot, Ticket,
};
use minifactory_protocol::{
    ClientMessage, Command, Delta, Entity, Event, Numbering, Refusal, ServerMessage, SyncGroup,
    Versioned,
};
use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

/// Why the cache could not be read or written. A cache is rebuilt by a bootstrap, so
/// every one of these is cured by deleting the file.
#[derive(Debug, Error)]
pub enum CacheError {
    #[error("cache: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("cache: a stored value is not readable: {0}")]
    Stored(#[from] serde_json::Error),
    #[error("cache: {0}")]
    Id(#[from] minifactory_model::IdError),
}

/// What applying one message from the server did.
#[derive(Debug, Clone, PartialEq)]
pub enum Applied {
    /// The cache moved to `sync_id` (or already was past it) and holds what the message
    /// carried. `settled` is the client mutation the message confirmed, if any.
    Updated {
        sync_id: u64,
        settled: Option<String>,
    },
    /// A `syncId` is missing between the cache and the delta. Nothing was applied: send
    /// this bootstrap, from the last `syncId` that was.
    Gap(Box<ClientMessage>),
    /// The server refused. The mutation, if one is named, is out of the queue and its
    /// local effect is gone.
    Refused {
        mutation: Option<String>,
        refusal: Refusal,
    },
}

/// An entity as a reader sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Cached {
    pub versioned: Versioned,
    /// Whether a write the server has not confirmed changed it.
    pub pending: bool,
}

/// A write waiting for the server's answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    pub mutation: String,
    pub command: Command,
}

/// The cache of one project, in one SQLite file.
pub struct Cache {
    db: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;
CREATE TABLE IF NOT EXISTS entities (
    id TEXT PRIMARY KEY,
    sequence INTEGER NOT NULL,
    entity TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS pending (
    position INTEGER PRIMARY KEY AUTOINCREMENT,
    mutation TEXT NOT NULL UNIQUE,
    command TEXT NOT NULL
) STRICT;
";

const SYNC_ID: &str = "sync_id";
const GROUPS: &str = "groups";
/// The groups of the last bootstrap sent, held only once a snapshot of them is applied.
const WANTED: &str = "wanted";

impl Cache {
    /// Opens the cache at `path`, creating it. The parent directory exists.
    pub fn open(path: &Path) -> Result<Self, CacheError> {
        Self::with(Connection::open(path)?)
    }

    /// A cache that lives as long as the value does.
    pub fn in_memory() -> Result<Self, CacheError> {
        Self::with(Connection::open_in_memory()?)
    }

    fn with(db: Connection) -> Result<Self, CacheError> {
        db.execute_batch(SCHEMA)?;
        Ok(Self { db })
    }

    /// The last `syncId` applied, none for a cache that was never bootstrapped.
    pub fn sync_id(&self) -> Result<Option<u64>, CacheError> {
        Ok(self
            .meta(SYNC_ID)?
            .and_then(|value| value.parse::<u64>().ok()))
    }

    fn meta(&self, key: &str) -> Result<Option<String>, CacheError> {
        Ok(self
            .db
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    fn set_meta(db: &Connection, key: &str, value: &str) -> Result<(), CacheError> {
        db.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// The groups the cache holds: the ones a snapshot was applied for.
    pub fn groups(&self) -> Result<Vec<SyncGroup>, CacheError> {
        self.groups_of(GROUPS)
    }

    fn groups_of(&self, key: &str) -> Result<Vec<SyncGroup>, CacheError> {
        match self.meta(key)? {
            Some(text) => Ok(serde_json::from_str(&text)?),
            None => Ok(Vec::new()),
        }
    }

    /// The bootstrap to send for `groups`: from the last `syncId` when they are exactly
    /// the groups held, from nothing when one is added or dropped, since the server
    /// cannot know what the cache holds and a partial answer would leave a group missing
    /// or a dropped one stale. The groups are held only once the answer is applied, so a
    /// connection cut before it asks for everything again.
    pub fn bootstrap(&self, groups: &[SyncGroup]) -> Result<ClientMessage, CacheError> {
        let held = self.groups()?;
        let same = groups.iter().all(|group| held.contains(group))
            && held.iter().all(|group| groups.contains(group));
        Self::set_meta(&self.db, WANTED, &serde_json::to_string(groups)?)?;
        Ok(ClientMessage::Bootstrap {
            sync_id: if same { self.sync_id()? } else { None },
            groups: groups.to_vec(),
        })
    }

    /// Applies one message of the server, in one transaction.
    pub fn apply(&mut self, message: ServerMessage) -> Result<Applied, CacheError> {
        let groups = self.groups()?;
        let last = self.sync_id()?;
        let wanted = self.meta(WANTED)?;
        let tx = self.db.transaction()?;
        let applied = match message {
            ServerMessage::Snapshot { sync_id, entities } => {
                tx.execute("DELETE FROM entities", [])?;
                store_all(&tx, &entities)?;
                Self::set_meta(&tx, SYNC_ID, &sync_id.to_string())?;
                if let Some(wanted) = &wanted {
                    Self::set_meta(&tx, GROUPS, wanted)?;
                }
                Applied::Updated {
                    sync_id,
                    settled: None,
                }
            }
            ServerMessage::Since { sync_id, entities } => {
                store_all(&tx, &entities)?;
                let at = last.map_or(sync_id, |last| last.max(sync_id));
                Self::set_meta(&tx, SYNC_ID, &at.to_string())?;
                Applied::Updated {
                    sync_id: at,
                    settled: None,
                }
            }
            ServerMessage::Delta(Delta {
                sync_id,
                mutation,
                entities,
            }) => match last {
                // A delta before any bootstrap has nothing to follow.
                None => Applied::Gap(Box::new(ClientMessage::Bootstrap {
                    sync_id: None,
                    groups,
                })),
                Some(last) if sync_id > last.saturating_add(1) => {
                    Applied::Gap(Box::new(ClientMessage::Bootstrap {
                        sync_id: Some(last),
                        groups,
                    }))
                }
                Some(last) => {
                    // A delta at or before `last` is a mutation sent again: its entities
                    // are applied only where they are newer, and it still settles.
                    store_all(&tx, &entities)?;
                    if let Some(mutation) = &mutation {
                        tx.execute("DELETE FROM pending WHERE mutation = ?1", [mutation])?;
                    }
                    let at = last.max(sync_id);
                    Self::set_meta(&tx, SYNC_ID, &at.to_string())?;
                    Applied::Updated {
                        sync_id: at,
                        settled: mutation,
                    }
                }
            },
            // The files of a drive are the watcher's (DEC-0117), not the entity cache's.
            ServerMessage::Files(_)
            | ServerMessage::FilesDelta(_)
            | ServerMessage::FilesPage(_)
            | ServerMessage::FileChunk(_) => Applied::Updated {
                sync_id: last.unwrap_or(0),
                settled: None,
            },
            ServerMessage::Refused { mutation, refusal } => {
                if let Some(mutation) = &mutation {
                    tx.execute("DELETE FROM pending WHERE mutation = ?1", [mutation])?;
                }
                Applied::Refused { mutation, refusal }
            }
        };
        tx.commit()?;
        Ok(applied)
    }

    /// Queues a write under the client's id `mutation` and returns the message to send. A
    /// write already queued under that id is not queued twice: the message carries the
    /// command first stored, which is what a resend must repeat, as the server answers a
    /// repeat with the original delta.
    pub fn mutate(&self, mutation: &str, command: Command) -> Result<ClientMessage, CacheError> {
        self.db.execute(
            "INSERT OR IGNORE INTO pending (mutation, command) VALUES (?1, ?2)",
            params![mutation, serde_json::to_string(&command)?],
        )?;
        let stored: String = self.db.query_row(
            "SELECT command FROM pending WHERE mutation = ?1",
            [mutation],
            |row| row.get(0),
        )?;
        Ok(ClientMessage::Mutate {
            mutation: mutation.to_owned(),
            command: serde_json::from_str(&stored)?,
        })
    }

    /// The writes the server has not answered, oldest first: what to send, in this
    /// order, when the connection returns.
    pub fn pending(&self) -> Result<Vec<Pending>, CacheError> {
        let mut statement = self
            .db
            .prepare("SELECT mutation, command FROM pending ORDER BY position")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (mutation, command) = row?;
            out.push(Pending {
                mutation,
                command: serde_json::from_str(&command)?,
            });
        }
        Ok(out)
    }

    /// The entity `id` as a reader sees it: the confirmed state with the pending writes
    /// replayed on top, through the model.
    pub fn read(&self, id: EntityId) -> Result<Option<Cached>, CacheError> {
        Ok(self.view()?.remove(&id.to_string()))
    }

    /// Every entity held, confirmed state with the pending writes replayed on top.
    pub fn entities(&self) -> Result<Vec<Cached>, CacheError> {
        Ok(self.view()?.into_values().collect())
    }

    fn view(&self) -> Result<BTreeMap<String, Cached>, CacheError> {
        let mut statement = self
            .db
            .prepare("SELECT id, sequence, entity FROM entities")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u64>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut view = BTreeMap::new();
        for row in rows {
            let (id, sequence, entity) = row?;
            view.insert(
                id,
                Cached {
                    versioned: Versioned {
                        sequence,
                        entity: serde_json::from_str(&entity)?,
                    },
                    pending: false,
                },
            );
        }
        for pending in self.pending()? {
            replay(&mut view, &pending.command);
        }
        Ok(view)
    }
}

fn store_all(db: &Connection, entities: &[Versioned]) -> Result<(), CacheError> {
    for versioned in entities {
        // Only what is newer than the cache's own copy, so a delta applied twice, or one
        // overtaken by a bootstrap, changes nothing.
        db.execute(
            "INSERT INTO entities (id, sequence, entity) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET sequence = excluded.sequence, entity = excluded.entity
             WHERE excluded.sequence > entities.sequence",
            params![
                versioned.entity.id().to_string(),
                versioned.sequence,
                serde_json::to_string(&versioned.entity)?
            ],
        )?;
    }
    Ok(())
}

/// Applies `command` to the view as the server will, as far as the client can know it:
/// an event on an entity read at the sequence the command names, and a creation under a
/// number already allocated. The rest (a creation that waits for its number, a group,
/// a drive) shows nothing until the server confirms it. A command the model refuses on
/// top of the confirmed state is left out: the server refuses it when it is sent.
fn replay(view: &mut BTreeMap<String, Cached>, command: &Command) {
    match command {
        Command::Append(append) => {
            let key = append.id.to_string();
            let Some(cached) = view.get(&key) else { return };
            if cached.versioned.sequence != append.sequence {
                return;
            }
            if let Ok(entity) = apply_event(&cached.versioned.entity, &append.event) {
                view.insert(
                    key,
                    Cached {
                        versioned: Versioned {
                            sequence: append.sequence.saturating_add(1),
                            entity,
                        },
                        pending: true,
                    },
                );
            }
        }
        Command::Create(create) if create.numbering == Numbering::Allocated => {
            let key = create.definition.id().to_string();
            if view.contains_key(&key) {
                return;
            }
            if let Ok(entity) = create_entity(&create.definition) {
                view.insert(
                    key,
                    Cached {
                        versioned: Versioned {
                            sequence: 1,
                            entity,
                        },
                        pending: true,
                    },
                );
            }
        }
        Command::Create(_)
        | Command::Group(_)
        | Command::Allocate(_)
        | Command::CreateWithDrive(_)
        | Command::Activate(_)
        | Command::CleanDrive(_)
        | Command::ChangeSettings(_) => {}
    }
}

/// Why a write has no local effect.
#[derive(Debug)]
struct NoEffect;

macro_rules! by_kind {
    ($macro:ident) => {
        $macro! {
            Mission: MissionSnapshot,
            Milestone: MilestoneSnapshot,
            Fix: FixSnapshot,
            Decision: Decision,
            Drive: Drive,
            Session: Session,
            Question: Question,
            Note: Note,
            Trap: Trap,
            Delivery: Delivery,
            Initiative: Initiative,
            Ticket: Ticket,
            Product: Product,
            Research: Research,
            Bench: Bench,
            Architecture: Architecture,
        }
    };
}

macro_rules! apply_fn {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        fn apply_event(current: &Entity, event: &Event) -> Result<Entity, NoEffect> {
            match (current, event) {
                $((Entity::$variant(current), Event::$variant(event)) => {
                    let next = current.apply(event).map_err(|_| NoEffect)?;
                    next.validate().map_err(|_| NoEffect)?;
                    Ok(Entity::$variant(next))
                })+
                $((Entity::$variant(_), _) => Err(NoEffect),)+
            }
        }
    };
}
by_kind!(apply_fn);

macro_rules! create_fn {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        fn create_entity(definition: &minifactory_protocol::Definition) -> Result<Entity, NoEffect> {
            match definition {
                $(minifactory_protocol::Definition::$variant(definition) => {
                    let record: RecordOf<$snapshot> = Record::Created(definition.clone());
                    if <$snapshot as Stored>::refused_by_append(&record).is_some() {
                        return Err(NoEffect);
                    }
                    let snapshot = <$snapshot as Stored>::create(definition.clone());
                    snapshot.validate().map_err(|_| NoEffect)?;
                    Ok(Entity::$variant(snapshot))
                })+
            }
        }
    };
}
by_kind!(create_fn);
