//! The client of the project server (DEC-0105, DEC-0109): every read and write of the
//! factory's state is a request to the server of the project, with the caller's token.
//!
//! Entities travel as the model's own serde types. The calls are generic over the
//! model's `Stored` types and go through the protocol's JSON, which names each kind, so
//! this module needs no table of kinds beside the protocol's.

mod cache;
mod error;
mod files;
mod http;
mod load;
mod sync;
mod types;
mod ws;

use std::collections::BTreeMap;

use minifactory_model::stored::{Record, RecordOf, Stored};
use minifactory_model::{
    Board, DeliveryId, Drive, DriveId, EntityId, Group, MilestoneSnapshot, MissionId,
    MissionSnapshot, NumberedId, Role, SessionEvent, SessionId, Setting, TicketId, TicketType,
    Timestamp,
};
use minifactory_protocol::{
    Activate, Allocate, Allocated, Bundle, BundleFile, ChangeSettings, Claim, Claimed, CleanDrive,
    CreateWithDrive, EndSession, EventsAck, EventsBatch, EventsQuery, EventsTable, ExportManifest,
    ExportPage, ExportState, ExportedEvent, ExportedFile, ExportedSave, ExportedSetting,
    FilesAnswer, FilesRestore, Finish, GroupWrite, Kind, Lease, Logged as WireLogged, Numbering,
    PoolBusy, Release, Released, SaveInfo, Saved as WireSaved, SettingsRead, SyncId, Usage,
    Version, Versioned, Written,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub use cache::{Applied, Cache, CacheError, Cached, Pending};
pub use error::ClientError;
pub use files::FilesLink;
pub use load::{Load, LoadError, Loaded, Remote, load_drive};
pub use sync::{Changes, Mutation, Outcome, Sync, SyncConfig, SyncError, cache_path};
pub use types::{BoardRead, Entry, Head, Logged};

use http::Http;

/// A project on a server, reached with one token.
#[derive(Debug, Clone)]
pub struct Client {
    http: Http,
    slug: String,
}

/// The wire name of a kind: the tag its definitions, events and snapshots carry.
fn tag(kind: Kind) -> Result<String, ClientError> {
    match serde_json::to_value(kind) {
        Ok(Value::String(name)) => Ok(name),
        Ok(_) | Err(_) => Err(ClientError::bad("a kind that does not serialize as a name")),
    }
}

fn entity_id<I: NumberedId>(id: I) -> Result<EntityId, ClientError> {
    id.to_string()
        .parse()
        .map_err(|err: minifactory_model::IdError| ClientError::bad(err.to_string()))
}

fn kind_of<I: NumberedId>() -> Kind {
    Kind::of(I::KIND)
}

/// The value under `key` of the JSON object `value`, or a refusal naming what is missing.
fn field(value: &Value, key: &str) -> Result<Value, ClientError> {
    value
        .get(key)
        .cloned()
        .ok_or_else(|| ClientError::bad(format!("an answer without {key:?}")))
}

fn from_value<T: DeserializeOwned>(value: Value) -> Result<T, ClientError> {
    serde_json::from_value(value).map_err(|err| ClientError::bad(err.to_string()))
}

/// The snapshot of an entity answer, as the model's type `S`.
fn snapshot<S: Stored>(entity: &minifactory_protocol::Entity) -> Result<S, ClientError> {
    let value = serde_json::to_value(entity).map_err(|err| ClientError::bad(err.to_string()))?;
    from_value(field(&value, "snapshot")?)
}

/// The record of a history entry, as the model's record of `S`.
fn record<S: Stored>(
    recorded: &minifactory_protocol::Recorded,
) -> Result<RecordOf<S>, ClientError> {
    let value = serde_json::to_value(recorded).map_err(|err| ClientError::bad(err.to_string()))?;
    if let Some(created) = value.get("created") {
        Ok(Record::Created(from_value(field(created, "definition")?)?))
    } else if let Some(event) = value.get("event") {
        Ok(Record::Event(from_value(field(event, "event")?)?))
    } else {
        Err(ClientError::bad(
            "a record that is neither a creation nor an event",
        ))
    }
}

/// The entity `id` as the sync cache holds it: confirmed state with pending writes on top.
pub fn cached<S: Stored>(sync: &Sync, id: S::Id) -> Result<Option<Entry<S>>, ClientError> {
    let found = sync
        .read(entity_id(id)?)
        .map_err(|err| ClientError::bad(err.to_string()))?;
    found.as_ref().map(entry_of::<S>).transpose()
}

/// Every entity of `S`'s kind the sync cache holds, in identifier order.
pub fn cached_all<S: Stored>(sync: &Sync) -> Result<Vec<Entry<S>>, ClientError> {
    let all = sync
        .entities()
        .map_err(|err| ClientError::bad(err.to_string()))?;
    all.iter()
        .filter(|held| held.versioned.entity.id().kind() == <S::Id as NumberedId>::KIND)
        .map(entry_of::<S>)
        .collect()
}

/// The board of `mission` from the entities of its group that the sync cache holds.
pub fn cached_board(sync: &Sync, mission: MissionId) -> Result<BoardRead, ClientError> {
    let Some(found) = cached::<MissionSnapshot>(sync, mission)? else {
        return Err(ClientError::not_found(format!("{mission} does not exist")));
    };
    let mut milestones = Vec::new();
    for id in &found.snapshot.mission.milestones {
        if let Some(entry) = cached::<MilestoneSnapshot>(sync, *id)? {
            milestones.push(entry);
        }
    }
    board_of(mission, found, milestones, cached_all(sync)?)
}

/// The board of `mission`, with the sequence of every entity it was read from.
fn board_of(
    mission: MissionId,
    found: Entry<MissionSnapshot>,
    milestones: Vec<Entry<MilestoneSnapshot>>,
    fixes: Vec<Entry<minifactory_model::FixSnapshot>>,
) -> Result<BoardRead, ClientError> {
    let mut heads: BTreeMap<EntityId, Head> = BTreeMap::new();
    heads.insert(EntityId::Mission(mission), found.head);
    let mut parts = Vec::new();
    for entry in milestones {
        heads.insert(EntityId::Milestone(entry.snapshot.milestone.id), entry.head);
        parts.push(entry.snapshot);
    }
    let mut items = Vec::new();
    for entry in fixes {
        if entry.snapshot.item.mission == mission {
            heads.insert(EntityId::Fix(entry.snapshot.item.id), entry.head);
            items.push(entry.snapshot);
        }
    }
    let board = Board::from_snapshots(found.snapshot, parts, items)
        .map_err(|err| ClientError::bad(err.to_string()))?;
    Ok(BoardRead::new(board, heads))
}

fn entry_of<S: Stored>(held: &Cached) -> Result<Entry<S>, ClientError> {
    Ok(Entry {
        head: Head::new(held.versioned.sequence),
        snapshot: snapshot::<S>(&held.versioned.entity)?,
    })
}

impl Client {
    /// The project `slug` of the server at `url`, reached with `token`.
    pub fn new(url: &str, slug: &str, token: &str) -> Result<Self, ClientError> {
        Ok(Self {
            http: Http::new(url, token)?,
            slug: slug.to_owned(),
        })
    }

    pub fn url(&self) -> &str {
        self.http.url()
    }

    /// A WebSocket to the project for file batches and pages (DEC-0117), opened at the
    /// first use.
    pub fn files_link(&self) -> FilesLink {
        FilesLink::new(self.http.url(), &self.slug, self.http.token())
    }

    fn path(&self, rest: &str) -> String {
        format!("/p/{}/{rest}", self.slug)
    }

    fn post<B: Serialize, T: DeserializeOwned>(
        &self,
        rest: &str,
        body: &B,
    ) -> Result<T, ClientError> {
        let bytes = serde_json::to_vec(body).map_err(|err| ClientError::bad(err.to_string()))?;
        self.http.json(&self.path(rest), Some(bytes))
    }

    fn get<T: DeserializeOwned>(&self, rest: &str) -> Result<T, ClientError> {
        self.http.json(&self.path(rest), None)
    }

    /// Whether the address answers as a Minifactory server: `/health` says `ok`.
    pub fn health(&self) -> Result<(), ClientError> {
        let bytes = self.http.bytes("/health", None)?;
        if bytes.as_slice() == b"ok" {
            Ok(())
        } else {
            Err(ClientError::NotAServer {
                url: self.http.url().to_owned(),
                cause: "/health does not say ok".to_owned(),
            })
        }
    }

    /// Sends a batch of scrubbed events to the project's warehouse. The answer counts
    /// the events written, held already and refused (DEC-0106).
    pub fn events(&self, batch: &EventsBatch) -> Result<EventsAck, ClientError> {
        self.post("events", batch)
    }

    /// Runs `sql` over the project's warehouse on the server, which answers read-only and
    /// within its time limit (DEC-0106).
    pub fn events_query(&self, sql: &str) -> Result<EventsTable, ClientError> {
        self.post(
            "events/query",
            &EventsQuery {
                sql: sql.to_owned(),
            },
        )
    }

    /// The last `syncId` of the project. It also tells whether the server speaks this
    /// client's protocol and whether the token reaches the project.
    pub fn sync_id(&self) -> Result<u64, ClientError> {
        Ok(self.get::<SyncId>("sync_id")?.sync_id)
    }

    /// Hands out the next number of `I`'s kind.
    pub fn allocate<I: NumberedId>(&self) -> Result<I, ClientError> {
        let allocated: Allocated = self.post(
            "allocate",
            &Allocate {
                kind: kind_of::<I>(),
                ticket_type: None,
            },
        )?;
        allocated
            .id
            .to_string()
            .parse()
            .map_err(|err: minifactory_model::IdError| ClientError::bad(err.to_string()))
    }

    /// Hands out the next number of a ticket type: each type has its own counter (DEC-0065).
    pub fn allocate_ticket(&self, ticket_type: TicketType) -> Result<TicketId, ClientError> {
        let allocated: Allocated = self.post(
            "allocate",
            &Allocate {
                kind: Kind::Ticket,
                ticket_type: Some(ticket_type),
            },
        )?;
        allocated
            .id
            .to_string()
            .parse()
            .map_err(|err: minifactory_model::IdError| ClientError::bad(err.to_string()))
    }

    /// The entity `id` and the sequence it was read at, `None` when it does not exist.
    pub fn read<S: Stored>(&self, id: S::Id) -> Result<Option<Entry<S>>, ClientError> {
        let found: Result<Versioned, ClientError> = self.get(&format!("entity/{id}"));
        match found {
            Ok(versioned) => Ok(Some(Entry {
                head: Head::new(versioned.sequence),
                snapshot: snapshot::<S>(&versioned.entity)?,
            })),
            Err(err) if err.is_not_found() => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Every entity of `S`'s kind, in identifier order.
    pub fn read_all<S: Stored>(&self) -> Result<Vec<Entry<S>>, ClientError> {
        let kind = tag(kind_of::<S::Id>())?;
        let all: Vec<Versioned> = self.get(&format!("entities/{kind}"))?;
        all.iter()
            .map(|versioned| {
                Ok(Entry {
                    head: Head::new(versioned.sequence),
                    snapshot: snapshot::<S>(&versioned.entity)?,
                })
            })
            .collect()
    }

    /// The factory's Settings.
    pub fn settings(&self) -> Result<SettingsRead, ClientError> {
        self.get("settings")
    }

    /// A window of the log of a job of a run of `mission`'s change, from line `start`, or
    /// its end without one.
    pub fn run_log(
        &self,
        mission: MissionId,
        run: u64,
        job: &str,
        start: Option<usize>,
        limit: usize,
    ) -> Result<minifactory_model::LogWindow, ClientError> {
        let from = start.map_or_else(String::new, |start| format!("&start={start}"));
        self.get(&format!(
            "runs/{mission}/{run}/log?job={}&limit={limit}{from}",
            http::encode(job)
        ))
    }

    /// The pack of files a session of `role` reads for `mission` (DEC-0115).
    pub fn workspace(
        &self,
        mission: MissionId,
        role: Role,
    ) -> Result<minifactory_protocol::Workspace, ClientError> {
        self.get(&format!("workspace/{mission}/{role}"))
    }

    /// The pack of the triage agent's session, bound to the project (DEC-0114).
    pub fn triage_workspace(&self) -> Result<minifactory_protocol::Workspace, ClientError> {
        self.get("workspace/triage")
    }

    /// The workflow file of a run, as it was at the run's head.
    pub fn run_workflow(
        &self,
        mission: MissionId,
        run: u64,
    ) -> Result<minifactory_protocol::RunWorkflow, ClientError> {
        self.get(&format!("runs/{mission}/{run}/workflow"))
    }

    /// Asks the host, through the server, to run the failed jobs of a run again.
    pub fn rerun(&self, actor: Role, mission: MissionId, run: u64) -> Result<(), ClientError> {
        let body = serde_json::to_vec(&minifactory_protocol::Rerun {
            actor,
            mission,
            run,
        })
        .map_err(|err| ClientError::bad(err.to_string()))?;
        self.http.bytes(&self.path("rerun"), Some(body)).map(|_| ())
    }

    /// The identifiers of `I`'s kind, in order.
    pub fn list<I: NumberedId>(&self) -> Result<Vec<I>, ClientError> {
        let kind = tag(kind_of::<I>())?;
        let all: Vec<Versioned> = self.get(&format!("entities/{kind}"))?;
        all.iter()
            .map(|versioned| {
                versioned
                    .entity
                    .id()
                    .to_string()
                    .parse()
                    .map_err(|err: minifactory_model::IdError| ClientError::bad(err.to_string()))
            })
            .collect()
    }

    /// The sequence an entity is at, `None` when it does not exist.
    pub fn head<I: NumberedId>(&self, id: I) -> Result<Option<Head>, ClientError> {
        let found: Result<Versioned, ClientError> = self.get(&format!("entity/{id}"));
        match found {
            Ok(versioned) => Ok(Some(Head::new(versioned.sequence))),
            Err(err) if err.is_not_found() => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Every record of an entity, oldest first, with who wrote it and when.
    pub fn log<S: Stored>(&self, id: S::Id) -> Result<Vec<Logged<RecordOf<S>>>, ClientError> {
        let logged: Vec<WireLogged> = self.get(&format!("history/{id}"))?;
        logged
            .into_iter()
            .map(|entry| {
                Ok(Logged {
                    head: Head::new(entry.sequence),
                    at: Timestamp::from_unix_seconds(entry.time),
                    actor: Some(entry.actor),
                    token: entry.token,
                    record: record::<S>(&entry.record)?,
                })
            })
            .collect()
    }

    /// The records of an entity, oldest first.
    pub fn history<S: Stored>(&self, id: S::Id) -> Result<Vec<RecordOf<S>>, ClientError> {
        Ok(self
            .log::<S>(id)?
            .into_iter()
            .map(|entry| entry.record)
            .collect())
    }

    /// Writes a creation of `id`, under a number `allocate` handed out, or an event after
    /// `head`. Returns the sequence written.
    pub fn append<S: Stored>(
        &self,
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<Head, ClientError> {
        let kind = tag(kind_of::<S::Id>())?;
        let wrote: Written = match (head, record) {
            (None, Record::Created(definition)) => self.post(
                "create",
                &json!({
                    "actor": actor,
                    "numbering": Numbering::Allocated,
                    "definition": { "kind": kind, "definition": definition },
                }),
            )?,
            (Some(head), Record::Event(event)) => self.post(
                "append",
                &json!({
                    "actor": actor,
                    "id": entity_id(id)?,
                    "sequence": head.sequence(),
                    "event": { "kind": kind, "event": event },
                }),
            )?,
            (None, Record::Event(_)) => {
                return Err(ClientError::bad("an event needs the head it follows"));
            }
            (Some(_), Record::Created(_)) => {
                return Err(ClientError::bad("a creation follows no head"));
            }
        };
        sequence_of(&wrote, entity_id(id)?)
    }

    /// The command `append` would post, for the sync thread to carry: a creation of `id`,
    /// or an event after `head`.
    pub fn append_command<S: Stored>(
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<minifactory_protocol::Command, ClientError> {
        let kind = tag(kind_of::<S::Id>())?;
        let body = match (head, record) {
            (None, Record::Created(definition)) => json!({
                "command": "create",
                "actor": actor,
                "numbering": Numbering::Allocated,
                "definition": { "kind": kind, "definition": definition },
            }),
            (Some(head), Record::Event(event)) => json!({
                "command": "append",
                "actor": actor,
                "id": entity_id(id)?,
                "sequence": head.sequence(),
                "event": { "kind": kind, "event": event },
            }),
            (None, Record::Event(_)) => {
                return Err(ClientError::bad("an event needs the head it follows"));
            }
            (Some(_), Record::Created(_)) => {
                return Err(ClientError::bad("a creation follows no head"));
            }
        };
        from_value(body)
    }

    /// The board of `mission`: the mission, the milestones its plan lists and its fix
    /// items, each with the sequence it was read at.
    pub fn read_board(&self, mission: MissionId) -> Result<BoardRead, ClientError> {
        let Some(found) = self.read::<MissionSnapshot>(mission)? else {
            return Err(ClientError::not_found(format!("{mission} does not exist")));
        };
        let mut milestones = Vec::new();
        for id in &found.snapshot.mission.milestones {
            // A listed milestone that does not exist is left out, so the plan check
            // names it.
            if let Some(entry) = self.read::<MilestoneSnapshot>(*id)? {
                milestones.push(entry);
            }
        }
        let fixes = self.read_all::<minifactory_model::FixSnapshot>()?;
        board_of(mission, found, milestones, fixes)
    }

    /// Writes a group on the board it was decided on, all or none. A change of an entity
    /// that moved since the board was read is refused. Returns the board as written.
    pub fn write_group(
        &self,
        read: &BoardRead,
        group: &Group,
        actor: Role,
    ) -> Result<BoardRead, ClientError> {
        let versions: Vec<Version> = read
            .heads()
            .map(|(id, head)| Version {
                id,
                sequence: head.sequence(),
            })
            .collect();
        let _: Written = self.post(
            "group",
            &GroupWrite {
                actor,
                mission: read.board().mission().mission.id,
                changes: group.clone(),
                read: versions,
            },
        )?;
        self.read_board(read.board().mission().mission.id)
    }

    /// Creates a mission or a session with its drive, both or neither. Returns the
    /// sequences written.
    pub fn create_with_drive(
        &self,
        owner: minifactory_protocol::Definition,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), ClientError> {
        let owner_id = owner.id();
        let wrote: Written = self.post(
            "create_with_drive",
            &CreateWithDrive {
                actor,
                definition: owner,
                drive: drive.clone(),
            },
        )?;
        Ok((
            sequence_of(&wrote, owner_id)?,
            sequence_of(&wrote, EntityId::Drive(drive.id))?,
        ))
    }

    /// Activates the delivery read at `head` and, with `drive`, creates its drive.
    pub fn activate_delivery(
        &self,
        id: DeliveryId,
        head: Head,
        drive: Option<&Drive>,
        actor: Role,
    ) -> Result<(Head, Option<Head>), ClientError> {
        let wrote: Written = self.post(
            "activate",
            &Activate {
                actor,
                id,
                sequence: head.sequence(),
                drive: drive.cloned(),
            },
        )?;
        let drive = drive
            .map(|drive| sequence_of(&wrote, EntityId::Drive(drive.id)))
            .transpose()?;
        Ok((sequence_of(&wrote, EntityId::Delivery(id))?, drive))
    }

    /// Changes one setting. The server refuses any actor but the human, and a fixed gate
    /// set to anything but `human` (DEC-0074).
    pub fn change_settings(&self, setting: Setting, actor: Role) -> Result<(), ClientError> {
        let _: Written = self.post("change_settings", &ChangeSettings { actor, setting })?;
        Ok(())
    }

    /// Asks the server to release the held jobs of these missions, or the triage job, and
    /// say where each waits. Nothing is started by the answer.
    pub fn release(&self, release: &Release) -> Result<Released, ClientError> {
        self.post("release", release)
    }

    /// A runner asks for a job it can run: the job and the token that writes for it, or
    /// nothing when none fits its offer. Only a runner's token claims.
    pub fn claim(&self, claim: &Claim) -> Result<Option<Claimed>, ClientError> {
        self.post("claim", claim)
    }

    /// What the server tells the human of this project, such as a job no pool can take.
    pub fn inbox(&self) -> Result<Vec<minifactory_protocol::InboxEntry>, ClientError> {
        self.get("inbox")
    }

    /// Renews the lease of `job` and reports what its session used so far. Only the job's
    /// own token does.
    pub fn heartbeat(&self, job: u64, usage: &Usage) -> Result<Lease, ClientError> {
        self.post(&format!("jobs/{job}/heartbeat"), usage)
    }

    /// Ends `job` with its session and log, in one write. Only the job's own token does.
    pub fn finish(&self, job: u64, finish: &Finish, log: &[u8]) -> Result<(), ClientError> {
        let command =
            serde_json::to_vec(finish).map_err(|err| ClientError::bad(err.to_string()))?;
        let body = Bundle {
            files: vec![
                BundleFile {
                    path: "command".to_owned(),
                    bytes: command,
                },
                BundleFile {
                    path: "log".to_owned(),
                    bytes: log.to_vec(),
                },
            ],
        }
        .encode()
        .map_err(|err| ClientError::bad(err.to_string()))?;
        let _: Value = self
            .http
            .json(&self.path(&format!("jobs/{job}/finish")), Some(body))?;
        Ok(())
    }

    /// Gives the lease of `job` back, so another runner can take it. Only the job's own
    /// token does.
    pub fn give_back(&self, job: u64) -> Result<(), ClientError> {
        let _: Value = self
            .http
            .json(&self.path(&format!("jobs/{job}/return")), Some(Vec::new()))?;
        Ok(())
    }

    /// Every job of the project, oldest first: the queue and what became of the rest.
    pub fn jobs(&self) -> Result<Vec<Value>, ClientError> {
        self.get("jobs")
    }

    /// The pools runners have offered this project, with the sessions busy in each.
    pub fn machines(&self) -> Result<Vec<PoolBusy>, ClientError> {
        self.get("machines")
    }

    /// Cleans the drive read at `head`: the server checks the rules of DEC-0014 again.
    pub fn clean_drive(
        &self,
        id: DriveId,
        head: Head,
        at: Timestamp,
        actor: Role,
    ) -> Result<Head, ClientError> {
        let wrote: Written = self.post(
            "clean_drive",
            &CleanDrive {
                actor,
                id,
                sequence: head.sequence(),
                at,
            },
        )?;
        sequence_of(&wrote, EntityId::Drive(id))
    }

    /// Ends the session read at `head` and keeps `log` as its log, in one write.
    pub fn end_session(
        &self,
        id: SessionId,
        head: Head,
        event: SessionEvent,
        log: &[u8],
        actor: Role,
        log_actor: Role,
    ) -> Result<Head, ClientError> {
        let command = serde_json::to_vec(&EndSession {
            actor,
            id,
            sequence: head.sequence(),
            event,
            log_actor,
        })
        .map_err(|err| ClientError::bad(err.to_string()))?;
        let body = Bundle {
            files: vec![
                minifactory_protocol::BundleFile {
                    path: "command".to_owned(),
                    bytes: command,
                },
                minifactory_protocol::BundleFile {
                    path: "log".to_owned(),
                    bytes: log.to_vec(),
                },
            ],
        }
        .encode()
        .map_err(|err| ClientError::bad(err.to_string()))?;
        let wrote: Written = self.http.json(&self.path("end_session"), Some(body))?;
        sequence_of(&wrote, EntityId::Session(id))
    }

    /// The log kept for a session, `None` when it has none.
    pub fn read_log(&self, id: SessionId) -> Result<Option<Vec<u8>>, ClientError> {
        match self.http.bytes(&self.path(&format!("logs/{id}")), None) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.is_not_found() => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Appends `bytes` to the log of a session. Returns the log's size.
    pub fn append_log(&self, id: SessionId, bytes: &[u8], actor: Role) -> Result<u64, ClientError> {
        let answer: Value = self.http.json(
            &self.path(&format!("logs/{id}?actor={actor}")),
            Some(bytes.to_vec()),
        )?;
        answer
            .get("bytes")
            .and_then(Value::as_u64)
            .ok_or_else(|| ClientError::bad("an answer without the size of the log"))
    }

    /// The saves of a drive, oldest first.
    pub fn drive_saves(&self, id: DriveId) -> Result<Vec<SaveInfo>, ClientError> {
        self.get(&format!("drives/{id}/saves"))
    }

    /// The files of save number `save` of a drive.
    pub fn drive_files(&self, id: DriveId, save: u64) -> Result<Bundle, ClientError> {
        let bytes = self
            .http
            .bytes(&self.path(&format!("drives/{id}/saves/{save}")), None)?;
        Bundle::decode(&bytes).map_err(|err| ClientError::bad(err.to_string()))
    }

    /// Saves the files the drive holds on the server now as its next save (DEC-0117).
    pub fn save_drive_files(
        &self,
        id: DriveId,
        actor: Role,
        message: &str,
    ) -> Result<SaveInfo, ClientError> {
        let saved: WireSaved = self.http.json(
            &self.path(&format!(
                "drives/{id}/files/save?actor={actor}&message={}",
                http::encode(message)
            )),
            Some(Vec::new()),
        )?;
        Ok(saved.save)
    }

    /// Brings the drive back to save `save` as ordinary file changes. `since` is the
    /// `syncId` this session last applied: a file changed by someone else after it is
    /// merged or kept as a copy, never overwritten. `batch` makes a retry write once.
    pub fn restore_drive_files(
        &self,
        id: DriveId,
        restore: &FilesRestore,
    ) -> Result<FilesAnswer, ClientError> {
        self.http.json(
            &self.path(&format!(
                "drives/{id}/files/restore?actor={}&batch={}&session={}&save={}&since={}",
                restore.actor,
                http::encode(&restore.batch),
                restore.session,
                restore.save,
                restore.since
            )),
            Some(Vec::new()),
        )
    }

    /// Saves `files` as the next save of a drive, written as `actor`. With `expected`, the
    /// save the writer last restored (0: none), a drive that moved since is refused.
    pub fn save_drive(
        &self,
        id: DriveId,
        files: &Bundle,
        actor: Role,
        message: &str,
        expected: Option<u64>,
    ) -> Result<SaveInfo, ClientError> {
        let body = files
            .encode()
            .map_err(|err| ClientError::bad(err.to_string()))?;
        let saved: WireSaved = self.http.json(
            &self.path(&format!(
                "drives/{id}/saves?actor={actor}&message={}{}",
                http::encode(message),
                expected.map_or_else(String::new, |save| format!("&expected={save}"))
            )),
            Some(body),
        )?;
        Ok(saved.save)
    }
}

impl Client {
    /// The manifest of the project and every snapshot, as of one `syncId`.
    pub fn export_state(&self) -> Result<ExportState, ClientError> {
        self.get("export/state")
    }

    /// The page of events written after the row `after`, none past `until`.
    pub fn export_events(&self, after: u64, until: u64) -> Result<ExportPage, ClientError> {
        self.get(&format!("export/events?after={after}&until={until}"))
    }

    /// Every save of every drive written up to `until`.
    pub fn export_saves(&self, until: u64) -> Result<Vec<ExportedSave>, ClientError> {
        self.get(&format!("export/saves?until={until}"))
    }

    /// The live files of every drive as of `until`, each at its version.
    pub fn export_files(&self, until: u64) -> Result<Vec<ExportedFile>, ClientError> {
        self.get(&format!("export/files?until={until}"))
    }

    /// The content of `drive`'s files that [`Self::export_files`] lists, under their paths.
    pub fn export_file_bundle(&self, drive: DriveId, until: u64) -> Result<Bundle, ClientError> {
        let bytes = self.http.bytes(
            &self.path(&format!("export/files/{drive}?until={until}")),
            None,
        )?;
        Bundle::decode(&bytes).map_err(|err| ClientError::bad(err.to_string()))
    }

    /// Every Settings event written up to `until`.
    pub fn export_settings(&self, until: u64) -> Result<Vec<ExportedSetting>, ClientError> {
        self.get(&format!("export/settings?until={until}"))
    }

    fn import_step<B: Serialize>(&self, rest: &str, body: &B) -> Result<(), ClientError> {
        self.post::<_, Value>(&format!("import/{rest}"), body)
            .map(drop)
    }

    /// Starts an import into this project, or starts over one that stopped. The project
    /// must be empty or importing, and the token the owner's.
    pub fn import_begin(&self, manifest: &ExportManifest) -> Result<(), ClientError> {
        self.import_step("begin", manifest)
    }

    pub fn import_events(&self, events: &[ExportedEvent]) -> Result<(), ClientError> {
        self.import_step("events", &events)
    }

    pub fn import_settings(&self, rows: &[ExportedSetting]) -> Result<(), ClientError> {
        self.import_step("settings", &rows)
    }

    /// One save of a drive, written under its number with the actor and time it had.
    pub fn import_save(&self, meta: &ExportedSave, files: &Bundle) -> Result<(), ClientError> {
        let mut sent = vec![BundleFile {
            path: "meta".to_owned(),
            bytes: serde_json::to_vec(meta).map_err(|err| ClientError::bad(err.to_string()))?,
        }];
        sent.extend(files.files.iter().map(|file| BundleFile {
            path: format!("files/{}", file.path),
            bytes: file.bytes.clone(),
        }));
        let body = Bundle { files: sent }
            .encode()
            .map_err(|err| ClientError::bad(err.to_string()))?;
        self.http
            .json::<Value>(&self.path("import/save"), Some(body))
            .map(drop)
    }

    /// The live files of a drive, each under the version it had.
    pub fn import_files(
        &self,
        drive: DriveId,
        files: &[ExportedFile],
        content: &Bundle,
    ) -> Result<(), ClientError> {
        let mut sent = vec![BundleFile {
            path: "meta".to_owned(),
            bytes: serde_json::to_vec(files).map_err(|err| ClientError::bad(err.to_string()))?,
        }];
        sent.extend(content.files.iter().map(|file| BundleFile {
            path: format!("files/{}", file.path),
            bytes: file.bytes.clone(),
        }));
        let body = Bundle { files: sent }
            .encode()
            .map_err(|err| ClientError::bad(err.to_string()))?;
        self.http
            .json::<Value>(&self.path(&format!("import/files/{drive}")), Some(body))
            .map(drop)
    }

    pub fn import_log(&self, session: SessionId, bytes: &[u8]) -> Result<(), ClientError> {
        self.http
            .json::<Value>(
                &self.path(&format!("import/log/{session}")),
                Some(bytes.to_vec()),
            )
            .map(drop)
    }

    /// The final check: the project opens if its snapshots are exactly `snapshots`.
    pub fn import_finish(&self, snapshots: &[Versioned]) -> Result<(), ClientError> {
        self.import_step("finish", &snapshots)
    }
}

/// The sequence an entity was written at in `wrote`.
fn sequence_of(wrote: &Written, id: EntityId) -> Result<Head, ClientError> {
    wrote
        .entities
        .iter()
        .find(|versioned| versioned.entity.id() == id)
        .map(|versioned| Head::new(versioned.sequence))
        .ok_or_else(|| ClientError::bad(format!("an answer that does not name {id}")))
}
