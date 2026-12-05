//! One writer per project (DEC-0104, DEC-0108): a dedicated OS thread owns the project's
//! only write connection and takes jobs from a bounded channel, one at a time, each in
//! one SQLite transaction, each answered on a oneshot. Async handlers never touch SQLite:
//! they send a job and wait. The order jobs are taken in is the order of `syncId`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_model::product::{Product, ProductDraft, ProductEvent};
use minifactory_model::{
    Board, Change, Decision, DecisionEvent, DecisionId, DriveEntry, DriveId, EntityId,
    MilestoneSnapshot, MissionEvent, ProductId, Role, SessionId, SettingsEvent, SettingsRefusal,
    Snapshot, Timestamp,
};
use minifactory_protocol::{
    Activate, Allocate, Allocated, Append, Bundle, ChangeSettings, CleanDrive, Command, Create,
    CreateWithDrive, Definition, Delta, EndSession, Entity, Event, GroupWrite, Kind, Numbering,
    Recorded, Refusal, SaveInfo, Saved, TokenKind, Versioned, Written,
};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use tokio::sync::{broadcast, mpsc, oneshot};

use crate::blobs::Blobs;
use crate::judge::{self, JudgeError};

/// The token id of the server's own writes: tokens minted for clients are `tok_...`.
pub const FLOW_TOKEN: &str = "server";

/// How many jobs wait for a project's writer before a sender waits too.
const QUEUE: usize = 256;

/// Who sent a request: the id of its token, kept with every event, and its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub token: String,
    pub kind: TokenKind,
}

impl Caller {
    pub fn new(token: impl Into<String>, kind: TokenKind) -> Self {
        Self {
            token: token.into(),
            kind,
        }
    }
}

/// A write on a project.
#[derive(Debug, Clone, PartialEq)]
pub enum Work {
    Command(Command),
    /// A command a client names with its own id, so sending it again writes nothing.
    Mutate {
        mutation: String,
        command: Command,
    },
    Save {
        drive: DriveId,
        actor: Role,
        bundle: Bundle,
        message: String,
        /// The save number the writer last restored (0: none). A drive that moved since
        /// is refused, since a drive has one writer at a time (DEC-0004).
        expected: Option<u64>,
    },
    Log {
        session: SessionId,
        actor: Role,
        bytes: Vec<u8>,
    },
    /// The end of a session and its log, kept together (DEC-0044). An empty log is none.
    EndSession {
        command: EndSession,
        log: Vec<u8>,
    },
}

/// What accepting a decision with a delta comes to.
enum Acceptance {
    /// The delta applied: the Product as it was read, with its sequence, and as it is now.
    Applied {
        before: Option<(u64, Product)>,
        product: Product,
        delta: Vec<ProductDraft>,
        decision: DecisionId,
    },
    /// An entry moved since the delta was written: the decision, back in draft.
    Stale { returned: Decision },
}

/// The one Product of a project.
fn product_id() -> ProductId {
    ProductId::new(1)
}

fn id_of_decision(entity: &Entity) -> Result<DecisionId, Refusal> {
    match entity {
        Entity::Decision(decision) => Ok(decision.id),
        other => Err(Refusal::internal(format!(
            "{} is not a decision",
            other.id()
        ))),
    }
}

/// What an accepted write did.
#[derive(Debug, Clone, PartialEq)]
pub enum Done {
    Written(Written),
    /// What an earlier send of the same mutation wrote: nothing was written now.
    Replayed(Written),
    Allocated(Allocated),
    Saved(Saved),
    /// The log's size after the append. A log takes no `syncId`: it is a stream kept
    /// beside its session, not a change of the project's state.
    Logged {
        bytes: u64,
    },
}

/// One accepted write, as the writer announces it once committed: who wrote it, under
/// which client mutation id, and what it changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Announced {
    pub token: String,
    pub mutation: Option<String>,
    pub delta: Delta,
}

/// The channel the writer announces on. A receiver that falls behind it is told so and
/// loses what it missed; the writer never waits for one.
pub type Announcer = broadcast::Sender<Arc<Announced>>;

fn announcement(caller: &Caller, mutation: Option<String>, done: &Done) -> Option<Announced> {
    let (sync_id, entities) = match done {
        Done::Written(written) => (written.sync_id, written.entities.clone()),
        // They take a `syncId` and change no entity: announced empty, so a client sees
        // every `syncId` in turn.
        Done::Allocated(allocated) => (allocated.sync_id, Vec::new()),
        Done::Saved(saved) => (saved.sync_id, Vec::new()),
        Done::Replayed(_) | Done::Logged { .. } => return None,
    };
    Some(Announced {
        token: caller.token.clone(),
        mutation,
        delta: Delta {
            sync_id,
            mutation: None,
            entities,
        },
    })
}

struct Job {
    caller: Caller,
    work: Work,
    reply: oneshot::Sender<Result<Done, Refusal>>,
}

/// The way to a project's writer thread. The thread ends once every handle is dropped.
#[derive(Clone)]
pub struct WriterHandle {
    sender: mpsc::Sender<Job>,
}

impl WriterHandle {
    /// Starts the writer thread of the database `connection` was opened on.
    pub(crate) fn spawn(
        name: &str,
        path: PathBuf,
        connection: Connection,
        blobs: Arc<dyn Blobs>,
        announcer: Announcer,
    ) -> std::io::Result<Self> {
        let (sender, mut receiver) = mpsc::channel::<Job>(QUEUE);
        std::thread::Builder::new()
            .name(format!("writer {name}"))
            .spawn(move || {
                let mut writer = Writer {
                    path,
                    connection,
                    blobs,
                };
                while let Some(job) = receiver.blocking_recv() {
                    let mutation = match &job.work {
                        Work::Mutate { mutation, .. } => Some(mutation.clone()),
                        Work::Command(_)
                        | Work::Save { .. }
                        | Work::Log { .. }
                        | Work::EndSession { .. } => None,
                    };
                    let answer = writer.run(&job.caller, job.work);
                    // Before the answer, so a client that hears its write was accepted
                    // finds the announcement already queued. No receiver is no error.
                    if let Ok(done) = &answer
                        && let Some(announced) = announcement(&job.caller, mutation, done)
                    {
                        announcer.send(Arc::new(announced)).ok();
                    }
                    // The caller may have gone, its connection cut: the write stands,
                    // and a client that sends it again is answered by the model.
                    job.reply.send(answer).ok();
                }
            })?;
        Ok(Self { sender })
    }

    pub async fn run(&self, caller: Caller, work: Work) -> Result<Done, Refusal> {
        let (reply, answer) = oneshot::channel();
        self.sender
            .send(Job {
                caller,
                work,
                reply,
            })
            .await
            .map_err(|_| Refusal::internal("the project's writer has stopped"))?;
        answer
            .await
            .map_err(|_| Refusal::internal("the project's writer stopped during the write"))?
    }
}

struct Writer {
    path: PathBuf,
    connection: Connection,
    blobs: Arc<dyn Blobs>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

fn refused(err: JudgeError) -> Refusal {
    Refusal::model(err.to_string())
}

/// The number of an identifier, as its text prints it.
pub(crate) fn number_of(id: EntityId) -> u32 {
    id.to_string()
        .rsplit('-')
        .next()
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0)
}

/// The identifier of number `number` of `kind`.
pub(crate) fn id_of(kind: Kind, number: u32) -> Result<EntityId, Refusal> {
    format!("{}-{number:04}", kind.entity_kind().prefix())
        .parse()
        .map_err(|err: minifactory_model::IdError| Refusal::internal(err.to_string()))
}

/// The human gate (DEC-0010, DEC-0104): a record whose actor is the human needs a token
/// that may act as the human, whatever path writes it.
fn gate(caller: &Caller, actor: Role) -> Result<(), Refusal> {
    if actor.is_human() && !caller.kind.may_act_as_human() {
        return Err(Refusal::forbidden(format!(
            "a {} token cannot write as the human (DEC-0010)",
            caller.kind.as_str()
        )));
    }
    Ok(())
}

impl Writer {
    fn run(&mut self, caller: &Caller, work: Work) -> Result<Done, Refusal> {
        let path = self.path.clone();
        let internal =
            move |err: rusqlite::Error| Refusal::internal(format!("{}: {err}", path.display()));
        let blobs = Arc::clone(&self.blobs);
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(&internal)?;
        let written = State {
            tx,
            blobs,
            caller,
            cleared: std::cell::RefCell::new(Vec::new()),
        };
        let (done, save) = match work {
            Work::Command(Command::Create(create)) => (written.create(create)?, None),
            Work::Command(Command::Append(append)) => (written.append(append)?, None),
            Work::Command(Command::Group(group)) => (written.group(group)?, None),
            Work::Command(Command::Allocate(allocate)) => (written.allocate(allocate)?, None),
            Work::Command(Command::CreateWithDrive(create)) => {
                (written.create_with_drive(create)?, None)
            }
            Work::Command(Command::Activate(activate)) => (written.activate(activate)?, None),
            Work::Command(Command::ChangeSettings(change)) => {
                (written.change_settings(change)?, None)
            }
            Work::Command(Command::CleanDrive(clean)) => (written.clean_drive(clean)?, None),
            Work::EndSession { command, log } => (written.end_session(command, &log)?, None),
            Work::Mutate { mutation, command } => (written.mutate(&mutation, command)?, None),
            Work::Save {
                drive,
                actor,
                bundle,
                message,
                expected,
            } => written.save(drive, actor, &bundle, &message, expected)?,
            Work::Log {
                session,
                actor,
                bytes,
            } => (written.log(session, actor, &bytes)?, None),
        };
        let State {
            tx, blobs, cleared, ..
        } = written;
        if let Err(err) = tx.commit() {
            // The files of a save the database does not record are taken back, so no
            // reader finds them.
            if let Some((drive, save)) = save {
                blobs.remove_save(drive, save).ok();
            }
            return Err(internal(err));
        }
        // The files of a cleaned drive go only once its rows are gone for good.
        for (drive, save) in cleared.into_inner() {
            blobs.remove_save(drive, save).ok();
        }
        Ok(done)
    }
}

/// One job's transaction: dropped without a commit, it writes nothing.
struct State<'a> {
    tx: Transaction<'a>,
    blobs: Arc<dyn Blobs>,
    caller: &'a Caller,
    /// The saves a clean deleted, whose files are removed after the commit.
    cleared: std::cell::RefCell<Vec<(DriveId, u64)>>,
}

fn sql(err: rusqlite::Error) -> Refusal {
    Refusal::internal(err.to_string())
}

fn json<T: serde::Serialize>(value: &T) -> Result<String, Refusal> {
    serde_json::to_string(value).map_err(|err| Refusal::internal(err.to_string()))
}

impl State<'_> {
    fn next_sync_id(&self) -> Result<u64, Refusal> {
        self.tx
            .prepare_cached("UPDATE sync SET last = last + 1 WHERE one = 1 RETURNING last")
            .and_then(|mut statement| statement.query_row([], |row| row.get(0)))
            .map_err(sql)
    }

    fn counter(&self, kind: Kind) -> Result<Option<u32>, Refusal> {
        self.tx
            .prepare_cached("SELECT last FROM counters WHERE kind = ?1")
            .and_then(|mut statement| {
                statement
                    .query_row([kind.entity_kind().prefix()], |row| row.get(0))
                    .optional()
            })
            .map_err(sql)
    }

    fn set_counter(&self, kind: Kind, last: u32) -> Result<(), Refusal> {
        self.tx
            .prepare_cached(
                "INSERT INTO counters (kind, last) VALUES (?1, ?2)
                 ON CONFLICT (kind) DO UPDATE SET last = excluded.last",
            )
            .and_then(|mut statement| statement.execute(params![kind.entity_kind().prefix(), last]))
            .map(|_| ())
            .map_err(sql)
    }

    /// The next number of `kind`, recorded as handed out.
    fn take_number(&self, kind: Kind) -> Result<u32, Refusal> {
        let next = self
            .counter(kind)?
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| {
                Refusal::model(format!(
                    "no {} identifier is left",
                    kind.entity_kind().as_str()
                ))
            })?;
        self.set_counter(kind, next)?;
        Ok(next)
    }

    /// Refuses the creation of `id` unless its kind's counter handed it out, as the git
    /// store does: otherwise a later allocation would hand out a number in use.
    fn check_allocated(&self, id: EntityId) -> Result<(), Refusal> {
        let last = self.counter(Kind::of(id.kind()))?;
        if last.is_some_and(|last| number_of(id) <= last) {
            Ok(())
        } else {
            Err(Refusal::model(format!(
                "{id} was never allocated: its counter's last is {}",
                last.map_or_else(
                    || "nothing".to_owned(),
                    |last| id_of(Kind::of(id.kind()), last)
                        .map_or_else(|_| last.to_string(), |id| id.to_string())
                )
            )))
        }
    }

    fn load(&self, id: EntityId) -> Result<Option<(u64, Entity)>, Refusal> {
        let row: Option<(u64, String)> = self
            .tx
            .prepare_cached("SELECT sequence, snapshot FROM entities WHERE id = ?1")
            .and_then(|mut statement| {
                statement
                    .query_row([id.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
                    .optional()
            })
            .map_err(sql)?;
        row.map(|(sequence, snapshot)| {
            serde_json::from_str(&snapshot)
                .map(|entity| (sequence, entity))
                .map_err(|err| Refusal::internal(format!("{id}: {err}")))
        })
        .transpose()
    }

    fn sequence(&self, id: EntityId) -> Result<u64, Refusal> {
        Ok(self.load(id)?.map_or(0, |(sequence, _)| sequence))
    }

    /// Writes one record and the snapshot after it.
    fn put(
        &self,
        sync_id: u64,
        sequence: u64,
        entity: &Entity,
        record: &Recorded,
        actor: Role,
        time: u64,
    ) -> Result<(), Refusal> {
        let id = entity.id();
        // A board reads its fix items by their mission: no other kind is on a board
        // without its mission listing it.
        let mission = if let Entity::Fix(fix) = entity {
            Some(fix.item.mission.to_string())
        } else {
            None
        };
        self.tx
            .prepare_cached(
                "INSERT INTO entities (id, kind, number, sequence, mission, snapshot)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (id) DO UPDATE SET sequence = excluded.sequence,
                     mission = excluded.mission, snapshot = excluded.snapshot",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    id.to_string(),
                    id.kind().prefix(),
                    number_of(id),
                    sequence,
                    mission,
                    json(entity).map_err(|err| rusqlite::Error::ToSqlConversionFailure(
                        err.to_string().into()
                    ))?,
                ])
            })
            .map_err(sql)?;
        self.tx
            .prepare_cached(
                "INSERT INTO events (sync_id, id, sequence, record, actor, token, time)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    sync_id,
                    id.to_string(),
                    sequence,
                    json(record).map_err(|err| rusqlite::Error::ToSqlConversionFailure(
                        err.to_string().into()
                    ))?,
                    actor.to_string(),
                    self.caller.token,
                    time,
                ])
            })
            .map(|_| ())
            .map_err(sql)
    }

    /// The definition a creation writes, under its number, and the snapshot it makes.
    fn made(
        &self,
        definition: Definition,
        numbering: Numbering,
        actor: Role,
    ) -> Result<(Definition, Entity), Refusal> {
        let kind = definition.kind();
        let definition = match numbering {
            Numbering::Next => {
                let number = self.take_number(kind)?;
                judge::numbered(definition, number)
            }
            Numbering::Allocated => {
                self.check_allocated(definition.id())?;
                definition
            }
        };
        let id = definition.id();
        if self.load(id)?.is_some() {
            return Err(Refusal::model(format!("{id} already exists")));
        }
        let entity = judge::create(&definition, actor).map_err(refused)?;
        Ok((definition, entity))
    }

    fn create(&self, create: Create) -> Result<Done, Refusal> {
        gate(self.caller, create.actor)?;
        let (definition, entity) = self.made(create.definition, create.numbering, create.actor)?;
        let sync_id = self.next_sync_id()?;
        self.put(
            sync_id,
            1,
            &entity,
            &Recorded::Created(definition),
            create.actor,
            now(),
        )?;
        Ok(Done::Written(Written {
            sync_id,
            entities: vec![Versioned {
                sequence: 1,
                entity,
            }],
        }))
    }

    /// Writes the creations in `made`, in order, under one `syncId`.
    fn put_created(
        &self,
        made: Vec<(Definition, Entity)>,
        actor: Role,
        sync_id: u64,
    ) -> Result<Vec<Versioned>, Refusal> {
        let time = now();
        let mut written = Vec::new();
        for (definition, entity) in made {
            self.put(
                sync_id,
                1,
                &entity,
                &Recorded::Created(definition),
                actor,
                time,
            )?;
            written.push(Versioned {
                sequence: 1,
                entity,
            });
        }
        Ok(written)
    }

    fn create_with_drive(&self, create: CreateWithDrive) -> Result<Done, Refusal> {
        gate(self.caller, create.actor)?;
        judge::owned_drive(&create.definition, &create.drive).map_err(refused)?;
        let owner = self.made(create.definition, Numbering::Allocated, create.actor)?;
        let drive = self.made(
            Definition::Drive(create.drive),
            Numbering::Allocated,
            create.actor,
        )?;
        let sync_id = self.next_sync_id()?;
        let entities = self.put_created(vec![owner, drive], create.actor, sync_id)?;
        Ok(Done::Written(Written { sync_id, entities }))
    }

    fn activate(&self, activate: Activate) -> Result<Done, Refusal> {
        gate(self.caller, activate.actor)?;
        if let Some(drive) = &activate.drive {
            judge::initiative_drive(activate.id, drive).map_err(refused)?;
        }
        let id = EntityId::Initiative(activate.id);
        let (sequence, current) = self
            .load(id)?
            .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
        if sequence != activate.sequence {
            return Err(Refusal::Moved {
                id,
                expected: activate.sequence,
                current: sequence,
            });
        }
        let event = Event::Initiative(minifactory_model::InitiativeEvent::Activated {
            initiative: activate.id,
        });
        let activated = judge::append(&current, &event, activate.actor).map_err(refused)?;
        let drive = activate
            .drive
            .map(|drive| {
                self.made(
                    Definition::Drive(drive),
                    Numbering::Allocated,
                    activate.actor,
                )
            })
            .transpose()?;
        let sync_id = self.next_sync_id()?;
        let time = now();
        let sequence = sequence.saturating_add(1);
        self.put(
            sync_id,
            sequence,
            &activated,
            &Recorded::Event(event),
            activate.actor,
            time,
        )?;
        let mut entities = vec![Versioned {
            sequence,
            entity: activated,
        }];
        if let Some(drive) = drive {
            entities.extend(self.put_created(vec![drive], activate.actor, sync_id)?);
        }
        Ok(Done::Written(Written { sync_id, entities }))
    }

    /// Every mission of the project, as the drives name them.
    fn missions(&self) -> Result<Vec<minifactory_model::MissionSnapshot>, Refusal> {
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT snapshot FROM entities WHERE id LIKE 'MIS-%'")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<Vec<String>, _>>()
            })
            .map_err(sql)?;
        rows.iter()
            .map(|snapshot| match serde_json::from_str(snapshot) {
                Ok(Entity::Mission(mission)) => Ok(mission),
                Ok(_) | Err(_) => Err(Refusal::internal("a mission cannot be read".to_owned())),
            })
            .collect()
    }

    /// Cleans a drive the rules of DEC-0014 let a human clean: the checks the git store
    /// ran, against the missions, the initiative or the session the drive names.
    fn clean_drive(&self, clean: CleanDrive) -> Result<Done, Refusal> {
        use minifactory_model::drive::BoundState;
        gate(self.caller, clean.actor)?;
        let id = EntityId::Drive(clean.id);
        let (sequence, current) = self
            .load(id)?
            .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
        if sequence != clean.sequence {
            return Err(Refusal::Moved {
                id,
                expected: clean.sequence,
                current: sequence,
            });
        }
        let Entity::Drive(drive) = &current else {
            return Err(Refusal::model(format!("{id}: only a drive is cleaned")));
        };
        let missions = self.missions()?;
        let bound = match (drive.scope, drive.initiative, drive.session) {
            (minifactory_model::Scope::Initiative, Some(initiative), _) => {
                match self.load(EntityId::Initiative(initiative))? {
                    Some((_, Entity::Initiative(entry))) => BoundState::Initiative(entry.status),
                    Some(_) | None => BoundState::None,
                }
            }
            (minifactory_model::Scope::Session, _, Some(session)) => {
                match self.load(EntityId::Session(session))? {
                    Some((_, Entity::Session(entry))) => {
                        // The steward's session names no mission: its drive reads as bound to nothing.
                        match entry.mission.and_then(|mission| {
                            missions.iter().find(|found| found.mission.id == mission)
                        }) {
                            Some(found) => BoundState::Session(found.mission.id, found.state),
                            None => BoundState::None,
                        }
                    }
                    Some(_) | None => {
                        return Err(Refusal::model(
                            minifactory_model::drive::CleanRefusal::NoSession { drive: clean.id }
                                .to_string(),
                        ));
                    }
                }
            }
            _ => BoundState::None,
        };
        let owners: Vec<_> = missions
            .iter()
            .filter(|found| {
                found.mission.drive == Some(clean.id) || found.mission.drives.contains(&clean.id)
            })
            .map(|found| (found.mission.id, found.state))
            .collect();
        drive
            .may_clean(&owners, bound)
            .map_err(|err| Refusal::model(err.to_string()))?;
        let cleaned = judge::cleaned(&current, clean.at, clean.actor).map_err(refused)?;
        let sync_id = self.next_sync_id()?;
        let time = now();
        let sequence = sequence.saturating_add(1);
        self.put(
            sync_id,
            sequence,
            &cleaned,
            &Recorded::Event(Event::Drive(minifactory_model::DriveEvent::Cleaned {
                at: clean.at,
            })),
            clean.actor,
            time,
        )?;
        // A cleaned drive keeps no save: the rows go with the transaction, the files
        // go after the commit, so a failed commit loses nothing.
        let kept: Vec<u64> = {
            let mut statement = self
                .tx
                .prepare_cached("SELECT save FROM saves WHERE drive = ?1")
                .map_err(sql)?;
            let rows = statement
                .query_map([clean.id.to_string()], |row| row.get(0))
                .map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        self.tx
            .execute("DELETE FROM saves WHERE drive = ?1", [clean.id.to_string()])
            .map_err(sql)?;
        self.cleared
            .borrow_mut()
            .extend(kept.into_iter().map(|save| (clean.id, save)));
        Ok(Done::Written(Written {
            sync_id,
            entities: vec![Versioned {
                sequence,
                entity: cleaned,
            }],
        }))
    }

    fn end_session(&self, end: EndSession, log: &[u8]) -> Result<Done, Refusal> {
        gate(self.caller, end.actor)?;
        gate(self.caller, end.log_actor)?;
        let id = EntityId::Session(end.id);
        if !matches!(end.event, minifactory_model::SessionEvent::Ended { .. }) {
            return Err(Refusal::model(format!(
                "{id}: only the end of a session is written with its log"
            )));
        }
        let (sequence, current) = self
            .load(id)?
            .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
        if sequence != end.sequence {
            return Err(Refusal::Moved {
                id,
                expected: end.sequence,
                current: sequence,
            });
        }
        let event = Event::Session(end.event);
        let entity = judge::append(&current, &event, end.actor).map_err(refused)?;
        let sync_id = self.next_sync_id()?;
        let sequence = sequence.saturating_add(1);
        self.put(
            sync_id,
            sequence,
            &entity,
            &Recorded::Event(event),
            end.actor,
            now(),
        )?;
        // Last, so a refusal above leaves no log; a commit that fails after it leaves a
        // log the next end of this session appends to.
        if !log.is_empty() {
            self.blobs
                .append_log(end.id, log)
                .map_err(|err| Refusal::internal(err.to_string()))?;
        }
        Ok(Done::Written(Written {
            sync_id,
            entities: vec![Versioned { sequence, entity }],
        }))
    }

    fn append(&self, append: Append) -> Result<Done, Refusal> {
        gate(self.caller, append.actor)?;
        let id = append.id;
        let (sequence, current) = self
            .load(id)?
            .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
        if sequence != append.sequence {
            return Err(Refusal::Moved {
                id,
                expected: append.sequence,
                current: sequence,
            });
        }
        let entity = judge::append(&current, &append.event, append.actor).map_err(refused)?;
        // Accepting a decision that carries a delta applies it to the Product in this
        // write; a delta written on a version that moved since sends the decision back to
        // draft instead (DEC-0068).
        let applied = match (&current, &append.event) {
            (Entity::Decision(decision), Event::Decision(DecisionEvent::Accepted { .. }))
                if !decision.delta.is_empty() =>
            {
                Some(self.acceptance(decision)?)
            }
            _ => None,
        };
        let (entity, event) = match &applied {
            Some(Acceptance::Stale { returned, .. }) => (
                Entity::Decision(returned.clone()),
                Event::Decision(DecisionEvent::Returned {
                    decision: id_of_decision(&current)?,
                    reason: returned.returned.clone().unwrap_or_default(),
                }),
            ),
            Some(Acceptance::Applied { .. }) | None => (entity, append.event.clone()),
        };
        // Accepting a plan decision moves the record it authorizes, judged before
        // anything is written so that a record that cannot move refuses the whole write.
        let planned = match (&current, &applied) {
            (Entity::Decision(decision), Some(Acceptance::Applied { .. }) | None) => {
                judge::plan_move(decision, &event)
                    .map(|(record, event)| self.planned(record, event, append.actor))
                    .transpose()?
            }
            _ => None,
        };
        let sync_id = self.next_sync_id()?;
        let sequence = sequence.saturating_add(1);
        let time = now();
        self.put(
            sync_id,
            sequence,
            &entity,
            &Recorded::Event(event),
            append.actor,
            time,
        )?;
        let mut entities = vec![Versioned { sequence, entity }];
        if let Some(Acceptance::Applied {
            before,
            product,
            delta,
            decision,
        }) = applied
        {
            let first = before.is_none();
            let mut next = before.map_or(0, |(sequence, _)| sequence);
            if first {
                next = next.saturating_add(1);
                self.put(
                    sync_id,
                    next,
                    &Entity::Product(Product::empty(product_id())),
                    &Recorded::Created(Definition::Product(Product::empty(product_id()))),
                    append.actor,
                    time,
                )?;
            }
            next = next.saturating_add(1);
            let entity = Entity::Product(product);
            self.put(
                sync_id,
                next,
                &entity,
                &Recorded::Event(Event::Product(ProductEvent::Applied { decision, delta })),
                append.actor,
                time,
            )?;
            entities.push(Versioned {
                sequence: next,
                entity,
            });
        }
        if let Some((_, event, moved, before)) = planned {
            let sequence = before.saturating_add(1);
            self.put(
                sync_id,
                sequence,
                &moved,
                &Recorded::Event(event),
                append.actor,
                time,
            )?;
            entities.push(Versioned {
                sequence,
                entity: moved,
            });
        }
        Ok(Done::Written(Written { sync_id, entities }))
    }

    /// What accepting `decision` does to the Product: its delta applied on what the
    /// Product holds now, or the decision sent back to draft because an entry moved.
    fn acceptance(&self, decision: &Decision) -> Result<Acceptance, Refusal> {
        let before = match self.load(EntityId::Product(product_id()))? {
            Some((sequence, Entity::Product(product))) => Some((sequence, product)),
            Some((_, other)) => {
                return Err(Refusal::internal(format!(
                    "{} holds a {:?}",
                    EntityId::Product(product_id()),
                    other.kind()
                )));
            }
            None => None,
        };
        let current = before.as_ref().map_or_else(
            || Product::empty(product_id()),
            |(_, product)| product.clone(),
        );
        match current.applying(decision.id, &decision.delta) {
            Ok(product) => Ok(Acceptance::Applied {
                before,
                product,
                delta: decision.delta.clone(),
                decision: decision.id,
            }),
            Err(err) if err.is_stale() => {
                let returned = decision
                    .apply(&DecisionEvent::Returned {
                        decision: decision.id,
                        reason: err.to_string(),
                    })
                    .map_err(|refusal| Refusal::model(refusal.to_string()))?;
                Ok(Acceptance::Stale { returned })
            }
            Err(err) => Err(Refusal::model(format!("{}: {err}", decision.id))),
        }
    }

    /// The record a plan decision authorizes after `event`, with the sequence it was read
    /// at, or why it cannot move.
    fn planned(
        &self,
        record: EntityId,
        event: Event,
        actor: Role,
    ) -> Result<(EntityId, Event, Entity, u64), Refusal> {
        let (sequence, current) = self.load(record)?.ok_or_else(|| {
            Refusal::model(format!(
                "the plan authorizes {record}, which does not exist"
            ))
        })?;
        let moved = judge::append(&current, &event, actor).map_err(refused)?;
        Ok((record, event, moved, sequence))
    }

    /// The board of `mission`, read in this transaction: the mission, the milestones its
    /// plan lists, and every fix item whose mission it is, as the git store reads it.
    fn board(&self, mission: minifactory_model::MissionId) -> Result<Board, Refusal> {
        let id = EntityId::Mission(mission);
        let Some((_, Entity::Mission(snapshot))) = self.load(id)? else {
            return Err(Refusal::not_found(format!("{id} does not exist")));
        };
        let mut milestones: Vec<MilestoneSnapshot> = Vec::new();
        for milestone in &snapshot.mission.milestones {
            // A listed milestone that does not exist is left out, so the plan check
            // names it.
            if let Some((_, Entity::Milestone(found))) =
                self.load(EntityId::Milestone(*milestone))?
            {
                milestones.push(found);
            }
        }
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT snapshot FROM entities WHERE mission = ?1 ORDER BY number")
            .and_then(|mut statement| {
                statement
                    .query_map([mission.to_string()], |row| row.get(0))?
                    .collect()
            })
            .map_err(sql)?;
        let mut fixes = Vec::new();
        for row in rows {
            match serde_json::from_str::<Entity>(&row) {
                Ok(Entity::Fix(fix)) => fixes.push(fix),
                Ok(other) => {
                    return Err(Refusal::internal(format!(
                        "{} is listed as a fix item of {mission}",
                        other.id()
                    )));
                }
                Err(err) => return Err(Refusal::internal(format!("{mission}: {err}"))),
            }
        }
        Board::from_snapshots(snapshot, milestones, fixes)
            .map_err(|err| Refusal::model(err.to_string()))
    }

    fn group(&self, group: GroupWrite) -> Result<Done, Refusal> {
        gate(self.caller, group.actor)?;
        let board = self.board(group.mission)?;
        for version in &group.read {
            let current = self.sequence(version.id)?;
            if current != version.sequence {
                return Err(Refusal::Moved {
                    id: version.id,
                    expected: version.sequence,
                    current,
                });
            }
        }
        // The host's side of the flow is the server's own: a minted token is `tok_...`, so
        // no client can carry the server's id, and a coder cannot skip the checks.
        if self.caller.token != FLOW_TOKEN {
            for change in group.changes.changes() {
                if let Change::Mission(
                    MissionEvent::ChangeOpened { .. }
                    | MissionEvent::ChecksRecorded { .. }
                    | MissionEvent::ChecksPassed { .. }
                    | MissionEvent::HumanRequested { .. },
                ) = change
                {
                    return Err(Refusal::forbidden(
                        "a change is opened and its checks read by the server alone (DEC-0064)",
                    ));
                }
            }
        }
        let records = judge::group(&board, &group.changes, group.actor).map_err(refused)?;
        // After the model, as the git store checks them, so its refusal is the one given.
        for change in group.changes.changes() {
            if let Change::NewFix(item) = change {
                let id = EntityId::Fix(item.id);
                self.check_allocated(id)?;
                if self.load(id)?.is_some() {
                    return Err(Refusal::model(format!("{id} already exists")));
                }
            }
        }
        let sync_id = self.next_sync_id()?;
        let time = now();
        let mut latest: BTreeMap<EntityId, Versioned> = BTreeMap::new();
        let mut order = Vec::new();
        for written in records {
            let sequence = match latest.get(&written.id) {
                Some(versioned) => versioned.sequence,
                None => self.sequence(written.id)?,
            }
            .saturating_add(1);
            self.put(
                sync_id,
                sequence,
                &written.entity,
                &written.record,
                group.actor,
                time,
            )?;
            if !order.contains(&written.id) {
                order.push(written.id);
            }
            latest.insert(
                written.id,
                Versioned {
                    sequence,
                    entity: written.entity,
                },
            );
        }
        let entities = order
            .into_iter()
            .filter_map(|id| latest.remove(&id))
            .collect();
        Ok(Done::Written(Written { sync_id, entities }))
    }

    /// A command under the client's own id: the answer of an earlier send of it if there
    /// is one, else the command written and its answer kept under the id.
    fn mutate(&self, mutation: &str, command: Command) -> Result<Done, Refusal> {
        let earlier: Option<String> = self
            .tx
            .prepare_cached("SELECT written FROM mutations WHERE token = ?1 AND mutation = ?2")
            .and_then(|mut statement| {
                statement
                    .query_row(params![self.caller.token, mutation], |row| row.get(0))
                    .optional()
            })
            .map_err(sql)?;
        if let Some(earlier) = earlier {
            return serde_json::from_str(&earlier)
                .map(Done::Replayed)
                .map_err(|err| Refusal::internal(format!("mutation {mutation}: {err}")));
        }
        let done = match command {
            Command::Create(create) => self.create(create)?,
            Command::Append(append) => self.append(append)?,
            Command::Group(group) => self.group(group)?,
            Command::CreateWithDrive(create) => self.create_with_drive(create)?,
            Command::Activate(activate) => self.activate(activate)?,
            Command::ChangeSettings(change) => self.change_settings(change)?,
            Command::CleanDrive(clean) => self.clean_drive(clean)?,
            Command::Allocate(_) => {
                return Err(Refusal::bad_request(
                    "an allocation is not a mutation: send it over HTTP",
                ));
            }
        };
        if let Done::Written(written) = &done {
            self.tx
                .prepare_cached(
                    "INSERT INTO mutations (token, mutation, written) VALUES (?1, ?2, ?3)",
                )
                .and_then(|mut statement| {
                    statement.execute(params![
                        self.caller.token,
                        mutation,
                        json(written).map_err(|err| rusqlite::Error::ToSqlConversionFailure(
                            err.to_string().into()
                        ))?
                    ])
                })
                .map_err(sql)?;
        }
        Ok(done)
    }

    /// One change of the factory's Settings (DEC-0074): judged by the model against the
    /// settings the earlier changes make, then kept as the next row. It changes no entity,
    /// so it is announced empty, as an allocation is.
    fn change_settings(&self, change: ChangeSettings) -> Result<Done, Refusal> {
        gate(self.caller, change.actor)?;
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        let current = judge::fold_settings(&rows)?;
        let time = now();
        let event = SettingsEvent::Changed {
            by: change.actor,
            at: Timestamp::from_unix_seconds(time),
            setting: change.setting,
        };
        current.apply(&event).map_err(|err| match err {
            SettingsRefusal::NotHuman { .. } => Refusal::forbidden(err.to_string()),
            SettingsRefusal::FixedGate { .. } | SettingsRefusal::OutOfRange { .. } => {
                Refusal::model(err.to_string())
            }
        })?;
        let sync_id = self.next_sync_id()?;
        let text = json(&event)?;
        let sequence = u64::try_from(rows.len())
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        self.tx
            .prepare_cached(
                "INSERT INTO settings_events (sequence, sync_id, event, actor, token, time)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    sequence,
                    sync_id,
                    text,
                    change.actor.as_str(),
                    self.caller.token,
                    time
                ])
            })
            .map_err(sql)?;
        Ok(Done::Written(Written {
            sync_id,
            entities: Vec::new(),
        }))
    }

    fn allocate(&self, allocate: Allocate) -> Result<Done, Refusal> {
        let number = self.take_number(allocate.kind)?;
        let id = id_of(allocate.kind, number)?;
        let sync_id = self.next_sync_id()?;
        Ok(Done::Allocated(Allocated { sync_id, id }))
    }

    /// A drive save: judged against its drive (who may save it, its layout, its caps of
    /// DEC-0018) before any file is written, then written whole under its number.
    fn save(
        &self,
        drive: DriveId,
        actor: Role,
        bundle: &Bundle,
        message: &str,
        expected: Option<u64>,
    ) -> Result<(Done, Option<(DriveId, u64)>), Refusal> {
        gate(self.caller, actor)?;
        let id = EntityId::Drive(drive);
        let Some((_, Entity::Drive(found))) = self.load(id)? else {
            return Err(Refusal::not_found(format!("{id} does not exist")));
        };
        if found.cleaned.is_some() {
            return Err(Refusal::model(format!(
                "{drive} is cleaned: nothing is saved to it"
            )));
        }
        if !found.may_save(actor) {
            return Err(Refusal::forbidden(format!(
                "{actor} may not save {drive}: only its writers and the human save it"
            )));
        }
        let entries: Vec<DriveEntry> = bundle
            .files
            .iter()
            .map(|file| DriveEntry::file(file.path.clone(), &file.bytes))
            .collect();
        let issues = found.content_issues(&entries);
        if !issues.is_empty() {
            let shown: Vec<String> = issues.iter().map(ToString::to_string).collect();
            return Err(Refusal::model(format!("{drive}: {}", shown.join("; "))));
        }
        let save: u64 = self
            .tx
            .prepare_cached("SELECT COALESCE(MAX(save), 0) + 1 FROM saves WHERE drive = ?1")
            .and_then(|mut statement| statement.query_row([drive.to_string()], |row| row.get(0)))
            .map_err(sql)?;
        if let Some(expected) = expected
            && expected.saturating_add(1) != save
        {
            return Err(Refusal::Moved {
                id,
                expected,
                current: save.saturating_sub(1),
            });
        }
        let files = u64::try_from(entries.len()).unwrap_or(u64::MAX);
        let bytes = entries
            .iter()
            .fold(0_u64, |total, entry| total.saturating_add(entry.size));
        let sync_id = self.next_sync_id()?;
        let time = now();
        self.tx
            .prepare_cached(
                "INSERT INTO saves (drive, save, files, bytes, actor, token, time, sync_id, message)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    drive.to_string(),
                    save,
                    files,
                    bytes,
                    actor.to_string(),
                    self.caller.token,
                    time,
                    sync_id,
                    message
                ])
            })
            .map_err(sql)?;
        self.blobs
            .write_save(drive, save, bundle)
            .map_err(|err| Refusal::internal(err.to_string()))?;
        Ok((
            Done::Saved(Saved {
                sync_id,
                save: SaveInfo {
                    save,
                    files,
                    bytes,
                    actor,
                    time,
                    message: message.to_owned(),
                },
            }),
            Some((drive, save)),
        ))
    }

    fn log(&self, session: SessionId, actor: Role, bytes: &[u8]) -> Result<Done, Refusal> {
        gate(self.caller, actor)?;
        let id = EntityId::Session(session);
        let Some((_, Entity::Session(_))) = self.load(id)? else {
            return Err(Refusal::not_found(format!("{id} does not exist")));
        };
        let size = self
            .blobs
            .append_log(session, bytes)
            .map_err(|err| Refusal::internal(err.to_string()))?;
        Ok(Done::Logged { bytes: size })
    }
}
