//! The factory's state as the commands see it: a repository for the code and the
//! project's server for everything else (DEC-0109).
//!
//! [`Store`] holds both. What works on the code (worktrees, the base, the content hash)
//! is the code store's, reached through `Deref`; every read and write of state, drives
//! and logs included, is a request to the server with the caller's token. The method
//! names are the ones the commands called when the state was in git refs, so a command
//! reads as it did.

use std::collections::BTreeMap;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use minifactory_model::stored::{RecordOf, Stored};
use minifactory_model::{
    BoundState, Drive, DriveEntry, DriveId, FixSnapshot, Group, Initiative, InitiativeId, Mission,
    MissionId, MissionSnapshot, NumberedId, Role, Scope, Session, SessionEvent, SessionId,
    Timestamp,
};
use minifactory_protocol::{Bundle, BundleFile, Definition, Refusal};

pub use crate::client::{BoardRead, Entry, Head, Logged};
use crate::client::{Client, ClientError, Outcome, Sync};
use crate::connection::{self, ProjectUrl, SERVER_KEY};

pub use minifactory_store::{MissionWorktree, Removal, StoreError, fit_folder};

impl From<ClientError> for StoreError {
    fn from(err: ClientError) -> Self {
        match err {
            ClientError::Refused(Refusal::Moved {
                id,
                expected,
                current,
            }) => StoreError::Conflict {
                reference: id.to_string(),
                expected: Some(expected),
                actual: Some(current),
            },
            ClientError::Refused(Refusal::NotFound { message }) => {
                StoreError::Missing { reference: message }
            }
            ClientError::Refused(_)
            | ClientError::Unreachable { .. }
            | ClientError::NotAServer { .. }
            | ClientError::Bad(_) => StoreError::Server {
                message: err.to_string(),
            },
        }
    }
}

/// How long a write through the sync thread waits for the server's answer.
const CONFIRMATION: std::time::Duration = std::time::Duration::from_secs(30);

/// How much a drive's content holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveSize {
    pub files: usize,
    pub bytes: u64,
}

/// What a save did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saved {
    /// The save the drive is at.
    pub head: Head,
    /// Whether a save was made: a folder equal to the last save makes none.
    pub written: bool,
    pub size: DriveSize,
}

/// One save of a drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveSave {
    pub head: Head,
    pub at: Timestamp,
    pub message: String,
    pub role: Option<Role>,
}

/// What a folder holds that a save does not, by path, each list sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub removed: Vec<String>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.modified.is_empty() && self.removed.is_empty()
    }
}

/// What came of keeping a session's log with its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogKept {
    Kept,
    /// The file was missing or empty: the end is recorded alone.
    Nothing,
    /// The file exists but could not be read: the end is recorded alone.
    Unreadable {
        file: PathBuf,
        cause: String,
    },
}

/// The identifiers of one kind. The server lists what it holds, so nothing in a listing
/// is a ref that names no entity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing<I> {
    pub ids: Vec<I>,
}

impl<I: PartialEq, const N: usize> PartialEq<[I; N]> for Listing<I> {
    fn eq(&self, other: &[I; N]) -> bool {
        self.ids == other
    }
}

/// A repository and the project server it is a project of.
pub struct Store {
    code: minifactory_store::Store,
    client: Result<Client, String>,
    /// The sync thread, for a long-lived process: writes of events then go through the
    /// cache as pending and wait for the server's answer. A short command has none, since
    /// a connection and a bootstrap would cost more than the one request it replaces.
    sync: Option<Sync>,
    /// A long-lived view: reads come from the sync cache, and a write returns once it is
    /// pending there, its answer told by the sync thread.
    live: bool,
}

impl Deref for Store {
    type Target = minifactory_store::Store;

    fn deref(&self) -> &Self::Target {
        &self.code
    }
}

/// The client of the project a repository records, or why there is none.
fn client_of(code: &minifactory_store::Store) -> Result<Client, String> {
    let recorded = code
        .config_value(SERVER_KEY)
        .map_err(|err| err.to_string())?
        .ok_or_else(|| {
            "this repository is not a project of a server: run minifactory project add <url>"
                .to_owned()
        })?;
    let url = ProjectUrl::parse(&recorded).map_err(|err| err.to_string())?;
    let token = connection::token_for(&url.server).map_err(|err| err.to_string())?;
    Client::new(&url.server, &url.project, &token).map_err(|err| err.to_string())
}

impl Store {
    /// Opens the repository at `path`, its working tree or its git directory.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let code = minifactory_store::Store::open(path)?;
        let client = client_of(&code);
        Ok(Self {
            code,
            client,
            sync: None,
            live: false,
        })
    }

    /// Opens the repository that holds `dir`, looking in its parents as git does.
    pub fn discover(dir: impl AsRef<Path>) -> Result<Self, StoreError> {
        let code = minifactory_store::Store::discover(dir)?;
        let client = client_of(&code);
        Ok(Self {
            code,
            client,
            sync: None,
            live: false,
        })
    }

    /// This repository, with `client` as its server whatever its config records.
    #[must_use]
    pub fn connected(code: minifactory_store::Store, client: Client) -> Self {
        Self {
            code,
            client: Ok(client),
            sync: None,
            live: false,
        }
    }

    /// The same repository on another server or with another token.
    #[must_use]
    pub fn with_client(mut self, client: Client) -> Self {
        self.client = Ok(client);
        self
    }

    /// The same repository, writing events through `sync`.
    #[must_use]
    pub fn with_sync(mut self, sync: Sync) -> Self {
        self.sync = Some(sync);
        self
    }

    /// The same repository for a view that stays open: reads of entities are answered by
    /// the cache of `sync` and writes are not waited for, so the screen shows them pending
    /// until their delta (DEC-0105). What the cache does not hold (drives, logs, settings)
    /// is still asked of the server.
    #[must_use]
    pub fn live(mut self, sync: Sync) -> Self {
        self.sync = Some(sync);
        self.live = true;
        self
    }

    /// Whether this store reads the cache of a view that stays open.
    pub fn is_live(&self) -> bool {
        self.live && self.sync.is_some()
    }

    /// The same repository on a sync thread of its own, its cache under `data`, for the
    /// groups `groups`.
    pub fn synced(
        self,
        data: &Path,
        groups: Vec<minifactory_protocol::SyncGroup>,
    ) -> Result<Self, StoreError> {
        let recorded = self
            .code
            .config_value(SERVER_KEY)?
            .ok_or_else(|| StoreError::Server {
                message: "this repository is not a project of a server".to_owned(),
            })?;
        let server = |message: String| StoreError::Server { message };
        let url = ProjectUrl::parse(&recorded).map_err(|err| server(err.to_string()))?;
        let token = connection::token_for(&url.server).map_err(|err| server(err.to_string()))?;
        let cache = crate::client::cache_path(data, &url.server, &url.project);
        let config =
            crate::client::SyncConfig::new(&url.server, &url.project, &token, cache, groups);
        let sync = Sync::start(config).map_err(|err| server(err.to_string()))?;
        Ok(self.live(sync))
    }

    /// The sync thread, if this process runs one.
    pub fn sync(&self) -> Option<&Sync> {
        self.sync.as_ref()
    }

    /// The client of the project's server.
    pub fn client(&self) -> Result<&Client, StoreError> {
        self.client.as_ref().map_err(|message| StoreError::Server {
            message: message.clone(),
        })
    }

    /// Hands out the next number of `I`'s kind.
    pub fn allocate<I: NumberedId>(&self, _actor: Role) -> Result<I, StoreError> {
        Ok(self.client()?.allocate::<I>()?)
    }

    /// Hands out the next number of a ticket type.
    pub fn allocate_ticket(
        &self,
        _actor: Role,
        ticket_type: minifactory_model::TicketType,
    ) -> Result<minifactory_model::TicketId, StoreError> {
        Ok(self.client()?.allocate_ticket(ticket_type)?)
    }

    /// The sync thread when reads are the cache's.
    fn cache(&self) -> Option<&Sync> {
        self.sync.as_ref().filter(|_| self.live)
    }

    pub fn read<S: Stored>(&self, id: S::Id) -> Result<Option<Entry<S>>, StoreError> {
        if let Some(sync) = self.cache() {
            return Ok(crate::client::cached::<S>(sync, id)?);
        }
        Ok(self.client()?.read::<S>(id)?)
    }

    pub fn head<I: NumberedId>(&self, id: I) -> Result<Option<Head>, StoreError> {
        if let Some(sync) = self.cache() {
            let found = sync
                .read(
                    id.to_string()
                        .parse()
                        .map_err(|err: minifactory_model::IdError| StoreError::Server {
                            message: err.to_string(),
                        })?,
                )
                .map_err(|err| StoreError::Server {
                    message: err.to_string(),
                })?;
            return Ok(found.map(|held| Head::new(held.versioned.sequence)));
        }
        Ok(self.client()?.head(id)?)
    }

    pub fn history<S: Stored>(&self, id: S::Id) -> Result<Vec<RecordOf<S>>, StoreError> {
        Ok(self.client()?.history::<S>(id)?)
    }

    pub fn log<S: Stored>(&self, id: S::Id) -> Result<Vec<Logged<RecordOf<S>>>, StoreError> {
        Ok(self.client()?.log::<S>(id)?)
    }

    /// When the write that made `id` reach `head` was made, by the server's clock.
    pub fn written_at<S: Stored>(&self, id: S::Id, head: Head) -> Result<Timestamp, StoreError> {
        self.log::<S>(id)?
            .into_iter()
            .find(|logged| logged.head == head)
            .map(|logged| logged.at)
            .ok_or_else(|| StoreError::Missing {
                reference: format!("{id} at {head}"),
            })
    }

    pub fn list<I: NumberedId>(&self) -> Result<Listing<I>, StoreError> {
        if let Some(sync) = self.cache() {
            let all = sync.entities().map_err(|err| StoreError::Server {
                message: err.to_string(),
            })?;
            let mut ids = Vec::new();
            for held in all
                .iter()
                .filter(|held| held.versioned.entity.id().kind() == I::KIND)
            {
                ids.push(held.versioned.entity.id().to_string().parse().map_err(
                    |err: minifactory_model::IdError| StoreError::Server {
                        message: err.to_string(),
                    },
                )?);
            }
            return Ok(Listing { ids });
        }
        Ok(Listing {
            ids: self.client()?.list::<I>()?,
        })
    }

    /// Every entity of `S`'s kind, in one request.
    pub fn read_all<S: Stored>(&self) -> Result<Vec<Entry<S>>, StoreError> {
        if let Some(sync) = self.cache() {
            return Ok(crate::client::cached_all::<S>(sync)?);
        }
        Ok(self.client()?.read_all::<S>()?)
    }

    /// The factory's Settings.
    pub fn settings(&self) -> Result<minifactory_model::Settings, StoreError> {
        Ok(self.client()?.settings()?.settings)
    }

    pub fn read_board(&self, mission: MissionId) -> Result<BoardRead, StoreError> {
        if let Some(sync) = self.cache() {
            return Ok(crate::client::cached_board(sync, mission)?);
        }
        Ok(self.client()?.read_board(mission)?)
    }

    pub fn fixes_of(&self, mission: MissionId) -> Result<Vec<Entry<FixSnapshot>>, StoreError> {
        Ok(self
            .read_all::<FixSnapshot>()?
            .into_iter()
            .filter(|entry| entry.snapshot.item.mission == mission)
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
    ) -> Result<Head, StoreError> {
        let Some(sync) = &self.sync else {
            return Ok(self.client()?.append::<S>(id, head, record, actor)?);
        };
        let command = Client::append_command::<S>(id, head, record, actor)?;
        let written = head.map_or(1, |head| head.sequence().saturating_add(1));
        let write = sync.write(command).map_err(|err| StoreError::Server {
            message: err.to_string(),
        })?;
        if self.live {
            // The screen shows the write pending and learns its fate from the sync thread.
            return Ok(Head::new(written));
        }
        match write.wait(CONFIRMATION) {
            Outcome::Confirmed => Ok(Head::new(written)),
            Outcome::Refused(refusal) => Err(ClientError::Refused(refusal).into()),
            // Still queued, and sent when the connection returns: the caller must not
            // submit it again.
            Outcome::Pending => Err(StoreError::Server {
                message: "the write is queued, not yet answered by the server; it is sent when \
                          the connection returns, do not repeat it"
                    .to_owned(),
            }),
        }
    }

    pub fn write_group(
        &self,
        read: &BoardRead,
        group: &Group,
        actor: Role,
    ) -> Result<BoardRead, StoreError> {
        Ok(self.client()?.write_group(read, group, actor)?)
    }

    /// Creates a mission and its own drive, both or neither.
    pub fn create_mission_with_drive(
        &self,
        mission: &Mission,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        Ok(self
            .client()?
            .create_with_drive(Definition::Mission(mission.clone()), drive, actor)?)
    }

    /// Creates a session and its own drive, both or neither.
    pub fn create_session_with_drive(
        &self,
        session: &Session,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        Ok(self
            .client()?
            .create_with_drive(Definition::Session(session.clone()), drive, actor)?)
    }

    /// Activates initiative `id` read at `head` and, with `drive`, creates its drive.
    pub fn activate_initiative(
        &self,
        id: InitiativeId,
        head: Head,
        drive: Option<&Drive>,
        actor: Role,
    ) -> Result<(Head, Option<Head>), StoreError> {
        Ok(self.client()?.activate_initiative(id, head, drive, actor)?)
    }

    /// Records the end `event` of session `id`, which must follow `head`, and keeps the
    /// log in `file` as its log, in one write (DEC-0044).
    pub fn end_session_with_log(
        &self,
        id: SessionId,
        head: Head,
        event: SessionEvent,
        file: &Path,
        actor: Role,
        log_actor: Role,
    ) -> Result<(Head, LogKept), StoreError> {
        if !matches!(event, SessionEvent::Ended { .. }) {
            return Err(StoreError::Server {
                message: format!("{id}: only the end of a session is written with its log"),
            });
        }
        let (log, kept) = match std::fs::read(file) {
            Ok(bytes) if bytes.is_empty() => (Vec::new(), LogKept::Nothing),
            Ok(bytes) => (bytes, LogKept::Kept),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                (Vec::new(), LogKept::Nothing)
            }
            Err(err) => (
                Vec::new(),
                LogKept::Unreadable {
                    file: file.to_path_buf(),
                    cause: err.to_string(),
                },
            ),
        };
        let new = self
            .client()?
            .end_session(id, head, event, &log, actor, log_actor)?;
        Ok((new, kept))
    }

    /// Keeps `bytes` as the log of session `id`, written as the session's role.
    pub fn write_log(&self, id: SessionId, bytes: &[u8], actor: Role) -> Result<(), StoreError> {
        self.client()?.append_log(id, bytes, actor)?;
        Ok(())
    }

    /// The log kept for session `id`, `None` when it has none.
    pub fn read_log(&self, id: SessionId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.client()?.read_log(id)?)
    }

    /// The drive `id`, or the error that says it does not exist.
    fn drive(&self, id: DriveId) -> Result<Drive, StoreError> {
        self.read::<Drive>(id)?
            .map(|entry| entry.snapshot)
            .ok_or_else(|| StoreError::Missing {
                reference: id.to_string(),
            })
    }

    /// The drive of scope `initiative` that names `id`: the lowest identifier when
    /// several do, a cleaned one included.
    pub fn initiative_drive(&self, id: InitiativeId) -> Result<Option<DriveId>, StoreError> {
        Ok(self
            .read_all::<Drive>()?
            .into_iter()
            .filter(|entry| entry.snapshot.initiative == Some(id))
            .map(|entry| entry.snapshot.id)
            .min())
    }

    /// The drive of scope `project` with the lowest identifier.
    pub fn project_drive(&self) -> Result<Option<DriveId>, StoreError> {
        Ok(self
            .read_all::<Drive>()?
            .into_iter()
            .filter(|entry| entry.snapshot.scope == Scope::Project)
            .map(|entry| entry.snapshot.id)
            .min())
    }

    /// The drives of scope `session` whose session belongs to `mission`, in identifier
    /// order, a cleaned one included.
    pub fn session_drives(&self, mission: MissionId) -> Result<Vec<DriveId>, StoreError> {
        let sessions: BTreeMap<SessionId, Option<MissionId>> = self
            .read_all::<Session>()?
            .into_iter()
            .map(|entry| (entry.snapshot.id, entry.snapshot.mission))
            .collect();
        let mut found: Vec<DriveId> = self
            .read_all::<Drive>()?
            .into_iter()
            .filter(|entry| entry.snapshot.scope == Scope::Session)
            .filter(|entry| {
                entry
                    .snapshot
                    .session
                    .and_then(|session| sessions.get(&session))
                    == Some(&Some(mission))
            })
            .map(|entry| entry.snapshot.id)
            .collect();
        found.sort();
        Ok(found)
    }

    /// The saves of drive `id`, oldest first. Save 0 is the content before the first.
    pub fn drive_history(&self, id: DriveId) -> Result<Vec<DriveSave>, StoreError> {
        Ok(self
            .client()?
            .drive_saves(id)?
            .into_iter()
            .map(|save| DriveSave {
                head: Head::new(save.save),
                at: Timestamp::from_unix_seconds(save.time),
                message: save.message,
                role: Some(save.actor),
            })
            .collect())
    }

    /// The save a drive is at, `None` when it was never saved.
    pub fn drive_head(&self, id: DriveId) -> Result<Option<Head>, StoreError> {
        Ok(self.drive_history(id)?.last().map(|save| save.head))
    }

    pub fn drive_size(&self, id: DriveId) -> Result<Option<DriveSize>, StoreError> {
        Ok(self
            .client()?
            .drive_saves(id)?
            .last()
            .map(|save| DriveSize {
                files: usize::try_from(save.files).unwrap_or(usize::MAX),
                bytes: save.bytes,
            }))
    }

    /// The drive `id`, once it exists, `role` may read it and it is not cleaned.
    fn readable_drive(&self, id: DriveId, role: Role) -> Result<Drive, StoreError> {
        let drive = self.drive(id)?;
        if !drive.may_restore(role) {
            return Err(StoreError::DriveRefused {
                drive: id,
                role,
                action: "read",
                rule: format!(
                    "its readers are {}, and the human reads it too",
                    match &drive.readers {
                        minifactory_model::Readers::Everyone => "everyone".to_owned(),
                        minifactory_model::Readers::Only(only) if only.is_empty() =>
                            "nobody".to_owned(),
                        minifactory_model::Readers::Only(only) => only
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", "),
                    }
                ),
            });
        }
        if let Some(at) = drive.cleaned {
            return Err(StoreError::DriveCleaned { drive: id, at });
        }
        Ok(drive)
    }

    /// The drive `id` and its history, read once, for `role`.
    pub fn drive_read(&self, id: DriveId, role: Role) -> Result<DriveRead<'_>, StoreError> {
        self.readable_drive(id, role)?;
        Ok(DriveRead {
            store: self,
            id,
            history: self.drive_history(id)?,
        })
    }

    /// Every file of save number `save` of drive `id`, with its bytes, sorted by path, as
    /// `role` may read them. Save 0 holds no file.
    pub fn drive_save_files(
        &self,
        id: DriveId,
        save: usize,
        role: Role,
    ) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        let drive = self.readable_drive(id, role)?;
        self.judged_files(&drive, id, save)
    }

    /// The files of a save, refused when the drive's caps, lowered since, no longer fit
    /// them.
    fn judged_files(
        &self,
        drive: &Drive,
        id: DriveId,
        save: usize,
    ) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        let files = self.save_files(id, save)?;
        let entries: Vec<DriveEntry> = files
            .iter()
            .map(|(path, bytes)| DriveEntry::file(path.clone(), bytes))
            .collect();
        let issues = drive.content_issues(&entries);
        if !issues.is_empty() {
            return Err(StoreError::DriveContent {
                what: format!("{id} at save {save} cannot be restored"),
                issues,
            });
        }
        Ok(files)
    }

    fn save_files(&self, id: DriveId, save: usize) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        if save == 0 {
            return Ok(Vec::new());
        }
        let saves = self.client()?.drive_saves(id)?.len();
        if save > saves {
            return Err(StoreError::NoSuchSave {
                drive: id,
                save,
                saves,
            });
        }
        let bundle = self.client()?.drive_files(id, save as u64)?;
        let mut files: Vec<(String, Vec<u8>)> = bundle
            .files
            .into_iter()
            .map(|file| (file.path, file.bytes))
            .collect();
        files.sort();
        Ok(files)
    }

    /// Saves `folder` as the content of drive `id`, as `role`. `expected` is the save the
    /// folder was restored at (`None`: nothing was restored); a drive that moved since is
    /// refused with nothing written, since a drive has one writer at a time and nothing
    /// is merged (DEC-0004). The folder is then judged by the drive's layout and caps,
    /// every issue named. A folder equal to the last save makes no save.
    pub fn save_drive(
        &self,
        id: DriveId,
        folder: &Path,
        role: Role,
        expected: Option<Head>,
        message: &str,
    ) -> Result<Saved, StoreError> {
        // A drive never saved restores at save 0: the same as nothing restored.
        let expected = expected.filter(|head| head.sequence() != 0);
        let drive = self.drive(id)?;
        if let Some(at) = drive.cleaned {
            return Err(StoreError::DriveCleaned { drive: id, at });
        }
        if !drive.may_save(role) {
            return Err(StoreError::DriveRefused {
                drive: id,
                role,
                action: "save",
                rule: "only its writers and the human save it".to_owned(),
            });
        }
        let actual = self.drive_head(id)?;
        if actual != expected {
            return Err(StoreError::DriveMoved {
                reference: id.to_string(),
                expected: expected.map(Head::sequence),
                actual: actual.map(Head::sequence),
            });
        }
        let read = minifactory_store::read_folder(folder, &drive.caps().limits())?;
        let entries: Vec<DriveEntry> = read.iter().map(|file| file.entry.clone()).collect();
        let issues = drive.content_issues(&entries);
        if !issues.is_empty() {
            return Err(StoreError::DriveContent {
                what: id.to_string(),
                issues,
            });
        }
        let files: BTreeMap<String, Vec<u8>> = read
            .into_iter()
            .map(|file| (file.entry.path, file.bytes.unwrap_or_default()))
            .collect();
        let size = DriveSize {
            files: files.len(),
            bytes: files.values().map(|bytes| bytes.len() as u64).sum(),
        };
        if let Some(head) = actual {
            let last: BTreeMap<String, Vec<u8>> = self
                .save_files(id, usize::try_from(head.sequence()).unwrap_or(usize::MAX))?
                .into_iter()
                .collect();
            if last == files {
                return Ok(Saved {
                    head,
                    written: false,
                    size,
                });
            }
        } else if files.is_empty() {
            return Ok(Saved {
                head: Head::new(0),
                written: false,
                size,
            });
        }
        let bundle = Bundle {
            files: files
                .into_iter()
                .map(|(path, bytes)| BundleFile { path, bytes })
                .collect(),
        };
        let saved = self
            .client()?
            .save_drive(
                id,
                &bundle,
                role,
                message,
                Some(expected.map_or(0, Head::sequence)),
            )
            .map_err(|err| match StoreError::from(err) {
                StoreError::Conflict {
                    reference,
                    expected,
                    actual,
                } => StoreError::DriveMoved {
                    reference,
                    expected: expected.filter(|save| *save != 0),
                    actual: actual.filter(|save| *save != 0),
                },
                other => other,
            })?;
        Ok(Saved {
            head: Head::new(saved.save),
            written: true,
            size,
        })
    }

    /// Writes the files of drive `id`'s latest save at `destination`, which then holds
    /// exactly them: what it held before is removed. With `read_only`, no file or folder
    /// of it is writable. Returns the save restored; a drive never saved restores as an
    /// empty folder.
    pub fn restore_drive(
        &self,
        id: DriveId,
        destination: &Path,
        role: Role,
        read_only: bool,
    ) -> Result<Option<Head>, StoreError> {
        let drive = self.readable_drive(id, role)?;
        let head = self.drive_head(id)?;
        let files = match head {
            Some(head) => {
                self.judged_files(&drive, id, usize::try_from(head.sequence()).unwrap_or(0))?
            }
            None => Vec::new(),
        };
        // Written next to the destination first, then moved in place, so a failure leaves
        // what was there.
        let name = destination
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| minifactory_store::folder_error(destination, "it has no name"))?;
        let staging = destination.with_file_name(format!(".{name}.restoring"));
        minifactory_store::remove(&staging)?;
        std::fs::create_dir_all(&staging)
            .map_err(|err| minifactory_store::folder_error(&staging, err))?;
        for (path, bytes) in &files {
            let target = staging.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|err| minifactory_store::folder_error(parent, err))?;
            }
            std::fs::write(&target, bytes)
                .map_err(|err| minifactory_store::folder_error(&target, err))?;
        }
        minifactory_store::remove(destination)?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| minifactory_store::folder_error(parent, err))?;
        }
        std::fs::rename(&staging, destination)
            .map_err(|err| minifactory_store::folder_error(destination, err))?;
        if read_only {
            fit_folder(destination, true)?;
        }
        Ok(head)
    }

    /// What `folder` holds that differs from save `since` of drive `id`: files added,
    /// modified or removed. `None` compares with nothing saved.
    pub fn drive_changes(
        &self,
        id: DriveId,
        folder: &Path,
        since: Option<Head>,
    ) -> Result<Changes, StoreError> {
        let limits = minifactory_model::DriveLimits {
            max_bytes: u64::MAX,
            max_files: usize::MAX,
        };
        let here: BTreeMap<String, Vec<u8>> = minifactory_store::read_folder(folder, &limits)?
            .into_iter()
            .map(|file| (file.entry.path, file.bytes.unwrap_or_default()))
            .collect();
        let saved: BTreeMap<String, Vec<u8>> = match since {
            Some(head) => self
                .save_files(id, usize::try_from(head.sequence()).unwrap_or(usize::MAX))?
                .into_iter()
                .collect(),
            None => BTreeMap::new(),
        };
        let mut changes = Changes::default();
        for (path, bytes) in &here {
            match saved.get(path) {
                None => changes.added.push(path.clone()),
                Some(before) if before != bytes => changes.modified.push(path.clone()),
                Some(_) => {}
            }
        }
        changes.removed = saved
            .keys()
            .filter(|path| !here.contains_key(*path))
            .cloned()
            .collect();
        Ok(changes)
    }

    /// Records the clean of drive `id`, which the rules of DEC-0014 must allow. The
    /// server keeps no content of a cleaned drive that anyone can reach: nothing is saved
    /// to it, restored or read again. Returns the save the drive was at.
    pub fn clean_drive(
        &self,
        id: DriveId,
        at: Timestamp,
        actor: Role,
    ) -> Result<Option<Head>, StoreError> {
        let drive = self.drive(id)?;
        let bound = self.bound_of(&drive)?;
        // A session drive is cleaned only while its session exists; the model cannot tell
        // a steward's drive from one whose session is gone, so the store says so.
        if drive.scope == Scope::Session {
            let exists = match drive.session {
                Some(session) => self.read::<Session>(session)?.is_some(),
                None => false,
            };
            if !exists {
                return Err(minifactory_model::CleanRefusal::NoSession { drive: id }.into());
            }
        }
        drive.may_clean(&self.owners_of(id)?, bound)?;
        let head = self.head(id)?.ok_or_else(|| StoreError::Missing {
            reference: id.to_string(),
        })?;
        let saved = self.drive_head(id)?;
        self.client()?.clean_drive(id, head, at, actor)?;
        Ok(saved)
    }

    /// What the initiative or session a drive names is in.
    fn bound_of(&self, drive: &Drive) -> Result<BoundState, StoreError> {
        match (drive.scope, drive.initiative, drive.session) {
            (Scope::Initiative, Some(initiative), _) => Ok(self
                .read::<Initiative>(initiative)?
                .map_or(BoundState::None, |entry| {
                    BoundState::Initiative(entry.snapshot.status)
                })),
            (Scope::Session, _, Some(session)) => {
                let Some(entry) = self.read::<Session>(session)? else {
                    return Ok(BoundState::None);
                };
                // The steward's session is bound to the project, not to a mission: its
                // drive reads as bound to nothing, and the clean of it is the human's
                // (DEC-0052).
                let Some(mission) = entry.snapshot.mission else {
                    return Ok(BoundState::None);
                };
                Ok(self
                    .read::<MissionSnapshot>(mission)?
                    .map_or(BoundState::None, |entry| {
                        BoundState::Session(mission, entry.snapshot.state)
                    }))
            }
            (Scope::Project | Scope::Initiative | Scope::Mission | Scope::Session, _, _) => {
                Ok(BoundState::None)
            }
        }
    }

    /// Every mission that owns drive `id`, as its own drive or one it declares, with its
    /// state.
    fn owners_of(
        &self,
        id: DriveId,
    ) -> Result<Vec<(MissionId, minifactory_model::MissionState)>, StoreError> {
        Ok(self
            .read_all::<MissionSnapshot>()?
            .into_iter()
            .filter(|entry| {
                let definition = &entry.snapshot.mission;
                definition.drive == Some(id) || definition.drives.contains(&id)
            })
            .map(|entry| (entry.snapshot.mission.id, entry.snapshot.state))
            .collect())
    }

    /// A write session: kept so a command reads as it did when a lock was held, though
    /// the server's own writer orders every write now.
    pub const fn writer(&self) -> Result<Writer<'_>, StoreError> {
        Ok(Writer { store: self })
    }
}

/// A drive's history, read once, and the files of any of its saves.
pub struct DriveRead<'a> {
    store: &'a Store,
    id: DriveId,
    history: Vec<DriveSave>,
}

impl DriveRead<'_> {
    /// The saves, oldest first.
    pub fn history(&self) -> &[DriveSave] {
        &self.history
    }

    /// The files of save number `save` (from 1); save 0 holds none.
    pub fn files(&self, save: usize) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        self.store
            .judged_files(&self.store.drive(self.id)?, self.id, save)
    }
}

/// The writes of a command, one after the other.
pub struct Writer<'a> {
    store: &'a Store,
}

impl Writer<'_> {
    /// The store, for reads.
    pub const fn store(&self) -> &Store {
        self.store
    }

    pub fn allocate<I: NumberedId>(&self, actor: Role) -> Result<I, StoreError> {
        self.store.allocate::<I>(actor)
    }

    pub fn allocate_ticket(
        &self,
        actor: Role,
        ticket_type: minifactory_model::TicketType,
    ) -> Result<minifactory_model::TicketId, StoreError> {
        self.store.allocate_ticket(actor, ticket_type)
    }

    pub fn append<S: Stored>(
        &self,
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<Head, StoreError> {
        self.store.append::<S>(id, head, record, actor)
    }

    pub fn write_group(
        &self,
        read: &BoardRead,
        group: &Group,
        actor: Role,
    ) -> Result<BoardRead, StoreError> {
        self.store.write_group(read, group, actor)
    }

    pub fn create_mission_with_drive(
        &self,
        mission: &Mission,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        self.store.create_mission_with_drive(mission, drive, actor)
    }

    pub fn create_session_with_drive(
        &self,
        session: &Session,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        self.store.create_session_with_drive(session, drive, actor)
    }

    pub fn activate_initiative(
        &self,
        id: InitiativeId,
        head: Head,
        drive: Option<&Drive>,
        actor: Role,
    ) -> Result<(Head, Option<Head>), StoreError> {
        self.store.activate_initiative(id, head, drive, actor)
    }

    pub fn save_drive(
        &self,
        id: DriveId,
        folder: &Path,
        role: Role,
        expected: Option<Head>,
        message: &str,
    ) -> Result<Saved, StoreError> {
        self.store.save_drive(id, folder, role, expected, message)
    }
}
