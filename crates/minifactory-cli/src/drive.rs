//! `minifactory drive`: create a drive, and save, restore and compare its folder
//! (DEC-0004). A drive's folder is `.minifactory/drives/<DRV>/` at the root of the
//! working tree; the head it was restored at is kept in `.minifactory/heads/<DRV>`, so
//! a save knows which head to expect.

use std::path::{Path, PathBuf};

use anyhow::Result;
use minifactory_model::drive::{CleanRefusal, DriveCaps};
use minifactory_model::{
    ContentIssue, Drive, DriveEvent, DriveId, EntityKind, HumanForm, Initiative, InitiativeId,
    InitiativeStatus, Layout, MissionSnapshot, Readers, Role, Scope, Session, SessionId, Snapshot,
    Timestamp,
};
use minifactory_store::layout::LOCAL_DIR;
use minifactory_store::{Head, Record, Saved, Store, StoreError, Writer};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{retried, writer};

/// The role a command acts as, for a drive's rules: the human, or the agent's role.
pub const fn role_of(actor: Actor) -> Role {
    match actor {
        Actor::Human => Role::Human(HumanForm::Terminal),
        Actor::Agent(role) => role,
    }
}

/// The root of the working tree, where `.minifactory/` lives.
fn root(store: &Store) -> Result<PathBuf, Failure> {
    store.workdir().map(Path::to_path_buf).ok_or_else(|| {
        Failure::new(
            "cannot find a drive's folder",
            "the repository has no working tree",
            Some("run minifactory drive in a clone with a working tree".to_owned()),
        )
    })
}

/// The folder of drive `id` in this working tree.
pub fn folder(store: &Store, id: DriveId) -> Result<PathBuf, Failure> {
    Ok(root(store)?
        .join(LOCAL_DIR)
        .join("drives")
        .join(id.to_string()))
}

/// The file that keeps the head the folder was last restored or saved at.
pub(crate) fn marker(store: &Store, id: DriveId) -> Result<PathBuf, Failure> {
    Ok(root(store)?
        .join(LOCAL_DIR)
        .join("heads")
        .join(id.to_string()))
}

/// The head the folder of `id` was last restored or saved at; `None` when it never was,
/// or when nothing was saved then.
pub(crate) fn restored_at(store: &Store, id: DriveId) -> Result<Option<Head>, Failure> {
    let path = marker(store, id)?;
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(Failure::new(
                format!("cannot read {}", path.display()),
                err,
                None,
            ));
        }
    };
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse().map(Some).map_err(|err| {
        Failure::new(
            format!("cannot read {}", path.display()),
            err,
            Some(format!(
                "remove it, then minifactory drive restore {id} before saving"
            )),
        )
    })
}

pub(crate) fn record(store: &Store, id: DriveId, head: Option<Head>) -> Result<(), Failure> {
    let path = marker(store, id)?;
    let fail =
        |err: std::io::Error| Failure::new(format!("cannot write {}", path.display()), err, None);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let text = head.map_or_else(String::new, |head| format!("{head}\n"));
    std::fs::write(&path, text).map_err(fail)
}

/// The drive, or the failure that says it does not exist or cannot be read.
fn read_drive(store: &Store, id: DriveId) -> Result<Drive, Failure> {
    shown::read::<Drive>(store, id)
}

fn roles(roles: &[Role]) -> Vec<String> {
    roles.iter().map(ToString::to_string).collect()
}

fn readers_json(readers: &Readers) -> serde_json::Value {
    match readers {
        Readers::Everyone => json!("everyone"),
        Readers::Only(only) => json!(roles(only)),
    }
}

fn readers_text(readers: &Readers) -> String {
    match readers {
        Readers::Everyone => "everyone".to_owned(),
        Readers::Only(only) if only.is_empty() => "nobody".to_owned(),
        Readers::Only(only) => roles(only).join(", "),
    }
}

/// A head as a line shows it.
fn shown_head(head: Option<Head>) -> String {
    head.map_or_else(|| "nothing".to_owned(), |head| head.to_string())
}

/// What a drive is created bound to, and with which writers.
struct Bound {
    initiative: Option<InitiativeId>,
    session: Option<SessionId>,
    writers: Vec<Role>,
}

/// What a drive of `scope` is bound to, checked under the store lock before anything is
/// allocated, so a refusal writes nothing and moves no counter.
fn binding(
    store: &Store,
    what: &str,
    scope: Scope,
    given: (Option<&str>, Option<&str>),
    writers: &[Role],
) -> Result<Bound, Failure> {
    let (initiative, session) = given;
    let usage = format!(
        "minifactory drive create --scope {scope}{}",
        match scope {
            Scope::Initiative => " --initiative <INI-ID>",
            Scope::Session => " --session <SES-ID>",
            Scope::Project | Scope::Mission => "",
        }
    );
    let refuse = |why: String| Failure::new(what, why, Some(usage.clone()));
    if initiative.is_some() && scope != Scope::Initiative {
        return Err(refuse(format!(
            "--initiative is for a drive of scope initiative, not {scope}"
        )));
    }
    if session.is_some() && scope != Scope::Session {
        return Err(refuse(format!(
            "--session is for a drive of scope session, not {scope}"
        )));
    }
    match scope {
        Scope::Project | Scope::Mission => {
            let writers = if writers.is_empty() {
                scope.default_writers()
            } else {
                writers.to_vec()
            };
            Ok(Bound {
                initiative: None,
                session: None,
                writers,
            })
        }
        Scope::Initiative => {
            let Some(input) = initiative else {
                return Err(refuse(
                    "a drive of scope initiative needs --initiative".to_owned(),
                ));
            };
            let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
            let found = shown::read::<Initiative>(store, id)?;
            if found.status != InitiativeStatus::Active {
                return Err(Failure::new(
                    what,
                    format!(
                        "{id} is {}: only an active initiative has a drive",
                        found.status
                    ),
                    Some(format!("minifactory show {id}")),
                ));
            }
            if let Some(existing) = store
                .initiative_drive(id)
                .map_err(|err| Failure::store(what, &err))?
            {
                return Err(Failure::new(
                    what,
                    format!("{id} already has a drive, {existing}"),
                    Some(format!("minifactory show {existing}")),
                ));
            }
            let writers = if writers.is_empty() {
                scope.default_writers()
            } else {
                writers.to_vec()
            };
            Ok(Bound {
                initiative: Some(id),
                session: None,
                writers,
            })
        }
        Scope::Session => {
            let Some(input) = session else {
                return Err(refuse(
                    "a drive of scope session needs --session".to_owned(),
                ));
            };
            if !writers.is_empty() {
                return Err(refuse(
                    "--writer is not given for a drive of scope session: its writer is the session's role"
                        .to_owned(),
                ));
            }
            let id: SessionId = shown::parse(input, EntityKind::Session)?;
            let found = shown::read::<Session>(store, id)?;
            if found.end.is_some() {
                return Err(Failure::new(
                    what,
                    format!("{id} has ended: a session drive is made for a running session"),
                    Some(format!("minifactory show {id}")),
                ));
            }
            Ok(Bound {
                initiative: None,
                session: Some(id),
                writers: vec![found.role],
            })
        }
    }
}

pub fn create(
    name: &str,
    scope: Scope,
    layout: Layout,
    writers: Vec<Role>,
    readers: Vec<Role>,
    initiative: Option<&str>,
    session: Option<&str>,
) -> Result<Output> {
    require_human(Actor::from_env()?, "drive create")?;
    let what = format!("cannot create drive {name:?}");
    if name.trim().is_empty() {
        return Err(
            Failure::new(&what, "its name is empty", Some("give --name".to_owned())).into(),
        );
    }
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let drive = retried(&what, "minifactory list drives", || {
        let bound = binding(
            writer.store(),
            &what,
            scope,
            (initiative, session),
            &writers,
        )?;
        let id = writer.allocate::<DriveId>(role_of(Actor::Human))?;
        let mut drive = Drive::new(id, name, scope, layout);
        drive.writers = bound.writers;
        drive.initiative = bound.initiative;
        drive.session = bound.session;
        if !readers.is_empty() {
            drive.readers = Readers::Only(readers.clone());
        }
        writer.append::<Drive>(
            id,
            None,
            &Record::Created(drive.clone()),
            role_of(Actor::Human),
        )?;
        Ok(drive)
    })?;
    let issues: Vec<String> = drive.issues().iter().map(ToString::to_string).collect();
    let writers = if drive.writers.is_empty() {
        "none".to_owned()
    } else {
        roles(&drive.writers).join(",")
    };
    let readers = match &drive.readers {
        Readers::Everyone => "everyone".to_owned(),
        Readers::Only(only) if only.is_empty() => "nobody".to_owned(),
        Readers::Only(only) => roles(only).join(","),
    };
    let mut plain = vec![format!(
        "drive {} created {} {} {} {writers} {readers} {}",
        drive.id, drive.scope, drive.lifetime, drive.layout, drive.name
    )];
    let mut human = vec![
        crate::ui::ok(&format!("{} created  {}", drive.id, drive.name)),
        crate::ui::note(&format!(
            "{} · {} · {} · writers {} · readers {}",
            drive.scope,
            drive.lifetime,
            drive.layout,
            writers.replace(',', ", "),
            readers.replace(',', ", ")
        )),
    ];
    for issue in &issues {
        plain.push(format!("note {issue}"));
        human.push(crate::ui::note(&format!("note: {issue}")));
    }
    Ok(crate::sync::unsent(
        Output::new(
            plain,
            json!({
                "id": drive.id.to_string(),
                "name": drive.name,
                "scope": drive.scope.as_str(),
                "lifetime": drive.lifetime.as_str(),
                "layout": drive.layout.as_str(),
                "writers": roles(&drive.writers),
                "readers": readers_json(&drive.readers),
                "initiative": drive.initiative.map(|id| id.to_string()),
                "session": drive.session.map(|id| id.to_string()),
                "issues": issues,
            }),
        )
        .with_human(human),
    ))
}

/// The one line a command on a cleaned drive fails with: when it was cleaned (DEC-0014).
pub fn cleaned(what: impl Into<String>, id: DriveId, at: Timestamp) -> Failure {
    Failure::new(
        what,
        format!(
            "{id} was cleaned on {}: its content is gone for good (DEC-0014)",
            crate::time::utc(at)
        ),
        Some(format!("minifactory log {id} shows its history")),
    )
}

/// The fix for a save read over the caps of today, when the issues name a cap: the human
/// raises it and runs the command again. `None` when no issue is about a cap.
pub fn over_cap_fix(id: DriveId, err: &StoreError) -> Option<String> {
    let StoreError::DriveContent { issues, .. } = err else {
        return None;
    };
    let options = exceeded_caps(issues);
    if options.is_empty() {
        None
    } else {
        Some(format!(
            "the human raises the cap with minifactory drive caps {id} {}, then runs this command again",
            options.join(" ")
        ))
    }
}

/// Why reading a drive's save failed for `diff` or `notebook`, with the command that
/// fixes it. `command` is the words the command runs under: its name, then what a reader
/// types. Only `diff` reads a save by number, so only it can meet `NoSuchSave`.
pub fn read_failure(
    what: &str,
    command: (&str, &str),
    id: DriveId,
    actor: Actor,
    err: &StoreError,
) -> Failure {
    let (name, typed) = command;
    match err {
        StoreError::DriveRefused { .. } => Failure::new(
            format!("cannot run {name} as {actor}"),
            err,
            Some(format!("a reader of {id} runs {typed}, or the human does")),
        )
        .refused(),
        StoreError::Missing { .. } => shown::missing(&id, EntityKind::Drive),
        StoreError::DriveCleaned { at, .. } => cleaned(what, id, *at),
        StoreError::NoSuchSave { saves, .. } => Failure::new(
            what,
            err,
            Some(format!("give --from and --to from 0 to {saves}")),
        ),
        StoreError::DriveContent { .. } if over_cap_fix(id, err).is_some() => {
            Failure::new(what, err, over_cap_fix(id, err))
        }
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Exhausted(_)
        | StoreError::Transport { .. }
        | StoreError::Rejected { .. }
        | StoreError::WorktreeHeld { .. }
        | StoreError::WorktreeDirty { .. }
        | StoreError::MergeDetached
        | StoreError::MergeOntoMissionBranch { .. }
        | StoreError::MissionBranchMissing { .. }
        | StoreError::MergeConflict { .. }
        | StoreError::BaseDirty { .. }
        | StoreError::BaseMoved { .. }
        | StoreError::NeedsGroup { .. }
        | StoreError::CounterLowered { .. }
        | StoreError::NotAllocated { .. }
        | StoreError::Locked { .. }
        | StoreError::NoRepository { .. }
        | StoreError::NotARemote { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::Unhashable { .. }
        | StoreError::WrongRecord { .. }
        | StoreError::DriveContent { .. }
        | StoreError::DriveMoved { .. }
        | StoreError::DriveFolder { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. } => Failure::store_or(
            what,
            err,
            format!(
                "minifactory show {id}; minifactory list drives reports a content ref that cannot be read"
            ),
        ),
    }
}

/// The kind of what refused a save, so a refusal repeated with other words (another list
/// of files) is the same one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveClass {
    Refused,
    Moved,
    Content,
    Folder,
    Missing,
    Cleaned,
    /// Any other store error.
    Store,
    /// What `save_folder` reads before it asks the store: the folder, its marker.
    Setup,
}

/// The kind of `err` as a refusal of a save.
pub fn save_class(err: &StoreError) -> SaveClass {
    match err {
        StoreError::DriveRefused { .. } => SaveClass::Refused,
        StoreError::DriveMoved { .. } => SaveClass::Moved,
        StoreError::DriveContent { .. } => SaveClass::Content,
        StoreError::DriveFolder { .. } => SaveClass::Folder,
        StoreError::Missing { .. } => SaveClass::Missing,
        StoreError::DriveCleaned { .. } => SaveClass::Cleaned,
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Exhausted(_)
        | StoreError::Transport { .. }
        | StoreError::Rejected { .. }
        | StoreError::WorktreeHeld { .. }
        | StoreError::WorktreeDirty { .. }
        | StoreError::MergeDetached
        | StoreError::MergeOntoMissionBranch { .. }
        | StoreError::MissionBranchMissing { .. }
        | StoreError::MergeConflict { .. }
        | StoreError::BaseDirty { .. }
        | StoreError::BaseMoved { .. }
        | StoreError::NeedsGroup { .. }
        | StoreError::CounterLowered { .. }
        | StoreError::NotAllocated { .. }
        | StoreError::Locked { .. }
        | StoreError::NoRepository { .. }
        | StoreError::NotARemote { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::Unhashable { .. }
        | StoreError::WrongRecord { .. }
        | StoreError::NoSuchSave { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. } => SaveClass::Store,
    }
}

/// Why a save failed, with the command that fixes it.
pub fn save_failure(id: DriveId, actor: Actor, err: &StoreError) -> Failure {
    let what = format!("cannot save {id}");
    match err {
        StoreError::DriveRefused { .. } => Failure::new(
            format!("cannot run minifactory drive save as {actor}"),
            err,
            Some(format!(
                "a writer of {id} runs minifactory drive save {id}, or the human does; minifactory show {id} lists its writers"
            )),
        )
        .refused(),
        StoreError::DriveMoved { .. } => Failure::new(
            what,
            err,
            Some(format!(
                "minifactory drive status {id} lists the changes here; keep them aside, run minifactory drive restore {id}, then apply them and save again"
            )),
        ),
        StoreError::DriveContent { issues, .. } => {
            let options = exceeded_caps(issues);
            let fix = if options.is_empty() {
                format!("remove or rename the files named, then minifactory drive save {id}")
            } else {
                format!(
                    "remove files, or the human raises the cap with minifactory drive caps {id} {}, then minifactory drive save {id}",
                    options.join(" ")
                )
            };
            Failure::new(what, err, Some(fix))
        }
        StoreError::DriveFolder { .. } => Failure::new(
            what,
            err,
            Some(format!(
                "minifactory drive restore {id} makes the folder, then write in it"
            )),
        ),
        StoreError::Missing { .. } => shown::missing(&id, EntityKind::Drive),
        StoreError::DriveCleaned { at, .. } => cleaned(what, id, *at),
        StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Exhausted(_)
        | StoreError::Transport { .. }
        | StoreError::Rejected { .. }
        | StoreError::WorktreeHeld { .. }
        | StoreError::WorktreeDirty { .. }
        | StoreError::MergeDetached
        | StoreError::MergeOntoMissionBranch { .. }
        | StoreError::MissionBranchMissing { .. }
        | StoreError::MergeConflict { .. }
        | StoreError::BaseDirty { .. }
        | StoreError::BaseMoved { .. }
        | StoreError::NeedsGroup { .. }
        | StoreError::CounterLowered { .. }
        | StoreError::NotAllocated { .. }
        | StoreError::Locked { .. }
        | StoreError::NoRepository { .. }
        | StoreError::NotARemote { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::Unhashable { .. }
        | StoreError::WrongRecord { .. }
        | StoreError::NoSuchSave { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. } => Failure::store_or(
            what,
            err,
            format!("minifactory show {id}, then minifactory drive status {id}"),
        ),
    }
}

/// The session an agent runs in, from `MINIFACTORY_SESSION`, and the initiative of that
/// session's mission. A variable that is missing, is no identifier, names no session or
/// names a session of another role or whose mission cannot be read binds the agent to
/// nothing, which is the safe answer: no session, no initiative.
fn bound_to(store: &Store, role: Role) -> (Option<SessionId>, Option<InitiativeId>) {
    let from = crate::question::FromSession {
        what: String::new(),
        subject: "a drive save",
        verb: "save",
    };
    let Ok(id) = crate::question::session_of_env(&from) else {
        return (None, None);
    };
    let Ok(Some(session)) = store.read::<Session>(id) else {
        return (None, None);
    };
    // A session of another role is not this agent's: binding to it would lend the agent
    // that session's drive and initiative (DEC-0053).
    if session.snapshot.role != role {
        return (None, None);
    }
    // The steward's session has no mission, so no initiative either.
    let initiative = match session
        .snapshot
        .mission
        .map(|mission| store.read::<MissionSnapshot>(mission))
    {
        Some(Ok(Some(mission))) => mission.snapshot.mission.initiative,
        Some(Ok(None) | Err(_)) | None => None,
    };
    (Some(id), initiative)
}

/// Whether `actor` may save `drive`: the human, or an agent its writers name and the
/// scope lets in (DEC-0047). Only a drive of scope initiative or session reads the
/// agent's session; a project or mission drive is judged by role alone.
pub(crate) fn may_save_as(store: &Store, drive: &Drive, actor: Actor) -> bool {
    let role = role_of(actor);
    match drive.scope {
        Scope::Initiative | Scope::Session if !role.is_human() => {
            let (session, initiative) = bound_to(store, role);
            drive.may_save_from(role, session, initiative)
        }
        Scope::Project | Scope::Initiative | Scope::Mission | Scope::Session => {
            drive.may_save(role)
        }
    }
}

/// Why `actor` may not save `drive`, as a refusal of one line.
fn save_refusal(drive: &Drive, actor: Actor) -> Failure {
    let id = drive.id;
    let rule = match (drive.scope, drive.session, drive.initiative) {
        (Scope::Session, Some(session), _) => {
            format!("it is a session drive: only {session} saves it")
        }
        (Scope::Initiative, _, Some(initiative)) if drive.may_write(role_of(actor)) => format!(
            "it is the drive of {initiative}: a reviewer saves it from a session of a mission of {initiative}"
        ),
        (Scope::Project | Scope::Initiative | Scope::Mission | Scope::Session, _, _) => {
            if drive.writers.is_empty() {
                "it has no writer".to_owned()
            } else {
                format!("its writers are {}", roles(&drive.writers).join(", "))
            }
        }
    };
    Failure::new(
        format!("cannot run minifactory drive save as {actor}"),
        format!("{} may not save {id}: {rule}", role_of(actor)),
        Some(format!(
            "a writer of {id} runs minifactory drive save {id}, or the human does; minifactory show {id} lists its writers"
        )),
    )
    .refused()
}

/// Saves the folder of `id` as `actor`, from the head it was restored at, and records
/// the new head. The caller holds the store lock.
pub fn save_folder(
    writer: &Writer<'_>,
    id: DriveId,
    actor: Actor,
    message: &str,
) -> Result<Saved, Failure> {
    save_folder_classed(writer, id, actor, message).map_err(|(_, failure)| failure)
}

/// [`save_folder`], with the kind of what refused the save, for a caller that says it once.
pub fn save_folder_classed(
    writer: &Writer<'_>,
    id: DriveId,
    actor: Actor,
    message: &str,
) -> Result<Saved, (SaveClass, Failure)> {
    let setup = |failure| (SaveClass::Setup, failure);
    let store = writer.store();
    let folder = folder(store, id).map_err(setup)?;
    let expected = restored_at(store, id).map_err(setup)?;
    let saved = writer
        .save_drive(id, &folder, role_of(actor), expected, message)
        .map_err(|err| (save_class(&err), save_failure(id, actor, &err)))?;
    record(store, id, Some(saved.head)).map_err(setup)?;
    Ok(saved)
}

/// Saves the drive `id` at a command's boundary (DEC-0004), when its folder exists in
/// this working tree and `actor` may write it, after the command's own write. A drive
/// write is not a state change, so a failure is a warning: the command's output and
/// exit code stay what its own work made them.
pub fn at_boundary(
    writer: &Writer<'_>,
    id: Option<DriveId>,
    actor: Actor,
    message: &str,
    output: &mut Output,
) {
    let Some(id) = id else {
        return;
    };
    let store = writer.store();
    let Ok(folder) = folder(store, id) else {
        return;
    };
    if !folder.is_dir() {
        return;
    }
    // A role that may not write the drive has nothing of its own to save there.
    if let Ok(Some(entry)) = store.read::<Drive>(id)
        && !may_save_as(store, &entry.snapshot, actor)
    {
        return;
    }
    if let Err(failure) = save_folder(writer, id, actor, message) {
        output.warn(format!("{id} not saved at this boundary: {failure}"));
    }
}

pub fn save(input: &str, message: Option<&str>) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: DriveId = shown::parse(input, EntityKind::Drive)?;
    let store = crate::init::open()?;
    let drive = read_drive(&store, id)?;
    // A cleaned drive is told so by the save itself, before the rule of its writers.
    if drive.cleaned.is_none() && !may_save_as(&store, &drive, actor) {
        return Err(save_refusal(&drive, actor).into());
    }
    let writer = writer(&store)?;
    let saved = save_folder(&writer, id, actor, message.unwrap_or("saved"))?;
    let state = if saved.written { "saved" } else { "unchanged" };
    let line = format!(
        "drive {id} {state} {} {} {}",
        saved.head, saved.size.files, saved.size.bytes
    );
    let human = crate::ui::ok(&format!(
        "{id} {state}  {}  {} file{} · {} bytes",
        saved.head,
        saved.size.files,
        if saved.size.files == 1 { "" } else { "s" },
        saved.size.bytes
    ));
    Ok(Output::new(
        vec![line],
        json!({
            "id": id.to_string(),
            "head": saved.head.to_string(),
            "written": saved.written,
            "files": saved.size.files,
            "bytes": saved.size.bytes,
        }),
    )
    .with_human(vec![human]))
}

/// The files the folder holds that are not in the head it was restored at.
pub(crate) fn unsaved(
    store: &Store,
    folder: &Path,
    since: Option<Head>,
) -> Result<Vec<String>, StoreError> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let changes = store.drive_changes(folder, since)?;
    let mut paths = changes.added;
    paths.extend(changes.modified);
    paths.extend(changes.removed);
    paths.sort();
    Ok(paths)
}

/// Restores drive `id`'s folder in the working tree of `store` from its last save,
/// read-only when `role` may not save it, and writes its marker. `fail` words a refusal
/// of the store, for the command that asked.
pub(crate) fn restore_folder(
    store: &Store,
    drive: &Drive,
    role: Role,
    read_only: bool,
    fail: impl FnOnce(StoreError) -> Failure,
) -> Result<(Option<Head>, PathBuf), Failure> {
    let folder = folder(store, drive.id)?;
    let head = store
        .restore_drive(drive.id, &folder, role, read_only)
        .map_err(fail)?;
    record(store, drive.id, head)?;
    Ok((head, folder))
}

pub fn restore(input: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: DriveId = shown::parse(input, EntityKind::Drive)?;
    let store = crate::init::open()?;
    let drive = read_drive(&store, id)?;
    let role = role_of(actor);
    let what = format!("cannot restore {id}");
    if !drive.may_restore(role) {
        return Err(Failure::new(
            format!("cannot run minifactory drive restore as {actor}"),
            format!(
                "{role} may not restore {id}: its readers are {}",
                readers_text(&drive.readers)
            ),
            Some(format!(
                "a reader of {id} runs minifactory drive restore {id}, or the human does"
            )),
        )
        .refused()
        .into());
    }
    // Before the folder is compared: what it holds can no longer be saved anyway.
    if let Some(at) = drive.cleaned {
        return Err(cleaned(&what, id, at).into());
    }
    let folder = folder(&store, id)?;
    let since = restored_at(&store, id)?;
    let changes = unsaved(&store, &folder, since)
        .map_err(|err| Failure::store_or(&what, &err, format!("minifactory drive status {id}")))?;
    if !changes.is_empty() {
        return Err(Failure::new(
            &what,
            format!(
                "its folder holds changes that were never saved, which a restore would drop: {}",
                changes.join(", ")
            ),
            Some(format!(
                "minifactory drive save {id}, or remove {} to drop them",
                folder.display()
            )),
        )
        .into());
    }
    // A role that may read but not write gets a folder it cannot change (DEC-0004).
    let read_only = !may_save_as(&store, &drive, actor);
    let (head, _) = restore_folder(&store, &drive, role, read_only, |err| match err {
        StoreError::DriveRefused { .. } => Failure::new(
            format!("cannot run minifactory drive restore as {actor}"),
            &err,
            None,
        )
        .refused(),
        other => match over_cap_fix(id, &other) {
            Some(fix) => Failure::new(&what, &other, Some(fix)),
            None => Failure::store_or(
                &what,
                &other,
                format!(
                    "minifactory show {id}; minifactory list drives reports a content ref that cannot be restored"
                ),
            ),
        },
    })?;
    let size = store
        .drive_size(id)
        .map_err(|err| Failure::store(&what, &err))?;
    let files = size.map_or(0, |size| size.files);
    let head_text = head.map_or_else(|| "none".to_owned(), |head| head.to_string());
    let access = if read_only { "read-only" } else { "writable" };
    let line = format!(
        "drive {id} restored {head_text} {files} {access} {}",
        folder.display()
    );
    let human = vec![
        crate::ui::ok(&format!(
            "{id} restored  {}  {files} file{} · {access}",
            shown_head(head),
            if files == 1 { "" } else { "s" }
        )),
        crate::ui::note(&folder.display().to_string()),
    ];
    Ok(Output::new(
        vec![line],
        json!({
            "id": id.to_string(),
            "head": head.map(|head| head.to_string()),
            "folder": folder.display().to_string(),
            "files": files,
            "read_only": read_only,
        }),
    )
    .with_human(human))
}

pub fn status(input: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: DriveId = shown::parse(input, EntityKind::Drive)?;
    let store = crate::init::open()?;
    let drive = read_drive(&store, id)?;
    let role = role_of(actor);
    if !drive.may_restore(role) {
        return Err(Failure::new(
            format!("cannot run minifactory drive status as {actor}"),
            format!(
                "{role} may not read {id}: its readers are {}",
                readers_text(&drive.readers)
            ),
            None,
        )
        .into());
    }
    // What the folder holds can no longer be saved: it is compared with nothing.
    if let Some(at) = drive.cleaned {
        let at = crate::time::utc(at);
        return Ok(Output::new(
            vec![format!("drive {id} cleaned {at}")],
            json!({ "id": id.to_string(), "cleaned": at }),
        )
        .with_human(vec![
            format!("{id}  cleaned on {at}"),
            crate::ui::note("its content is gone for good (DEC-0014); its folder is not compared"),
        ]));
    }
    let what = format!("cannot compare the folder of {id}");
    let folder = folder(&store, id)?;
    if !folder.is_dir() {
        return Err(Failure::new(
            &what,
            format!("{} does not exist", folder.display()),
            Some(format!("minifactory drive restore {id}")),
        )
        .into());
    }
    let since = restored_at(&store, id)?;
    let changes = store
        .drive_changes(&folder, since)
        .map_err(|err| Failure::store(&what, &err))?;
    let head = store
        .drive_head(id)
        .map_err(|err| Failure::store(&what, &err))?;
    let moved = head != since;
    let since_text = since.map_or_else(|| "none".to_owned(), |head| head.to_string());
    let changed =
        !(changes.added.is_empty() && changes.modified.is_empty() && changes.removed.is_empty());
    let mut plain = vec![
        format!(
            "drive {id} {}",
            if changed { "changed" } else { "unchanged" }
        ),
        format!("since {since_text}"),
        format!("ref {}", if moved { "moved" } else { "unmoved" }),
    ];
    let mut human = vec![format!(
        "{id}  {} since {}",
        if changed { "changed" } else { "no change" },
        shown_head(since)
    )];
    for (label, paths) in [
        ("added", &changes.added),
        ("modified", &changes.modified),
        ("removed", &changes.removed),
    ] {
        for path in paths {
            plain.push(format!("{label} {path}"));
            human.push(format!("  {label:<9} {path}"));
        }
    }
    if moved {
        let restore = format!("minifactory drive restore {id}");
        human.push(crate::ui::note(&format!(
            "the ref moved to {}: restore before saving",
            shown_head(head)
        )));
        human.push(crate::ui::next(&restore));
        plain.push(format!("next {restore}"));
    }
    Ok(Output::new(
        plain,
        json!({
            "id": id.to_string(),
            "since": since.map(|head| head.to_string()),
            "head": head.map(|head| head.to_string()),
            "moved": moved,
            "cleaned": null,
            "added": changes.added,
            "modified": changes.modified,
            "removed": changes.removed,
        }),
    )
    .with_human(human))
}

/// Why a drive is not cleaned, on one line, a time in UTC.
fn refusal_text(refusal: &CleanRefusal) -> String {
    match refusal {
        CleanRefusal::Cleaned { drive, at } => {
            format!("{drive} was already cleaned on {}", crate::time::utc(*at))
        }
        CleanRefusal::Permanent { .. }
        | CleanRefusal::Project { .. }
        | CleanRefusal::NoInitiative { .. }
        | CleanRefusal::InitiativeOpen { .. }
        | CleanRefusal::NoSession { .. }
        | CleanRefusal::NoMission { .. }
        | CleanRefusal::Unfinished { .. } => refusal.to_string(),
    }
}

fn refusal_fix(refusal: &CleanRefusal) -> Option<String> {
    match refusal {
        CleanRefusal::Unfinished { mission, .. } => Some(format!(
            "minifactory show {mission}; its drive is cleaned once it is done or abandoned"
        )),
        CleanRefusal::InitiativeOpen { initiative, .. } => Some(format!(
            "minifactory show {initiative}; its drive is cleaned once it is done or abandoned"
        )),
        CleanRefusal::Permanent { .. }
        | CleanRefusal::Project { .. }
        | CleanRefusal::NoInitiative { .. }
        | CleanRefusal::NoSession { .. }
        | CleanRefusal::NoMission { .. }
        | CleanRefusal::Cleaned { .. } => None,
    }
}

/// `minifactory drive clean`: deletes the content of one drive, or of every drive whose
/// mission is done or abandoned, listing the others with why (DEC-0014). A human gate.
pub fn clean(input: Option<&str>) -> Result<Output> {
    require_human(Actor::from_env()?, "drive clean")?;
    let one = input
        .map(|input| shown::parse::<DriveId>(input, EntityKind::Drive))
        .transpose()?;
    let store = crate::init::open()?;
    let authority = match store.authority() {
        Some(_) => Some(crate::sync::authority(&store)?),
        None => None,
    };
    let ids = match one {
        Some(id) => vec![id],
        None => {
            store
                .list::<DriveId>()
                .map_err(|err| Failure::store("cannot list drives", &err))?
                .ids
        }
    };
    let at = crate::write::now();
    let mut cleaned: Vec<(DriveId, Option<Head>, PathBuf)> = Vec::new();
    let mut skipped: Vec<(DriveId, String)> = Vec::new();
    let failed = |id: DriveId, done: &[(DriveId, Option<Head>, PathBuf)], err: &StoreError| {
        let done: Vec<String> = done.iter().map(|(id, _, _)| id.to_string()).collect();
        let what = if done.is_empty() {
            format!("cannot clean {id}")
        } else {
            format!("cannot clean {id}, after cleaning {}", done.join(", "))
        };
        Failure::store_or(
            what,
            err,
            format!("minifactory show {id}, then minifactory drive clean {id}"),
        )
    };
    // One fetch and one hold of the lock for every drive (NB-0077).
    let outcomes = store
        .clean_drives(&ids, at, authority.as_deref(), role_of(Actor::Human))
        .map_err(|err| match ids.first() {
            Some(first) => failed(*first, &cleaned, &err),
            None => Failure::store("cannot clean drives", &err),
        })?;
    for (id, outcome) in outcomes {
        match outcome {
            Ok(content) => cleaned.push((id, content, folder(&store, id)?)),
            Err(StoreError::NotCleanable(refusal)) => {
                if one.is_some() {
                    return Err(Failure::new(
                        format!("cannot clean {id}"),
                        refusal_text(&refusal),
                        refusal_fix(&refusal),
                    )
                    .into());
                }
                skipped.push((id, refusal_text(&refusal)));
            }
            Err(StoreError::Missing { .. }) => {
                return Err(shown::missing(&id, EntityKind::Drive).into());
            }
            Err(err) => return Err(failed(id, &cleaned, &err).into()),
        }
    }
    let reached = authority.clone().unwrap_or_else(|| "none".to_owned());
    let mut text: Vec<String> = Vec::new();
    let mut human: Vec<String> = Vec::new();
    for (id, content, folder) in &cleaned {
        let head = content.map_or_else(|| "never-saved".to_owned(), |head| head.to_string());
        text.push(format!(
            "cleaned {id} {head} {reached} {}",
            folder.display()
        ));
        human.push(crate::ui::ok(&format!(
            "{id} cleaned  {}",
            content.map_or_else(
                || "it was never saved".to_owned(),
                |head| format!("content ref at {head} deleted")
            )
        )));
        human.push(crate::ui::note(&format!(
            "its folder {} is left as it is; {}",
            folder.display(),
            match &authority {
                Some(name) => format!("{name} reached"),
                None => "no authority configured, so cleaned in this clone only".to_owned(),
            }
        )));
    }
    for (id, reason) in &skipped {
        text.push(format!("skipped {id} {reason}"));
        human.push(crate::ui::warn(&format!("{id} skipped  {reason}")));
    }
    if text.is_empty() {
        text.push("cleaned none".to_owned());
        human.push(crate::ui::note("no drive to clean"));
    }
    Ok(Output::new(
        text,
        json!({
            "cleaned": cleaned.iter().map(|(id, content, folder)| json!({
                "id": id.to_string(),
                "content": content.map(|head| head.to_string()),
                "folder": folder.display().to_string(),
            })).collect::<Vec<_>>(),
            "skipped": skipped.iter().map(|(id, reason)| json!({
                "id": id.to_string(),
                "reason": reason,
            })).collect::<Vec<_>>(),
            "authority": authority,
            "reached": authority.is_some(),
        }),
    )
    .with_human(human))
}

/// A drive's caps as `show` and `drive caps` print them.
pub fn caps_text(caps: DriveCaps) -> String {
    format!("{} bytes, {} files", caps.bytes, caps.files)
}

pub fn caps_json(caps: DriveCaps) -> serde_json::Value {
    json!({ "bytes": caps.bytes, "files": caps.files })
}

/// `minifactory drive caps`: sets a drive's size caps, either or both (DEC-0018). A
/// human gate: raising a cap is the human's logged decision.
pub fn caps(input: &str, bytes: Option<u64>, files: Option<u64>) -> Result<Output> {
    require_human(Actor::from_env()?, "drive caps")?;
    let id: DriveId = shown::parse(input, EntityKind::Drive)?;
    let what = format!("cannot set the caps of {id}");
    if bytes.is_none() && files.is_none() {
        return Err(Failure::new(
            &what,
            "no cap was given",
            Some(format!(
                "minifactory drive caps {id} --bytes <N>, --files <N>, or both"
            )),
        )
        .into());
    }
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let drive = retried(&what, &format!("minifactory show {id}"), || {
        let Some(entry) = writer.store().read::<Drive>(id)? else {
            return Err(shown::missing(&id, EntityKind::Drive).into());
        };
        let current = entry.snapshot.caps();
        let event = DriveEvent::CapsChanged {
            bytes: bytes.unwrap_or(current.bytes),
            files: files.unwrap_or(current.files),
        };
        let after = entry.snapshot.apply(&event)?;
        writer.append::<Drive>(
            id,
            Some(entry.head),
            &Record::Event(event),
            role_of(Actor::Human),
        )?;
        Ok(after)
    })?;
    let caps = drive.caps();
    Ok(crate::sync::unsent(
        Output::new(
            vec![format!("drive {id} caps {} {}", caps.bytes, caps.files)],
            json!({ "id": id.to_string(), "caps": caps_json(caps) }),
        )
        .with_human(vec![crate::ui::ok(&format!(
            "{id} caps  {}",
            caps_text(caps).replace(", ", " · ")
        ))]),
    ))
}

/// The options of `drive caps` that raise the caps `issues` exceed; empty when none.
fn exceeded_caps(issues: &[ContentIssue]) -> Vec<&'static str> {
    let mut options = Vec::new();
    for issue in issues {
        let option = match issue {
            ContentIssue::TooLarge { .. } => "--bytes <N>",
            ContentIssue::TooManyFiles { .. } => "--files <N>",
            ContentIssue::BadPath { .. }
            | ContentIssue::OutsideLayout { .. }
            | ContentIssue::GitDir { .. }
            | ContentIssue::Symlink { .. }
            | ContentIssue::NotAFile { .. }
            | ContentIssue::NotUtf8 { .. }
            | ContentIssue::NulByte { .. }
            | ContentIssue::Secret { .. }
            | ContentIssue::Clash { .. } => continue,
        };
        if !options.contains(&option) {
            options.push(option);
        }
    }
    options
}
