//! One project: its directory, its writer and its readers (DEC-0104).
//!
//! ```text
//! <project>/state.sqlite             the authority: events, snapshots, counters, syncId
//! <project>/blobs/drives/<DRV>/<n>/  the files of save n of a drive
//! <project>/blobs/logs/<SES>.log     a session's log
//! <project>/warehouse/               the event warehouse (see `warehouse`)
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use minifactory_model::workspace::{self, Facts, TriageFacts};
use minifactory_model::{DriveId, EntityId, MissionId, Role, SessionId};
use minifactory_protocol::{
    Bundle, BundleFile, Entity, ExportManifest, ExportPage, ExportState, ExportedEvent,
    ExportedFile, ExportedSave, ExportedSetting, InboxEntry, Kind, Logged, PoolBusy, Recorded,
    Refusal, SaveInfo, SettingsRead, Versioned, Workspace, WorkspaceFile,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::blobs::{Blobs, DiskBlobs};
use crate::db;
use crate::error::ServerError;
use crate::warehouse::Warehouse;
use crate::writer::{Announced, Announcer, Caller, Done, Work, WriterHandle};
use tokio::sync::broadcast;

mod pages;

const STATE: &str = "state.sqlite";
const BLOBS: &str = "blobs";

/// How many idle read connections a project keeps; more are opened under load and
/// closed after.
const IDLE_READERS: usize = 4;

/// Read-only connections, used from `spawn_blocking` so a read never holds an async
/// worker and never waits for the writer (WAL).
struct Readers {
    path: PathBuf,
    idle: Mutex<Vec<Connection>>,
}

impl Readers {
    fn with<T>(&self, read: impl FnOnce(&Connection) -> Result<T, Refusal>) -> Result<T, Refusal> {
        let taken = self
            .idle
            .lock()
            .map_err(|_| Refusal::internal("the readers' pool is poisoned"))?
            .pop();
        let connection = match taken {
            Some(connection) => connection,
            None => {
                db::open_reader(&self.path).map_err(|err| Refusal::internal(err.to_string()))?
            }
        };
        let answer = read(&connection);
        if let Ok(mut idle) = self.idle.lock()
            && idle.len() < IDLE_READERS
        {
            idle.push(connection);
        }
        answer
    }
}

/// How many announcements a project holds for a receiver that is slow: past it the
/// receiver is told it missed some and its connection ends.
const ANNOUNCED: usize = 1024;

/// How far behind a client may be and still get only what changed since: the events a
/// project retains for incremental bootstraps.
pub const RETAINED: u64 = 10_000;

/// What a bootstrap read, in one transaction.
#[derive(Debug)]
pub struct Bootstrapped {
    /// The project's `syncId` the entities are as of.
    pub sync_id: u64,
    /// Whether `entities` is every entity, or only those changed since the client's.
    pub full: bool,
    pub entities: Vec<Versioned>,
}

/// The columns of a job read for `jobs`: `id`, `mission`, `role`, `state`, `needs`,
/// `session`, spent, `kind`.
type JobRow = (
    u64,
    String,
    String,
    String,
    String,
    Option<String>,
    u64,
    String,
);

/// One job of the queue, as a reader sees it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct JobInfo {
    pub id: u64,
    pub kind: minifactory_model::schedule::JobKind,
    /// None for the triage job, which belongs to the project.
    pub mission: Option<minifactory_model::MissionId>,
    pub role: String,
    /// `queued`, `held`, `leased`, `done`, `failed` or `cancelled`.
    pub state: String,
    pub needs: minifactory_model::schedule::Needs,
    pub session: Option<SessionId>,
    pub cost_micros_usd: u64,
}

pub struct Project {
    announcer: Announcer,
    writer: WriterHandle,
    readers: Arc<Readers>,
    blobs: Arc<dyn Blobs>,
    warehouse: Warehouse,
}

/// The columns of an event, after its row: `sync_id`, `id`, `sequence`, `record`, `actor`,
/// `token`, `time`.
type EventRow = (u64, u64, String, u64, String, String, String, u64);

/// The columns of a save: `drive`, `save`, `files`, `bytes`, `actor`, `token`, `time`,
/// `sync_id`, `message`.
type SaveRow = (String, u64, u64, u64, String, String, u64, u64, String);

fn sql(err: rusqlite::Error) -> Refusal {
    Refusal::internal(err.to_string())
}

fn parse<T: serde::de::DeserializeOwned>(what: &str, text: &str) -> Result<T, Refusal> {
    serde_json::from_str(text).map_err(|err| Refusal::internal(format!("{what}: {err}")))
}

fn role(text: &str) -> Result<Role, Refusal> {
    text.parse()
        .map_err(|err: minifactory_model::RoleError| Refusal::internal(err.to_string()))
}

impl Project {
    /// Creates a project's directory and its database. Refuses a directory that exists.
    pub fn create(dir: &Path) -> Result<(), ServerError> {
        if dir.exists() {
            return Err(ServerError::Refused(format!(
                "{} already exists",
                dir.display()
            )));
        }
        let blobs = dir.join(BLOBS);
        fs::create_dir_all(&blobs).map_err(ServerError::io(&blobs))?;
        db::open_writer(&dir.join(STATE), db::PROJECT).map(drop)?;
        Warehouse::open(dir)?;
        Ok(())
    }

    /// Opens a project created by [`Project::create`] and starts its writer.
    pub fn open(name: &str, dir: &Path) -> Result<Self, ServerError> {
        let state = dir.join(STATE);
        if !state.is_file() {
            return Err(ServerError::Refused(format!(
                "{} holds no project",
                dir.display()
            )));
        }
        let connection = db::open_writer(&state, db::PROJECT)?;
        let blobs: Arc<dyn Blobs> = Arc::new(DiskBlobs::new(dir.join(BLOBS)));
        let (announcer, _) = broadcast::channel(ANNOUNCED);
        let writer = WriterHandle::spawn(
            name,
            state.clone(),
            connection,
            Arc::clone(&blobs),
            announcer.clone(),
        )
        .map_err(ServerError::io(&state))?;
        Ok(Self {
            announcer,
            writer,
            readers: Arc::new(Readers {
                path: state,
                idle: Mutex::new(Vec::new()),
            }),
            blobs,
            warehouse: Warehouse::open(dir)?,
        })
    }

    /// The project's event warehouse.
    pub fn warehouse(&self) -> &Warehouse {
        &self.warehouse
    }

    /// Sends a write to the project's writer and waits for its answer.
    pub async fn write(&self, caller: Caller, work: Work) -> Result<Done, Refusal> {
        self.writer.run(caller, work).await
    }

    /// Listens to every accepted write from now on, in `syncId` order.
    pub fn subscribe(&self) -> broadcast::Receiver<Arc<Announced>> {
        self.announcer.subscribe()
    }

    /// Reads what a client needs to catch up: every entity if it has no `syncId` or one
    /// older than the retained window or from the future, else the entities written since.
    pub async fn bootstrap(&self, since: Option<u64>) -> Result<Bootstrapped, Refusal> {
        self.read(move |connection| {
            // One transaction, so the entities and the `syncId` they are as of agree.
            let tx = connection.unchecked_transaction().map_err(sql)?;
            let sync_id: u64 = tx
                .prepare_cached("SELECT last FROM sync WHERE one = 1")
                .and_then(|mut statement| statement.query_row([], |row| row.get(0)))
                .map_err(sql)?;
            let since = since.filter(|since| *since <= sync_id && sync_id - *since <= RETAINED);
            let query = match since {
                Some(_) => {
                    "SELECT sequence, snapshot FROM entities WHERE id IN
                     (SELECT id FROM events WHERE sync_id > ?1) ORDER BY kind, number"
                }
                None => {
                    "SELECT sequence, snapshot FROM entities WHERE ?1 >= 0 ORDER BY kind, number"
                }
            };
            let rows: Vec<(u64, String)> = tx
                .prepare_cached(query)
                .and_then(|mut statement| {
                    statement
                        .query_map([since.unwrap_or(0)], |row| Ok((row.get(0)?, row.get(1)?)))?
                        .collect()
                })
                .map_err(sql)?;
            let entities = rows
                .into_iter()
                .map(|(sequence, snapshot)| {
                    parse::<Entity>("an entity", &snapshot)
                        .map(|entity| Versioned { sequence, entity })
                })
                .collect::<Result<_, _>>()?;
            Ok(Bootstrapped {
                sync_id,
                full: since.is_none(),
                entities,
            })
        })
        .await
    }

    async fn read<T: Send + 'static>(
        &self,
        read: impl FnOnce(&Connection) -> Result<T, Refusal> + Send + 'static,
    ) -> Result<T, Refusal> {
        let readers = Arc::clone(&self.readers);
        tokio::task::spawn_blocking(move || readers.with(read))
            .await
            .map_err(|err| Refusal::internal(err.to_string()))?
    }

    pub async fn entity(&self, id: EntityId) -> Result<Option<Versioned>, Refusal> {
        self.read(move |connection| {
            let row: Option<(u64, String)> = connection
                .prepare_cached("SELECT sequence, snapshot FROM entities WHERE id = ?1")
                .and_then(|mut statement| {
                    statement
                        .query_row([id.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
                        .optional()
                })
                .map_err(sql)?;
            row.map(|(sequence, snapshot)| {
                parse::<Entity>(&id.to_string(), &snapshot)
                    .map(|entity| Versioned { sequence, entity })
            })
            .transpose()
        })
        .await
    }

    /// Every entity of a kind, by number.
    pub async fn entities(&self, kind: Kind) -> Result<Vec<Versioned>, Refusal> {
        self.read(move |connection| {
            let rows: Vec<(u64, String)> = connection
                .prepare_cached(
                    "SELECT sequence, snapshot FROM entities WHERE kind = ?1 ORDER BY number",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([kind.entity_kind().prefix()], |row| {
                            Ok((row.get(0)?, row.get(1)?))
                        })?
                        .collect()
                })
                .map_err(sql)?;
            rows.into_iter()
                .map(|(sequence, snapshot)| {
                    parse::<Entity>("an entity", &snapshot)
                        .map(|entity| Versioned { sequence, entity })
                })
                .collect()
        })
        .await
    }

    /// Every record of an entity, from its creation.
    pub async fn history(&self, id: EntityId) -> Result<Vec<Logged>, Refusal> {
        self.read(move |connection| {
            let rows: Vec<(u64, u64, String, String, String, u64)> = connection
                .prepare_cached(
                    "SELECT sync_id, sequence, actor, token, record, time FROM events
                     WHERE id = ?1 ORDER BY sequence",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([id.to_string()], |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                            ))
                        })?
                        .collect()
                })
                .map_err(sql)?;
            rows.into_iter()
                .map(|(sync_id, sequence, actor, token, record, time)| {
                    Ok(Logged {
                        sync_id,
                        sequence,
                        actor: role(&actor)?,
                        token,
                        time,
                        record: parse::<Recorded>(&id.to_string(), &record)?,
                    })
                })
                .collect()
        })
        .await
    }

    /// The pack of files a session of `role` reads for `mission` (DEC-0115), composed in one
    /// transaction so every file comes from the `syncId` it names.
    pub async fn workspace(&self, mission: MissionId, role: Role) -> Result<Workspace, Refusal> {
        self.workspace_pausing(mission, role, || {}).await
    }

    /// `workspace` for a caller: a job token reads the pack of its own job's role only, and
    /// only the human's tokens read the pack of the human or of any role to look at it.
    pub async fn workspace_for(
        &self,
        caller: &Caller,
        mission: MissionId,
        role: Role,
    ) -> Result<Workspace, Refusal> {
        if let Some(scope) = caller.scope {
            if scope.mission != Some(mission) {
                return Err(Refusal::forbidden(
                    "a job reads the workspace of its own mission only",
                ));
            }
            let job = self
                .jobs()
                .await?
                .into_iter()
                .find(|job| job.id == scope.job)
                .ok_or_else(|| Refusal::forbidden("the job of this token does not exist"))?;
            if job.role != role.as_str() {
                return Err(Refusal::forbidden(format!(
                    "a {} job reads the workspace of the {} only, not of the {role}",
                    job.role, job.role
                )));
            }
        }
        if role.is_human() && !caller.kind.may_act_as_human() {
            return Err(Refusal::forbidden(
                "only the human reads the workspace as the human",
            ));
        }
        self.workspace(mission, role).await
    }

    /// The pack of the triage job's session (DEC-0114): the tickets of its batch and the
    /// project's lists. The token of a triage job reads its own job's; the human's tokens
    /// read the one of the open triage job, to look at it; no other token reads it.
    pub async fn triage_workspace_for(&self, caller: &Caller) -> Result<Workspace, Refusal> {
        let job = match caller.scope {
            Some(scope) if scope.mission.is_none() => Some(scope.job),
            Some(_) => {
                return Err(Refusal::forbidden(
                    "only a triage job reads the project's workspace",
                ));
            }
            None if caller.kind.may_act_as_human() => None,
            None => {
                return Err(Refusal::forbidden(format!(
                    "a {} token cannot read the project's workspace: only a triage job's or the human's",
                    caller.kind.as_str()
                )));
            }
        };
        self.read(move |connection| {
            let tx = connection.unchecked_transaction().map_err(sql)?;
            let sync_id: u64 = tx
                .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                .map_err(sql)?;
            let listed: Option<String> = match job {
                Some(job) => tx
                    .query_row(
                        "SELECT batch FROM jobs WHERE id = ?1 AND kind = 'triage'",
                        [job],
                        |row| row.get(0),
                    )
                    .optional(),
                None => tx
                    .query_row(
                        "SELECT batch FROM jobs WHERE kind = 'triage' AND state IN ('queued', 'leased')
                         ORDER BY id DESC LIMIT 1",
                        [],
                        |row| row.get(0),
                    )
                    .optional(),
            }
            .map_err(sql)?;
            let batch: Vec<minifactory_model::TicketId> = parse(
                "a job's batch",
                &listed.ok_or_else(|| Refusal::not_found("no triage job is open"))?,
            )?;
            let rows: Vec<String> = tx
                .prepare_cached("SELECT snapshot FROM entities ORDER BY kind, number")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| row.get(0))?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            let (mut tickets, mut missions, mut deliveries, mut decisions) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for row in rows {
                match parse::<Entity>("an entity", &row)? {
                    Entity::Ticket(found) => tickets.push(found),
                    Entity::Mission(found) => missions.push(found),
                    Entity::Delivery(found) => deliveries.push(found),
                    Entity::Decision(found) => decisions.push(found),
                    Entity::Milestone(_)
                    | Entity::Fix(_)
                    | Entity::Session(_)
                    | Entity::Question(_)
                    | Entity::Drive(_)
                    | Entity::Trap(_)
                    | Entity::Initiative(_)
                    | Entity::Product(_)
                    | Entity::Research(_)
                    | Entity::Bench(_)
                    | Entity::Architecture(_)
                    | Entity::Pitch(_) => {}
                }
            }
            // Tickets moved or decided since the job was made are no longer its to treat.
            let batch: Vec<minifactory_model::TicketId> = batch
                .into_iter()
                .filter(|id| {
                    tickets.iter().any(|ticket| {
                        ticket.id == *id
                            && ticket.status == minifactory_model::TicketStatus::Triage
                    })
                })
                .collect();
            let files = workspace::triage_pack(&TriageFacts {
                batch: &batch,
                tickets: &tickets,
                missions: &missions,
                deliveries: &deliveries,
                decisions: &decisions,
            })
            .into_iter()
            .map(|file| WorkspaceFile {
                path: file.path,
                content: file.content,
                read_only: file.read_only,
            })
            .collect();
            Ok(Workspace { sync_id, files })
        })
        .await
    }

    /// `workspace`, running `between` after the `syncId` is read and before the entities
    /// are: a test writes there to show the read does not see it.
    pub async fn workspace_pausing(
        &self,
        mission: MissionId,
        role: Role,
        between: impl FnOnce() + Send + 'static,
    ) -> Result<Workspace, Refusal> {
        self.read(move |connection| {
            let tx = connection.unchecked_transaction().map_err(sql)?;
            let sync_id: u64 = tx
                .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                .map_err(sql)?;
            between();
            let rows: Vec<String> = tx
                .prepare_cached("SELECT snapshot FROM entities ORDER BY kind, number")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| row.get(0))?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            let mut snapshot = None;
            let mut milestones = Vec::new();
            let mut decisions = Vec::new();
            let mut tickets = Vec::new();
            let mut questions = Vec::new();
            let mut fixes = Vec::new();
            let mut drives = Vec::new();
            for row in rows {
                match parse::<Entity>("an entity", &row)? {
                    Entity::Mission(found) if found.mission.id == mission => snapshot = Some(found),
                    Entity::Milestone(found) if found.milestone.mission == mission => {
                        milestones.push(found);
                    }
                    Entity::Fix(found) if found.item.mission == mission => fixes.push(found),
                    Entity::Decision(found) => decisions.push(found),
                    Entity::Ticket(found) => tickets.push(found),
                    Entity::Question(found) => questions.push(found),
                    Entity::Drive(found) => drives.push(found),
                    Entity::Mission(_)
                    | Entity::Milestone(_)
                    | Entity::Fix(_)
                    | Entity::Session(_)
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
            let snapshot =
                snapshot.ok_or_else(|| Refusal::not_found(format!("{mission} does not exist")))?;
            milestones.sort_by_key(|found| found.milestone.position);
            // The brief of a round is the findings that opened it, and the merge item.
            fixes.retain(|found| {
                snapshot.round_fixes.contains(&found.item.id)
                    || snapshot.merge_fix == Some(found.item.id)
            });
            // Context entries are files of the mission's base, which the server does not
            // hold: the client that writes the pack adds them.
            let facts = Facts {
                mission: &snapshot,
                milestones: &milestones,
                decisions: &decisions,
                tickets: &tickets,
                questions: &questions,
                fixes: &fixes,
                drives: &drives,
                context: &[],
            };
            let files = workspace::pack(&facts, role)
                .into_iter()
                .map(|file| WorkspaceFile {
                    path: file.path,
                    content: file.content,
                    read_only: file.read_only,
                })
                .collect();
            Ok(Workspace { sync_id, files })
        })
        .await
    }

    pub async fn sync_id(&self) -> Result<u64, Refusal> {
        self.read(|connection| {
            connection
                .prepare_cached("SELECT last FROM sync WHERE one = 1")
                .and_then(|mut statement| statement.query_row([], |row| row.get(0)))
                .map_err(sql)
        })
        .await
    }

    /// The manifest and every snapshot, read in one transaction so they agree. A project
    /// that is importing is not exported: its state is not whole yet.
    pub async fn export_state(&self) -> Result<ExportState, Refusal> {
        self.read(|connection| {
            let tx = connection.unchecked_transaction().map_err(sql)?;
            let importing: u64 = tx
                .query_row("SELECT COUNT(*) FROM import", [], |row| row.get(0))
                .map_err(sql)?;
            if importing != 0 {
                return Err(Refusal::model(
                    "the project is importing: it cannot be exported until the import is finished",
                ));
            }
            let last_sync_id: u64 = tx
                .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                .map_err(sql)?;
            let counters: Vec<(String, u32)> = tx
                .prepare_cached("SELECT kind, last FROM counters ORDER BY kind")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                        .collect()
                })
                .map_err(sql)?;
            let events: u64 = tx
                .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
                .map_err(sql)?;
            let saves: u64 = tx
                .query_row("SELECT COUNT(*) FROM saves", [], |row| row.get(0))
                .map_err(sql)?;
            let drive_files = live_files(&tx, last_sync_id)?.len();
            let settings_rows: Vec<String> = tx
                .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| row.get(0))?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            let rows: Vec<(u64, String)> = tx
                .prepare_cached("SELECT sequence, snapshot FROM entities ORDER BY kind, number")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                        .collect()
                })
                .map_err(sql)?;
            let entities = rows
                .into_iter()
                .map(|(sequence, snapshot)| {
                    parse::<Entity>("an entity", &snapshot)
                        .map(|entity| Versioned { sequence, entity })
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ExportState {
                manifest: ExportManifest {
                    schema: u32::try_from(db::PROJECT.len()).unwrap_or(u32::MAX),
                    last_sync_id,
                    counters: counters.into_iter().collect(),
                    events,
                    entities: u64::try_from(entities.len()).unwrap_or(u64::MAX),
                    saves,
                    drive_files: u64::try_from(drive_files).unwrap_or(u64::MAX),
                    settings: u64::try_from(settings_rows.len()).unwrap_or(u64::MAX),
                    settings_record: crate::judge::fold_settings(&settings_rows)?,
                },
                entities,
            })
        })
        .await
    }

    /// The factory's Settings: the fold of every change, and how many there are.
    /// Every job, oldest first: what the queue holds and what became of the rest.
    pub async fn jobs(&self) -> Result<Vec<JobInfo>, Refusal> {
        self.read(|connection| {
            let rows: Vec<JobRow> = connection
                .prepare_cached(
                    "SELECT id, mission, role,
                            CASE WHEN state = 'queued' AND released = 0 THEN 'held' ELSE state END,
                            needs, session, cost_before + cost_micros, kind
                     FROM jobs ORDER BY id",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                                row.get(6)?,
                                row.get(7)?,
                            ))
                        })?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            // A job made under `manual` is held only while the setting is still `manual`.
            let settings_rows: Vec<String> = connection
                .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| row.get(0))?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            let settings = crate::judge::fold_settings(&settings_rows)?;
            let auto = settings.flow.dispatch == minifactory_model::Dispatch::Auto;
            let auto_triage = settings.flow.triage == minifactory_model::Dispatch::Auto;
            rows.into_iter()
                .map(
                    |(id, mission, role, state, needs, session, cost_micros_usd, kind)| {
                        let automatic = if kind == "triage" { auto_triage } else { auto };
                        let state = if automatic && state == "held" {
                            "queued".to_owned()
                        } else {
                            state
                        };
                        Ok(JobInfo {
                            id,
                            kind: minifactory_model::schedule::JobKind::parse(&kind).ok_or_else(
                                || Refusal::internal(format!("job {id}: kind {kind}")),
                            )?,
                            mission: if mission.is_empty() {
                                None
                            } else {
                                Some(parse("a job's mission", &format!("{mission:?}"))?)
                            },
                            role,
                            state,
                            needs: parse("a job's needs", &needs)?,
                            session: session
                                .map(|session| parse("a job's session", &format!("{session:?}")))
                                .transpose()?,
                            cost_micros_usd,
                        })
                    },
                )
                .collect()
        })
        .await
    }

    /// The pools runners have offered, with the sessions leased on each now.
    pub async fn machines(&self) -> Result<Vec<PoolBusy>, Refusal> {
        self.read(|connection| {
            let rows: Vec<(String, u64, u32)> = connection
                .prepare_cached(
                    "SELECT p.pool, p.seen,
                            (SELECT COUNT(*) FROM jobs j
                             WHERE j.state = 'leased' AND j.runner || ':' || j.pool = p.key)
                     FROM pools p ORDER BY p.key",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            rows.into_iter()
                .map(|(pool, seen, busy)| {
                    Ok(PoolBusy {
                        pool: serde_json::from_str(&pool).map_err(|err| {
                            Refusal::internal(format!("a registered pool cannot be read: {err}"))
                        })?,
                        busy,
                        seen,
                    })
                })
                .collect()
        })
        .await
    }

    /// What the server itself tells the human, oldest first.
    pub async fn inbox(&self) -> Result<Vec<InboxEntry>, Refusal> {
        self.read(|connection| {
            connection
                .prepare_cached("SELECT key, text, created FROM inbox ORDER BY created, key")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| {
                            Ok(InboxEntry {
                                key: row.get(0)?,
                                text: row.get(1)?,
                                created: row.get(2)?,
                            })
                        })?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)
        })
        .await
    }

    pub async fn settings(&self) -> Result<SettingsRead, Refusal> {
        self.read(|connection| {
            let rows: Vec<String> = connection
                .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
                .and_then(|mut statement| {
                    statement
                        .query_map([], |row| row.get(0))?
                        .collect::<Result<_, _>>()
                })
                .map_err(sql)?;
            Ok(SettingsRead {
                sequence: u64::try_from(rows.len()).unwrap_or(u64::MAX),
                settings: crate::judge::fold_settings(&rows)?,
            })
        })
        .await
    }

    /// Whether a research entry can be trusted at `now`, with the project's own periods.
    /// None when the entity is not research. Nothing is stored: the periods are read on
    /// every call, so a change of Settings applies at once.
    pub async fn research_staleness(
        &self,
        id: EntityId,
        now: minifactory_model::Timestamp,
        changed: &minifactory_model::research::Changed,
    ) -> Result<Option<minifactory_model::research::Staleness>, Refusal> {
        let Some(versioned) = self.entity(id).await? else {
            return Ok(None);
        };
        let Entity::Research(research) = versioned.entity else {
            return Ok(None);
        };
        let periods = self.settings().await?.settings.research;
        Ok(Some(research.staleness(now, &periods, changed)))
    }

    /// Up to `limit` events written after the row `after`, and not past `until`, in the
    /// order they were written.
    pub async fn export_events(
        &self,
        after: u64,
        until: u64,
        limit: u32,
    ) -> Result<ExportPage, Refusal> {
        self.read(move |connection| {
            let rows: Vec<EventRow> = connection
                .prepare_cached(
                    "SELECT rowid, sync_id, id, sequence, record, actor, token, time FROM events
                     WHERE rowid > ?1 AND sync_id <= ?2 ORDER BY rowid LIMIT ?3",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map(params![after, until, limit], |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                                row.get(6)?,
                                row.get(7)?,
                            ))
                        })?
                        .collect()
                })
                .map_err(sql)?;
            let done = u32::try_from(rows.len()).is_ok_and(|held| held < limit);
            let next = rows.last().map_or(after, |row| row.0);
            let events = rows
                .into_iter()
                .map(|(_, sync_id, id, sequence, record, actor, token, time)| {
                    Ok(ExportedEvent {
                        sync_id,
                        id: id.parse().map_err(|err: minifactory_model::IdError| {
                            Refusal::internal(err.to_string())
                        })?,
                        sequence,
                        actor: role(&actor)?,
                        token,
                        time,
                        record: parse::<Recorded>(&id, &record)?,
                    })
                })
                .collect::<Result<Vec<_>, Refusal>>()?;
            Ok(ExportPage { events, next, done })
        })
        .await
    }

    /// Every Settings event written up to `until`, in order.
    pub async fn export_settings(&self, until: u64) -> Result<Vec<ExportedSetting>, Refusal> {
        self.read(move |connection| {
            let rows: Vec<(u64, u64, String, String, String, u64)> = connection
                .prepare_cached(
                    "SELECT sync_id, sequence, event, actor, token, time FROM settings_events
                     WHERE sync_id <= ?1 ORDER BY sequence",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([until], |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                            ))
                        })?
                        .collect()
                })
                .map_err(sql)?;
            rows.into_iter()
                .map(|(sync_id, sequence, event, actor, token, time)| {
                    Ok(ExportedSetting {
                        sync_id,
                        sequence,
                        event,
                        actor: role(&actor)?,
                        token,
                        time,
                    })
                })
                .collect()
        })
        .await
    }

    /// The live files of every drive as they were at `until`, each at its newest version
    /// not past it, drive by drive.
    pub async fn export_files(&self, until: u64) -> Result<Vec<ExportedFile>, Refusal> {
        self.read(move |connection| live_files(connection, until))
            .await
    }

    /// The content of the files [`Self::export_files`] lists for `drive`, under their paths.
    pub async fn export_file_bundle(&self, drive: DriveId, until: u64) -> Result<Bundle, Refusal> {
        let listed: Vec<ExportedFile> = self
            .export_files(until)
            .await?
            .into_iter()
            .filter(|file| file.drive == drive)
            .collect();
        let blobs = Arc::clone(&self.blobs);
        tokio::task::spawn_blocking(move || {
            let mut files = Vec::with_capacity(listed.len());
            for file in listed {
                let bytes = blobs
                    .read_file(drive, file.version, &file.path)
                    .map_err(|err| Refusal::internal(err.to_string()))?
                    .ok_or_else(|| {
                        Refusal::internal(format!(
                            "{drive}: {} has no content at version {}",
                            file.path, file.version
                        ))
                    })?;
                files.push(BundleFile {
                    path: file.path,
                    bytes,
                });
            }
            Ok(Bundle { files })
        })
        .await
        .map_err(|err| Refusal::internal(err.to_string()))?
    }

    /// Every save of every drive written up to `until`, drive by drive.
    pub async fn export_saves(&self, until: u64) -> Result<Vec<ExportedSave>, Refusal> {
        self.read(move |connection| {
            let rows: Vec<SaveRow> = connection
                .prepare_cached(
                    "SELECT drive, save, files, bytes, actor, token, time, sync_id, message
                     FROM saves WHERE sync_id <= ?1 ORDER BY drive, save",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([until], |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                                row.get(6)?,
                                row.get(7)?,
                                row.get(8)?,
                            ))
                        })?
                        .collect()
                })
                .map_err(sql)?;
            rows.into_iter()
                .map(
                    |(drive, save, files, bytes, actor, token, time, sync_id, message)| {
                        Ok(ExportedSave {
                            drive: drive.parse().map_err(|err: minifactory_model::IdError| {
                                Refusal::internal(err.to_string())
                            })?,
                            save,
                            files,
                            bytes,
                            actor: role(&actor)?,
                            token,
                            time,
                            sync_id,
                            message,
                        })
                    },
                )
                .collect()
        })
        .await
    }

    pub async fn saves(&self, drive: DriveId) -> Result<Vec<SaveInfo>, Refusal> {
        self.read(move |connection| {
            let rows: Vec<(u64, u64, u64, String, u64, String)> = connection
                .prepare_cached(
                    "SELECT save, files, bytes, actor, time, message FROM saves WHERE drive = ?1
                     ORDER BY save",
                )
                .and_then(|mut statement| {
                    statement
                        .query_map([drive.to_string()], |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                            ))
                        })?
                        .collect()
                })
                .map_err(sql)?;
            rows.into_iter()
                .map(|(save, files, bytes, actor, time, message)| {
                    Ok(SaveInfo {
                        save,
                        files,
                        bytes,
                        actor: role(&actor)?,
                        time,
                        message,
                    })
                })
                .collect()
        })
        .await
    }

    /// The files of one save, or `None` if the drive has no such save.
    pub async fn save_files(&self, drive: DriveId, save: u64) -> Result<Option<Bundle>, Refusal> {
        let recorded = self
            .saves(drive)
            .await?
            .iter()
            .any(|info| info.save == save);
        if !recorded {
            return Ok(None);
        }
        let blobs = Arc::clone(&self.blobs);
        tokio::task::spawn_blocking(move || blobs.read_save(drive, save))
            .await
            .map_err(|err| Refusal::internal(err.to_string()))?
            .map_err(|err| Refusal::internal(err.to_string()))
    }

    pub async fn log(&self, session: SessionId) -> Result<Option<Vec<u8>>, Refusal> {
        let blobs = Arc::clone(&self.blobs);
        tokio::task::spawn_blocking(move || blobs.read_log(session))
            .await
            .map_err(|err| Refusal::internal(err.to_string()))?
            .map_err(|err| Refusal::internal(err.to_string()))
    }
}

/// The files of every drive that are not deleted at `until`, at the newest version not
/// past it.
fn live_files(connection: &Connection, until: u64) -> Result<Vec<ExportedFile>, Refusal> {
    let rows: Vec<(String, String, u64, u64)> = connection
        .prepare_cached(
            "SELECT drive, path, version, size FROM drive_file_versions v
             WHERE version <= ?1 AND deleted = 0
               AND version = (SELECT MAX(version) FROM drive_file_versions
                              WHERE drive = v.drive AND path = v.path AND version <= ?1)
             ORDER BY drive, path",
        )
        .and_then(|mut statement| {
            statement
                .query_map([until], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                })?
                .collect()
        })
        .map_err(sql)?;
    rows.into_iter()
        .map(|(drive, path, version, size)| {
            Ok(ExportedFile {
                drive: drive.parse().map_err(|err: minifactory_model::IdError| {
                    Refusal::internal(err.to_string())
                })?,
                path,
                version,
                size,
            })
        })
        .collect()
}
