//! One writer per project (DEC-0104, DEC-0108): a dedicated OS thread owns the project's
//! only write connection and takes jobs from a bounded channel, one at a time, each in
//! one SQLite transaction, each answered on a oneshot. Async handlers never touch SQLite:
//! they send a job and wait. The order jobs are taken in is the order of `syncId`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_model::architecture::{Architecture, ArchitectureDraft, ArchitectureEvent};
use minifactory_model::product::{Product, ProductDraft, ProductEvent};
use minifactory_model::{
    ArchitectureId, Authorizes, Board, Change, Decision, DecisionEvent, DecisionId, DriveEntry,
    DriveId, EntityId, Gate, MilestoneSnapshot, MissionEvent, Passage, PitchEvent, ProductId, Role,
    SessionId, Settings, SettingsEvent, SettingsRefusal, Snapshot, TicketEvent, TicketId,
    TicketStatus, TicketType, Timestamp,
};
use minifactory_protocol::{
    Activate, Allocate, Allocated, Append, Bundle, ChangeSettings, Claim, CleanDrive, Command,
    Create, CreateWithDrive, Definition, Delta, EndSession, Entity, Event, ExportManifest,
    ExportedEvent, ExportedFile, ExportedSave, ExportedSetting, FilesBatch, FilesDelta,
    FilesRestore, Finish, GroupWrite, Job, JobScope, Kind, Lease, Numbering, Recorded, Refusal,
    Release, Released, SaveInfo, Saved, TokenKind, Usage, Versioned, Written,
};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use tokio::sync::{broadcast, mpsc, oneshot};

use crate::blobs::Blobs;
use crate::db;
use crate::judge::{self, JudgeError};

mod files;
mod jobs;
mod pitch;

pub use files::FilesDone;

/// The token id of the server's own writes: tokens minted for clients are `tok_...`.
pub const FLOW_TOKEN: &str = "server";

/// How many jobs wait for a project's writer before a sender waits too.
const QUEUE: usize = 256;

/// Who sent a request: the id of its token, kept with every event, and its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub token: String,
    pub kind: TokenKind,
    /// What a job token is scoped to; none for any other kind.
    pub scope: Option<JobScope>,
}

impl Caller {
    pub fn new(token: impl Into<String>, kind: TokenKind) -> Self {
        Self {
            token: token.into(),
            kind,
            scope: None,
        }
    }

    /// The caller of a job token: it writes for `scope` and nothing else (DEC-0102).
    pub fn job(token: impl Into<String>, scope: JobScope) -> Self {
        Self {
            token: token.into(),
            kind: TokenKind::Job,
            scope: Some(scope),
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
    /// File-level changes to a drive, each judged and merged on its own (DEC-0117).
    Files(FilesBatch),
    /// A save of the files the drive holds now, as a named snapshot (DEC-0117).
    SaveFiles {
        drive: DriveId,
        actor: Role,
        message: String,
    },
    /// A drive brought back to one of its saves, as ordinary file changes.
    RestoreFiles(FilesRestore),
    /// The end of a session and its log, kept together (DEC-0044). An empty log is none.
    EndSession {
        command: EndSession,
        log: Vec<u8>,
    },
    /// A step of an import (DEC-0109): the only writes a project that is `importing`
    /// accepts, and accepted only from an owner token.
    Import(Import),
    /// A runner asks for a job. `at` is the clock's time in seconds, taken by the caller
    /// so that a test can control it.
    Claim {
        claim: Claim,
        at: u64,
    },
    /// A job token renews its lease and reports what the session used so far.
    Heartbeat {
        job: u64,
        usage: Usage,
        at: u64,
    },
    /// A job token ends its job, with its session and log, in one write.
    Finish {
        job: u64,
        finish: Finish,
        log: Vec<u8>,
        at: u64,
    },
    /// A job token gives its lease back, as a runner does when it stops.
    GiveBack {
        job: u64,
        at: u64,
    },
    /// The server puts back the jobs whose lease ended by `at`.
    Expire {
        at: u64,
    },
    /// The human releases held jobs and asks where they wait.
    Release(Release),
}

/// The steps of an import, in the order the importer takes them.
#[derive(Debug, Clone, PartialEq)]
pub enum Import {
    /// Starts the import, or starts it over: the project must be empty, or already
    /// importing, in which case what it holds is dropped.
    Begin(ExportManifest),
    /// Events in the export's order, each kept with its actor, token and time.
    Events(Vec<ExportedEvent>),
    /// The Settings events in order, each kept with its actor, token and time.
    Settings(Vec<ExportedSetting>),
    /// One save of a drive, with its files.
    Save { meta: ExportedSave, bundle: Bundle },
    /// The live files of one drive, each at the version it had, with their content under
    /// their paths.
    Files {
        drive: DriveId,
        files: Vec<ExportedFile>,
        bundle: Bundle,
    },
    /// A session's whole log.
    Log { session: SessionId, bytes: Vec<u8> },
    /// The final check: every snapshot the export holds against the one the events made.
    /// The project opens only if they all agree.
    Finish(Vec<Versioned>),
}

/// A knowledge entity a delta changes: as it was read, with its sequence, and as it is now.
struct Applied<T, D> {
    before: Option<(u64, Box<T>)>,
    next: Box<T>,
    delta: Vec<D>,
}

/// What accepting a decision with a delta comes to.
enum Acceptance {
    /// The deltas applied, to the Product, the Architecture or both.
    Applied {
        product: Option<Applied<Product, ProductDraft>>,
        architecture: Option<Applied<Architecture, ArchitectureDraft>>,
        decision: DecisionId,
    },
    /// An entry moved since the delta was written: the decision, back in draft.
    Stale { returned: Box<Decision> },
}

/// The one Product of a project.
fn product_id() -> ProductId {
    ProductId::new(1)
}

/// The one Architecture of a project.
fn architecture_id() -> ArchitectureId {
    ArchitectureId::new(1)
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
    /// A batch of file changes and what became of each.
    Files(FilesDone),
    /// The log's size after the append. A log takes no `syncId`: it is a stream kept
    /// beside its session, not a change of the project's state.
    Logged {
        bytes: u64,
    },
    /// A step of an import: how many things it took in.
    Imported {
        accepted: u64,
    },
    /// A claim: the job it got, if any, and the sessions it wrote (the new one, and the
    /// ones lost on the way).
    Claimed {
        taken: Option<Taken>,
        written: Option<Written>,
    },
    /// A heartbeat: the lease, renewed, and the session's heartbeat it wrote.
    Leased {
        lease: Lease,
        written: Written,
    },
    /// The sessions marked lost by a pass over the leases, if any.
    Expired(Option<Written>),
    /// A release: where each job it named waits.
    Released(Released),
}

/// The job a claim handed out.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    pub job: Job,
}

/// One accepted write, as the writer announces it once committed: who wrote it, under
/// which client mutation id, and what it changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Announced {
    pub token: String,
    pub mutation: Option<String>,
    pub delta: Delta,
    /// What a batch of file changes wrote, for the sessions that hold the drive.
    pub files: Option<FilesDelta>,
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
        Done::Claimed { written, .. } | Done::Expired(written) => match written {
            Some(written) => (written.sync_id, written.entities.clone()),
            None => return None,
        },
        Done::Leased { written, .. } => (written.sync_id, written.entities.clone()),
        Done::Files(done) if done.written => (done.answer.sync_id, Vec::new()),
        Done::Files(_)
        | Done::Replayed(_)
        | Done::Logged { .. }
        | Done::Imported { .. }
        | Done::Released(_) => {
            return None;
        }
    };
    let files = match done {
        Done::Files(done) => Some(FilesDelta {
            sync_id,
            drive: done.answer.delta.drive,
            files: done
                .answer
                .delta
                .files
                .iter()
                .filter(|file| file.version == sync_id)
                .cloned()
                .collect(),
            conflicts: done
                .answer
                .delta
                .conflicts
                .iter()
                .filter(|conflict| conflict.sync_id == sync_id)
                .cloned()
                .collect(),
        }),
        _ => None,
    };
    Some(Announced {
        token: caller.token.clone(),
        mutation,
        delta: Delta {
            sync_id,
            mutation: None,
            entities,
        },
        files,
    })
}

struct Request {
    caller: Caller,
    work: Work,
    reply: oneshot::Sender<Result<Done, Refusal>>,
}

/// The way to a project's writer thread. The thread ends once every handle is dropped.
#[derive(Clone)]
pub struct WriterHandle {
    sender: mpsc::Sender<Request>,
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
        let (sender, mut receiver) = mpsc::channel::<Request>(QUEUE);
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
                        Work::Files(batch) => Some(batch.batch.clone()),
                        Work::RestoreFiles(restore) => Some(restore.batch.clone()),
                        Work::Command(_)
                        | Work::SaveFiles { .. }
                        | Work::Save { .. }
                        | Work::Log { .. }
                        | Work::EndSession { .. }
                        | Work::Import(_)
                        | Work::Claim { .. }
                        | Work::Heartbeat { .. }
                        | Work::Finish { .. }
                        | Work::GiveBack { .. }
                        | Work::Expire { .. }
                        | Work::Release(_) => None,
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
            .send(Request {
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

/// The counter an identifier is numbered from: each ticket type has its own (DEC-0065),
/// every other kind has one.
pub(crate) fn counter_key(id: EntityId) -> &'static str {
    match id {
        EntityId::Ticket(ticket) => ticket.ticket_type().prefix(),
        other => other.kind().prefix(),
    }
}

/// The identifier of number `number` of `kind`.
pub(crate) fn id_of(kind: Kind, number: u32) -> Result<EntityId, Refusal> {
    format!("{}-{number:04}", kind.entity_kind().prefix())
        .parse()
        .map_err(|err: minifactory_model::IdError| Refusal::internal(err.to_string()))
}

/// The human gate (DEC-0010, DEC-0104): a record whose actor is the human needs a token
/// that may act as the human, whatever path writes it.
pub(crate) fn gate(caller: &Caller, actor: Role) -> Result<(), Refusal> {
    // The policy is the server's own sweep (DEC-0074): no token a client holds, of any
    // kind, writes as it, and no route, tool or message can name it.
    if actor == Role::Policy && caller.token != FLOW_TOKEN {
        return Err(Refusal::forbidden(format!(
            "a {} token cannot write as the policy: only the server's sweep does (DEC-0074)",
            caller.kind.as_str()
        )));
    }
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
            written_files: std::cell::RefCell::new(Vec::new()),
            pruned: std::cell::RefCell::new(Vec::new()),
            cleared_files: std::cell::RefCell::new(Vec::new()),
        };
        // A project that is importing takes the import's steps and nothing else; the
        // steps are the owner's.
        let importing = written.importing()?;
        match (&work, &importing) {
            (Work::Import(_), _) if caller.kind != TokenKind::Owner => {
                return Err(Refusal::forbidden(format!(
                    "a {} token cannot import: only an owner token does",
                    caller.kind.as_str()
                )));
            }
            (Work::Import(Import::Begin(_)), _) => {}
            (Work::Import(_), None) => {
                return Err(Refusal::model(
                    "the project is not importing: start with the export's manifest",
                ));
            }
            (Work::Import(_), Some(_)) => {}
            (_, Some(_)) => {
                return Err(Refusal::model(
                    "the project is importing and takes no other write: run `minifactory project import` again to finish or restart it",
                ));
            }
            (_, None) => {}
        }
        written.check_scope(&work)?;
        let imports = matches!(work, Work::Import(_));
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
            Work::EndSession { command, log } => {
                let outcome = match command.event {
                    minifactory_model::SessionEvent::Ended {
                        how: minifactory_model::Ending::Exited { code: 0 },
                        ..
                    } => "done",
                    _ => "failed",
                };
                let mut done = written.end_session(command, &log)?;
                // A job token that ends its session ends its job too; a runner that
                // never calls `finish` must not see the work handed out again.
                if let Some(scope) = caller.scope {
                    written.close_job(scope, outcome, &mut done)?;
                }
                (done, None)
            }
            Work::Import(step) => written.import(step, importing)?,
            Work::Mutate { mutation, command } => (written.mutate(&mutation, command)?, None),
            Work::Claim { claim, at } => (written.claim(claim, at)?, None),
            Work::Heartbeat { job, usage, at } => (written.heartbeat(job, usage, at)?, None),
            Work::Finish {
                job,
                finish,
                log,
                at,
            } => (written.finish(job, finish, &log, at)?, None),
            Work::GiveBack { job, at } => (written.give_back(job, at)?, None),
            Work::Expire { at } => (written.expire_leases(at)?, None),
            Work::Release(release) => (written.release(&release)?, None),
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
            Work::Files(batch) => (written.files(&batch)?, None),
            Work::SaveFiles {
                drive,
                actor,
                message,
            } => written.save_files(drive, actor, &message)?,
            Work::RestoreFiles(restore) => (written.restore_files(&restore)?, None),
        };
        // An import writes the records it was given, and the follows are among them.
        let done = if imports {
            done
        } else {
            written.followed(done)?
        };
        if !imports {
            written.after_write(&done)?;
        }
        let State {
            tx,
            blobs,
            cleared,
            written_files,
            pruned,
            cleared_files,
            ..
        } = written;
        if let Err(err) = tx.commit() {
            // The files of a batch the database does not record are taken back too.
            for (drive, version, path) in written_files.into_inner() {
                blobs.remove_file(drive, version, &path).ok();
            }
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
        // The versions a file no longer keeps, and every version of a cleaned drive.
        for (drive, version, path) in pruned.into_inner() {
            blobs.remove_file(drive, version, &path).ok();
        }
        for drive in cleared_files.into_inner() {
            blobs.remove_files(drive).ok();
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
    /// The file versions a batch wrote, taken back if the commit fails.
    written_files: std::cell::RefCell<Vec<(DriveId, u64, String)>>,
    /// The file versions past the ones a file keeps, removed after the commit.
    pruned: std::cell::RefCell<Vec<(DriveId, u64, String)>>,
    /// The drives a clean emptied of files, removed after the commit.
    cleared_files: std::cell::RefCell<Vec<DriveId>>,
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

    fn counter(&self, key: &str) -> Result<Option<u32>, Refusal> {
        self.tx
            .prepare_cached("SELECT last FROM counters WHERE kind = ?1")
            .and_then(|mut statement| statement.query_row([key], |row| row.get(0)).optional())
            .map_err(sql)
    }

    fn set_counter(&self, key: &str, last: u32) -> Result<(), Refusal> {
        self.tx
            .prepare_cached(
                "INSERT INTO counters (kind, last) VALUES (?1, ?2)
                 ON CONFLICT (kind) DO UPDATE SET last = excluded.last",
            )
            .and_then(|mut statement| statement.execute(params![key, last]))
            .map(|_| ())
            .map_err(sql)
    }

    /// The next number of the counter `key`, recorded as handed out.
    fn take_number(&self, key: &str) -> Result<u32, Refusal> {
        let next = self
            .counter(key)?
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| Refusal::model(format!("no {key} identifier is left")))?;
        self.set_counter(key, next)?;
        Ok(next)
    }

    /// Refuses the creation of `id` unless its kind's counter handed it out, as the git
    /// store does: otherwise a later allocation would hand out a number in use.
    fn check_allocated(&self, id: EntityId) -> Result<(), Refusal> {
        let last = self.counter(counter_key(id))?;
        if last.is_some_and(|last| number_of(id) <= last) {
            Ok(())
        } else {
            Err(Refusal::model(format!(
                "{id} was never allocated: its counter's last is {}",
                last.map_or_else(|| "nothing".to_owned(), |last| last.to_string())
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
        // The policy has no token: the event says it was the rule, not who ran the sweep.
        let token = if actor == Role::Policy {
            ""
        } else {
            &self.caller.token
        };
        self.put_by(token, sync_id, sequence, entity, record, actor, time)
    }

    /// [`State::put`] under the token that wrote the record, which an import keeps.
    #[expect(
        clippy::too_many_arguments,
        reason = "one row of the events table, whose columns are all needed"
    )]
    fn put_by(
        &self,
        token: &str,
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
                    token,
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
        let definition = match numbering {
            Numbering::Next => {
                // A ticket draws from the counter of its definition's own type: the
                // placeholder id of a draft may carry another.
                let key = match &definition {
                    Definition::Ticket(ticket) => ticket.properties.ticket_type().prefix(),
                    _ => counter_key(definition.id()),
                };
                let number = self.take_number(key)?;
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
        self.check_closes(&definition)?;
        self.check_pitch_links(&definition)?;
        Ok((definition, entity))
    }

    /// A mission closes tickets that exist and still wait for work: one that is done or
    /// won't do has nothing left to close (DEC-0065).
    fn check_closes(&self, definition: &Definition) -> Result<(), Refusal> {
        let Definition::Mission(mission) = definition else {
            return Ok(());
        };
        for (index, id) in mission.closes.iter().enumerate() {
            if mission
                .closes
                .iter()
                .take(index)
                .any(|earlier| earlier == id)
            {
                return Err(Refusal::model(format!("it closes {id} twice")));
            }
            let Some((_, Entity::Ticket(ticket))) = self.load(EntityId::Ticket(*id))? else {
                return Err(Refusal::model(format!(
                    "it closes {id}, which does not exist"
                )));
            };
            let gone = match ticket.status {
                TicketStatus::Done => Some("done"),
                TicketStatus::WontDo => Some("won't do"),
                TicketStatus::Triage
                | TicketStatus::Backlog
                | TicketStatus::Shaping
                | TicketStatus::Planned
                | TicketStatus::InProgress => None,
            };
            if let Some(status) = gone {
                return Err(Refusal::model(format!("it closes {id}, which is {status}")));
            }
        }
        Ok(())
    }

    /// The Settings the rows of the project fold to.
    fn settings(&self) -> Result<Settings, Refusal> {
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        judge::fold_settings(&rows)
    }

    /// The triage agent and the policy pass the triage gate only where its policy lets them
    /// (DEC-0074): `auto` at once, `veto` once its delay went by since the ticket was
    /// written, `human` never. The event names the one who passes it.
    fn check_triage_gate(&self, ticket: &Entity, append: &Append) -> Result<(), Refusal> {
        let (Entity::Ticket(ticket), Event::Ticket(event)) = (ticket, &append.event) else {
            return Ok(());
        };
        let by = match event {
            TicketEvent::Accepted { by, .. }
            | TicketEvent::WontDo { by, .. }
            | TicketEvent::Duplicated { by, .. } => *by,
            // Advice moves nothing: the gate passes it later, or the human does.
            TicketEvent::Recommended { by, .. } => {
                return if *by == append.actor {
                    Ok(())
                } else {
                    Err(Refusal::forbidden(format!(
                        "the event names {by} but {} writes it",
                        append.actor
                    )))
                };
            }
            TicketEvent::Refused { by, .. } => *by,
            TicketEvent::Followed { .. }
            | TicketEvent::Shaping { .. }
            | TicketEvent::Unshaped { .. }
            | TicketEvent::Bet { .. } => return Ok(()),
        };
        let same = by == append.actor || (by.is_human() && append.actor.is_human());
        if !same {
            return Err(Refusal::forbidden(format!(
                "the event names {by} but {} writes it",
                append.actor
            )));
        }
        if by.is_human() {
            return Ok(());
        }
        // A risk is accepted by the human alone, whatever the policy (DEC-0074, DEC-0114):
        // an agent may only recommend on it.
        if ticket.ticket_type() == TicketType::Risk {
            return Err(Refusal::forbidden(format!(
                "{} is a risk: {by} may recommend on it, the human passes it (DEC-0074)",
                ticket.id
            )));
        }
        let settings = self.settings()?;
        let policy = settings.policy(Gate::TriageTicket);
        let passage = minifactory_model::decide(
            Gate::TriageTicket,
            policy,
            ticket.base.written_at,
            false,
            Timestamp::from_unix_seconds(now()),
        );
        match passage {
            Passage::Passes | Passage::Due(_) => Ok(()),
            Passage::Waits | Passage::PassesAt(_) => Err(Refusal::forbidden(format!(
                "the {} gate is under policy {policy}: {by} does not pass it, the human does (DEC-0074)",
                Gate::TriageTicket
            ))),
        }
    }

    /// The tickets that follow the missions that close them, moved in the write that moved
    /// a mission or accepted a ticket: each one's status says what its missions say, as the
    /// policy (DEC-0065). The ticket after the move is added to what the write answers, so
    /// the sync sends it with the mission.
    fn followed(&self, done: Done) -> Result<Done, Refusal> {
        let Done::Written(mut written) = done else {
            return Ok(done);
        };
        let mut tickets: Vec<TicketId> = Vec::new();
        let mut moved: Vec<minifactory_model::MissionId> = Vec::new();
        for versioned in &written.entities {
            match &versioned.entity {
                Entity::Mission(snapshot) => {
                    moved.push(snapshot.mission.id);
                    tickets.extend(snapshot.mission.closes.iter().copied());
                }
                Entity::Ticket(ticket) if ticket.status == TicketStatus::Backlog => {
                    tickets.push(ticket.id);
                }
                Entity::Ticket(_)
                | Entity::Milestone(_)
                | Entity::Fix(_)
                | Entity::Decision(_)
                | Entity::Drive(_)
                | Entity::Session(_)
                | Entity::Question(_)
                | Entity::Trap(_)
                | Entity::Delivery(_)
                | Entity::Initiative(_)
                | Entity::Product(_)
                | Entity::Research(_)
                | Entity::Bench(_)
                | Entity::Architecture(_)
                | Entity::Pitch(_) => {}
            }
        }
        tickets.sort();
        tickets.dedup();
        if tickets.is_empty() {
            return Ok(Done::Written(written));
        }
        let missions = self.missions()?;
        let time = now();
        for id in tickets {
            let Some((sequence, Entity::Ticket(ticket))) = self.load(EntityId::Ticket(id))? else {
                continue;
            };
            let closing: Vec<_> = missions
                .iter()
                .filter(|snapshot| snapshot.mission.closes.contains(&id))
                .collect();
            let Some(last) = closing
                .iter()
                .find(|snapshot| moved.contains(&snapshot.mission.id))
                .or_else(|| closing.last())
            else {
                continue;
            };
            let states: Vec<_> = closing.iter().map(|snapshot| snapshot.state).collect();
            // Never before the ticket was written, whatever the clock of its author said.
            let at = ticket
                .base
                .written_at
                .max(Timestamp::from_unix_seconds(time));
            let Some(event) = ticket.follow(last.mission.id, &states, at) else {
                continue;
            };
            let record = Recorded::Event(Event::Ticket(event));
            let entity =
                judge::replay(EntityId::Ticket(id), Some(&Entity::Ticket(ticket)), &record)
                    .map_err(refused)?;
            let sequence = sequence.saturating_add(1);
            self.put(
                written.sync_id,
                sequence,
                &entity,
                &record,
                Role::Policy,
                time,
            )?;
            let versioned = Versioned { sequence, entity };
            match written
                .entities
                .iter_mut()
                .find(|known| known.entity.id() == EntityId::Ticket(id))
            {
                Some(known) => *known = versioned,
                None => written.entities.push(versioned),
            }
        }
        Ok(Done::Written(written))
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
        let mut entities = vec![Versioned {
            sequence: 1,
            entity,
        }];
        if let Some(Versioned {
            entity: Entity::Pitch(pitch),
            ..
        }) = entities.first().cloned()
        {
            self.shape_tickets(&pitch, sync_id, &mut entities)?;
        }
        Ok(Done::Written(Written { sync_id, entities }))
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
            judge::delivery_drive(activate.id, drive).map_err(refused)?;
        }
        let id = EntityId::Delivery(activate.id);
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
        let event = Event::Delivery(minifactory_model::DeliveryEvent::Activated {
            delivery: activate.id,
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
        let bound = match (drive.scope, drive.delivery, drive.session) {
            (minifactory_model::Scope::Delivery, Some(initiative), _) => {
                match self.load(EntityId::Delivery(initiative))? {
                    Some((_, Entity::Delivery(entry))) => BoundState::Delivery(entry.status),
                    Some(_) | None => BoundState::None,
                }
            }
            (minifactory_model::Scope::Session, _, Some(session)) => {
                match self.load(EntityId::Session(session))? {
                    Some((_, Entity::Session(entry))) => {
                        // The triage agent's session names no mission: its drive reads as bound to nothing.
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
        self.clear_drive_files(clean.id)?;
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
        self.check_triage_gate(&current, &append)?;
        // Accepting a decision that carries a delta applies it to the Product in this
        // write; a delta written on a version that moved since sends the decision back to
        // draft instead (DEC-0068).
        let applied = if let Entity::Decision(decision) = &current
            && matches!(
                &append.event,
                Event::Decision(DecisionEvent::Accepted { .. })
            )
            && decision.has_delta()
        {
            Some(self.acceptance(decision)?)
        } else {
            None
        };
        let (entity, event) = match &applied {
            Some(Acceptance::Stale { returned, .. }) => (
                Entity::Decision((**returned).clone()),
                Event::Decision(DecisionEvent::Returned {
                    decision: id_of_decision(&current)?,
                    reason: returned.returned.clone().unwrap_or_default(),
                }),
            ),
            Some(Acceptance::Applied { .. }) | None => (entity, append.event.clone()),
        };
        // Accepting a plan decision moves the record it authorizes, judged before
        // anything is written so that a record that cannot move refuses the whole write.
        let planned = if let Entity::Decision(decision) = &current
            && !matches!(applied, Some(Acceptance::Stale { .. }))
        {
            judge::plan_move(decision, &event)
                .map(|(record, event)| self.planned(record, event, append.actor))
                .transpose()?
        } else {
            None
        };
        // Accepting a bet decision makes the bet in the same write, judged first (DEC-0072).
        let bet = if let Entity::Decision(decision) = &current
            && !matches!(applied, Some(Acceptance::Stale { .. }))
            && matches!(event, Event::Decision(DecisionEvent::Accepted { .. }))
            && let Some(Authorizes::Bet { pitch, into }) = decision.authorizes
        {
            Some(self.bet_steps(decision.id, pitch, into, append.actor)?)
        } else {
            None
        };
        // Dropping a pitch gives the requests it answered back to the backlog.
        let bet = match (&current, &event) {
            (Entity::Pitch(pitch), Event::Pitch(PitchEvent::Dropped { .. })) => {
                Some(self.drop_steps(pitch)?)
            }
            _ => bet,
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
        if let Some(steps) = bet {
            self.put_steps(sync_id, steps, &mut entities)?;
        }
        if let Some(Acceptance::Applied {
            product,
            architecture,
            decision,
        }) = applied
        {
            if let Some(Applied {
                before,
                next: product,
                delta,
            }) = product
            {
                let versioned = self.put_knowledge(
                    sync_id,
                    before.map(|(sequence, _)| sequence),
                    (
                        Entity::Product(Product::empty(product_id())),
                        Recorded::Created(Definition::Product(Product::empty(product_id()))),
                    ),
                    Entity::Product(*product),
                    Event::Product(ProductEvent::Applied { decision, delta }),
                    (append.actor, time),
                )?;
                entities.push(versioned);
            }
            if let Some(Applied {
                before,
                next: architecture,
                delta,
            }) = architecture
            {
                let versioned = self.put_knowledge(
                    sync_id,
                    before.map(|(sequence, _)| sequence),
                    (
                        Entity::Architecture(Architecture::empty(architecture_id())),
                        Recorded::Created(Definition::Architecture(Architecture::empty(
                            architecture_id(),
                        ))),
                    ),
                    Entity::Architecture(*architecture),
                    Event::Architecture(ArchitectureEvent::Applied { decision, delta }),
                    (append.actor, time),
                )?;
                entities.push(versioned);
            }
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

    /// Writes the first state of a knowledge entity when `before` is `None`, then the event
    /// of a delta on it; the sequence of what it wrote comes back.
    fn put_knowledge(
        &self,
        sync_id: u64,
        before: Option<u64>,
        first: (Entity, Recorded),
        entity: Entity,
        event: Event,
        (actor, time): (Role, u64),
    ) -> Result<Versioned, Refusal> {
        let mut next = before.unwrap_or(0);
        if before.is_none() {
            next = next.saturating_add(1);
            self.put(sync_id, next, &first.0, &first.1, actor, time)?;
        }
        next = next.saturating_add(1);
        self.put(sync_id, next, &entity, &Recorded::Event(event), actor, time)?;
        Ok(Versioned {
            sequence: next,
            entity,
        })
    }

    /// What accepting `decision` does to the Product and the Architecture: each delta
    /// applied on what the entity holds now, or the decision sent back to draft because an
    /// entry moved.
    fn acceptance(&self, decision: &Decision) -> Result<Acceptance, Refusal> {
        let sent_back =
            |err: &minifactory_model::knowledge::DraftError| -> Result<Acceptance, Refusal> {
                let returned = decision
                    .apply(&DecisionEvent::Returned {
                        decision: decision.id,
                        reason: err.to_string(),
                    })
                    .map_err(|refusal| Refusal::model(refusal.to_string()))?;
                Ok(Acceptance::Stale {
                    returned: Box::new(returned),
                })
            };
        let mut product = None;
        if !decision.delta.is_empty() {
            let before = match self.load(EntityId::Product(product_id()))? {
                Some((sequence, Entity::Product(product))) => Some((sequence, Box::new(product))),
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
                |(_, product)| (**product).clone(),
            );
            match current.applying(decision.id, &decision.delta) {
                Ok(next) => {
                    product = Some(Applied {
                        before,
                        next: Box::new(next),
                        delta: decision.delta.clone(),
                    });
                }
                Err(err) if err.is_stale() => return sent_back(&err),
                Err(err) => return Err(Refusal::model(format!("{}: {err}", decision.id))),
            }
        }
        let mut architecture = None;
        if !decision.architecture_delta.is_empty() {
            let before = match self.load(EntityId::Architecture(architecture_id()))? {
                Some((sequence, Entity::Architecture(architecture))) => {
                    Some((sequence, Box::new(architecture)))
                }
                Some((_, other)) => {
                    return Err(Refusal::internal(format!(
                        "{} holds a {:?}",
                        EntityId::Architecture(architecture_id()),
                        other.kind()
                    )));
                }
                None => None,
            };
            let current = before.as_ref().map_or_else(
                || Architecture::empty(architecture_id()),
                |(_, architecture)| (**architecture).clone(),
            );
            match current.applying(decision.id, &decision.architecture_delta) {
                Ok(next) => {
                    architecture = Some(Applied {
                        before,
                        next: Box::new(next),
                        delta: decision.architecture_delta.clone(),
                    });
                }
                Err(err) if err.is_stale() => return sent_back(&err),
                Err(err) => return Err(Refusal::model(format!("{}: {err}", decision.id))),
            }
        }
        Ok(Acceptance::Applied {
            product,
            architecture,
            decision: decision.id,
        })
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
                    | MissionEvent::ChecksFailed { .. }
                    | MissionEvent::Merged { .. }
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
            SettingsRefusal::FixedGate { .. }
            | SettingsRefusal::OutOfRange { .. }
            | SettingsRefusal::UnknownResearchPeriod { .. } => Refusal::model(err.to_string()),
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
        let (key, ticket_type) = match (allocate.kind, allocate.ticket_type) {
            (Kind::Ticket, Some(ticket_type)) => (ticket_type.prefix(), Some(ticket_type)),
            (Kind::Ticket, None) => {
                return Err(Refusal::model(
                    "a ticket is numbered under the counter of its type (DEC-0065): name the type"
                        .to_owned(),
                ));
            }
            (kind, Some(_)) => {
                return Err(Refusal::model(format!(
                    "only a ticket has a type: {} takes none",
                    kind.entity_kind().as_str()
                )));
            }
            (kind, None) => (kind.entity_kind().prefix(), None),
        };
        let number = self.take_number(key)?;
        let id = match ticket_type {
            Some(ticket_type) => EntityId::Ticket(TicketId::new(ticket_type, number)),
            None => id_of(allocate.kind, number)?,
        };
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

    /// The manifest of the import under way, if the project is importing.
    fn importing(&self) -> Result<Option<ExportManifest>, Refusal> {
        let text: Option<String> = self
            .tx
            .prepare_cached("SELECT manifest FROM import WHERE one = 1")
            .and_then(|mut statement| statement.query_row([], |row| row.get(0)).optional())
            .map_err(sql)?;
        text.map(|text| {
            serde_json::from_str(&text)
                .map_err(|err| Refusal::internal(format!("the import's manifest: {err}")))
        })
        .transpose()
    }

    fn count(&self, table: &'static str) -> Result<u64, Refusal> {
        self.tx
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .map_err(sql)
    }

    /// One step of an import. The save it may write is returned like a save's, so its
    /// files are taken back if the commit fails.
    fn import(
        &self,
        step: Import,
        importing: Option<ExportManifest>,
    ) -> Result<(Done, Option<(DriveId, u64)>), Refusal> {
        match (step, importing) {
            (Import::Begin(manifest), importing) => {
                Ok((self.import_begin(&manifest, importing.is_some())?, None))
            }
            (Import::Events(events), Some(manifest)) => {
                Ok((self.import_events(&manifest, events)?, None))
            }
            (Import::Settings(rows), Some(manifest)) => {
                Ok((self.import_settings(&manifest, rows)?, None))
            }
            (Import::Save { meta, bundle }, Some(manifest)) => {
                let saved = self.import_save(&manifest, &meta, &bundle)?;
                Ok((saved, Some((meta.drive, meta.save))))
            }
            (
                Import::Files {
                    drive,
                    files,
                    bundle,
                },
                Some(manifest),
            ) => Ok((self.import_files(&manifest, drive, &files, &bundle)?, None)),
            (Import::Log { session, bytes }, Some(_)) => {
                let id = EntityId::Session(session);
                if self.load(id)?.is_none() {
                    return Err(Refusal::model(format!(
                        "{id} was not imported: no log for it"
                    )));
                }
                let held = self
                    .blobs
                    .read_log(session)
                    .map_err(|err| Refusal::internal(err.to_string()))?;
                if held.is_some() {
                    return Err(Refusal::model(format!("{id} has its log already")));
                }
                self.blobs
                    .append_log(session, &bytes)
                    .map_err(|err| Refusal::internal(err.to_string()))?;
                Ok((Done::Imported { accepted: 1 }, None))
            }
            (Import::Finish(snapshots), Some(manifest)) => {
                Ok((self.import_finish(&manifest, &snapshots)?, None))
            }
            (
                Import::Events(_)
                | Import::Settings(_)
                | Import::Save { .. }
                | Import::Files { .. }
                | Import::Log { .. }
                | Import::Finish(_),
                None,
            ) => Err(Refusal::internal("an import step ran outside an import")),
        }
    }

    /// Starts an import into an empty project, or starts over one that stopped.
    fn import_begin(&self, manifest: &ExportManifest, restart: bool) -> Result<Done, Refusal> {
        let ours = u32::try_from(db::PROJECT.len()).unwrap_or(u32::MAX);
        if manifest.schema != ours {
            return Err(Refusal::model(format!(
                "the export is of schema version {} and this server's projects are of version {ours}: export it again from a server of the same version",
                manifest.schema
            )));
        }
        if restart {
            for table in [
                "events",
                "entities",
                "saves",
                "drive_file_versions",
                "drive_holds",
                "drive_conflicts",
                "drive_batches",
                "counters",
                "mutations",
                "settings_events",
            ] {
                self.tx
                    .execute(&format!("DELETE FROM {table}"), [])
                    .map_err(sql)?;
            }
            self.tx
                .execute("UPDATE sync SET last = 0 WHERE one = 1", [])
                .map_err(sql)?;
            self.blobs
                .clear()
                .map_err(|err| Refusal::internal(err.to_string()))?;
        } else {
            let last: u64 = self
                .tx
                .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                .map_err(sql)?;
            if last != 0 || self.count("entities")? != 0 || self.count("counters")? != 0 {
                return Err(Refusal::model(
                    "the project is not empty: an import needs an empty project, and two histories are never merged",
                ));
            }
        }
        for (prefix, last) in &manifest.counters {
            self.tx
                .execute(
                    "INSERT INTO counters (kind, last) VALUES (?1, ?2)",
                    params![prefix, last],
                )
                .map_err(sql)?;
        }
        self.tx
            .execute(
                "INSERT OR REPLACE INTO import (one, manifest) VALUES (1, ?1)",
                [json(manifest)?],
            )
            .map_err(sql)?;
        Ok(Done::Imported { accepted: 0 })
    }

    /// Folds each event onto its entity and writes it as it was written: same sequence,
    /// actor, token, time and `syncId`.
    fn import_events(
        &self,
        manifest: &ExportManifest,
        events: Vec<ExportedEvent>,
    ) -> Result<Done, Refusal> {
        let accepted = u64::try_from(events.len()).unwrap_or(u64::MAX);
        let mut previous: u64 = self
            .tx
            .query_row("SELECT COALESCE(MAX(sync_id), 0) FROM events", [], |row| {
                row.get(0)
            })
            .map_err(sql)?;
        for event in events {
            let id = event.id;
            if event.sync_id < previous {
                return Err(Refusal::model(format!(
                    "{id} sequence {}: syncId {} comes after {previous}: the events are out of order",
                    event.sequence, event.sync_id
                )));
            }
            previous = event.sync_id;
            if event.sync_id == 0 || event.sync_id > manifest.last_sync_id {
                return Err(Refusal::model(format!(
                    "{id} sequence {}: syncId {} is outside the export's 1 to {}",
                    event.sequence, event.sync_id, manifest.last_sync_id
                )));
            }
            if let Recorded::Created(definition) = &event.record
                && definition.id() != id
            {
                return Err(Refusal::model(format!(
                    "{id}: its creation defines {}",
                    definition.id()
                )));
            }
            let current = self.load(id)?;
            let held = current.as_ref().map_or(0, |(sequence, _)| *sequence);
            if event.sequence != held.saturating_add(1) {
                return Err(Refusal::model(format!(
                    "{id}: sequence {} follows {held}, not {}",
                    event.sequence,
                    held.saturating_add(1)
                )));
            }
            let entity = judge::replay(
                id,
                current.as_ref().map(|(_, entity)| entity),
                &event.record,
            )
            .map_err(refused)?;
            self.put_by(
                &event.token,
                event.sync_id,
                event.sequence,
                &entity,
                &event.record,
                event.actor,
                event.time,
            )?;
        }
        Ok(Done::Imported { accepted })
    }

    /// Writes the Settings events as they were written, in the export's order. They are
    /// folded once, in the final check, against the record the manifest carries.
    fn import_settings(
        &self,
        manifest: &ExportManifest,
        rows: Vec<ExportedSetting>,
    ) -> Result<Done, Refusal> {
        let accepted = u64::try_from(rows.len()).unwrap_or(u64::MAX);
        let mut next = self.count("settings_events")?;
        for row in rows {
            next = next.saturating_add(1);
            if row.sequence != next {
                return Err(Refusal::model(format!(
                    "settings event {} comes where {next} is due",
                    row.sequence
                )));
            }
            if row.sync_id == 0 || row.sync_id > manifest.last_sync_id {
                return Err(Refusal::model(format!(
                    "settings event {}: syncId {} is outside the export's 1 to {}",
                    row.sequence, row.sync_id, manifest.last_sync_id
                )));
            }
            self.tx
                .execute(
                    "INSERT INTO settings_events (sequence, sync_id, event, actor, token, time)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        row.sequence,
                        row.sync_id,
                        row.event,
                        row.actor.as_str(),
                        row.token,
                        row.time
                    ],
                )
                .map_err(sql)?;
        }
        Ok(Done::Imported { accepted })
    }

    fn import_save(
        &self,
        manifest: &ExportManifest,
        meta: &ExportedSave,
        bundle: &Bundle,
    ) -> Result<Done, Refusal> {
        let id = EntityId::Drive(meta.drive);
        if self.load(id)?.is_none() {
            return Err(Refusal::model(format!(
                "{id} was not imported: no save for it"
            )));
        }
        let held: u64 = self
            .tx
            .query_row(
                "SELECT COALESCE(MAX(save), 0) FROM saves WHERE drive = ?1",
                [meta.drive.to_string()],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if meta.save != held.saturating_add(1) {
            return Err(Refusal::model(format!(
                "{} save {} follows {held}, not {}",
                meta.drive,
                meta.save,
                held.saturating_add(1)
            )));
        }
        if meta.sync_id > manifest.last_sync_id
            || u64::try_from(bundle.files.len()).ok() != Some(meta.files)
        {
            return Err(Refusal::model(format!(
                "{} save {}: it does not match what the export says of it",
                meta.drive, meta.save
            )));
        }
        self.tx
            .execute(
                "INSERT INTO saves (drive, save, files, bytes, actor, token, time, sync_id, message)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    meta.drive.to_string(),
                    meta.save,
                    meta.files,
                    meta.bytes,
                    meta.actor.to_string(),
                    meta.token,
                    meta.time,
                    meta.sync_id,
                    meta.message
                ],
            )
            .map_err(sql)?;
        self.blobs
            .write_save(meta.drive, meta.save, bundle)
            .map_err(|err| Refusal::internal(err.to_string()))?;
        Ok(Done::Imported { accepted: 1 })
    }

    /// The final check: the project opens only if its snapshots are the export's.
    fn import_finish(
        &self,
        manifest: &ExportManifest,
        snapshots: &[Versioned],
    ) -> Result<Done, Refusal> {
        let events = self.count("events")?;
        let held = self.count("entities")?;
        let saves = self.count("saves")?;
        if saves != manifest.saves {
            return Err(Refusal::model(format!(
                "the import holds {saves} saves, the export {}",
                manifest.saves
            )));
        }
        let drive_files = self.count("drive_file_versions")?;
        if drive_files != manifest.drive_files {
            return Err(Refusal::model(format!(
                "the import holds {drive_files} drive files, the export {}",
                manifest.drive_files
            )));
        }
        let settings = self.count("settings_events")?;
        if settings != manifest.settings {
            return Err(Refusal::model(format!(
                "the import holds {settings} settings events, the export {}",
                manifest.settings
            )));
        }
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        if judge::fold_settings(&rows)? != manifest.settings_record {
            return Err(Refusal::model(
                "the settings the import makes differ from the export's: they were altered",
            ));
        }
        if events != manifest.events || held != manifest.entities {
            return Err(Refusal::model(format!(
                "the import holds {events} events and {held} entities, the export {} and {}",
                manifest.events, manifest.entities
            )));
        }
        if u64::try_from(snapshots.len()).ok() != Some(held) {
            return Err(Refusal::model(format!(
                "{} snapshots were given to check, the project holds {held}",
                snapshots.len()
            )));
        }
        for expected in snapshots {
            let id = expected.entity.id();
            // A counter below a number in use would hand that number out again.
            let counter = manifest.counters.get(id.kind().prefix()).copied();
            if counter.is_none_or(|last| last < number_of(id)) {
                return Err(Refusal::model(format!(
                    "{id}: the manifest's counter for {} is below it",
                    id.kind().prefix()
                )));
            }
            match self.load(id)? {
                Some((sequence, entity))
                    if sequence == expected.sequence && entity == expected.entity => {}
                Some((sequence, _)) => {
                    return Err(Refusal::model(format!(
                        "{id}: the import's snapshot at sequence {sequence} differs from the export's at {}",
                        expected.sequence
                    )));
                }
                None => {
                    return Err(Refusal::model(format!(
                        "{id}: the export holds it, the import does not"
                    )));
                }
            }
        }
        self.tx
            .execute(
                "UPDATE sync SET last = ?1 WHERE one = 1",
                [manifest.last_sync_id],
            )
            .map_err(sql)?;
        self.tx.execute("DELETE FROM import", []).map_err(sql)?;
        Ok(Done::Imported { accepted: held })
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
