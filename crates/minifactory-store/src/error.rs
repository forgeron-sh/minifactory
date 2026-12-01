use std::path::PathBuf;

use minifactory_model::drive::CleanRefusal;
use minifactory_model::{
    BoardError, ContentIssue, DriveId, IdsExhausted, MissionId, Refusal, Role, SnapshotIssue,
    Timestamp,
};
use thiserror::Error;

use crate::Head;

fn shown(head: Option<&Head>) -> String {
    head.map_or_else(|| "nothing".to_owned(), ToString::to_string)
}

/// Why the store could not read or write. Messages are one line.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("{context}: {source}")]
    Git {
        context: &'static str,
        #[source]
        source: gix::Error,
    },
    /// What a ref holds is not what the store writes.
    #[error("{reference}: {reason}")]
    Corrupt { reference: String, reason: String },
    /// A snapshot read from a ref is not one the fold of its events could produce.
    #[error("{reference}: {issue}")]
    Invalid {
        reference: String,
        issue: SnapshotIssue,
    },
    #[error("{reference} does not exist")]
    Missing { reference: String },
    #[error(transparent)]
    Board(#[from] BoardError),
    /// The model refuses the event: nothing was written.
    #[error(transparent)]
    Refused(#[from] Refusal),
    /// A ref no longer points at the head its writer read: another writer got there
    /// first, and `actual` is what it wrote.
    #[error("{reference} moved: expected {}, found {}", shown(.expected.as_ref()), shown(.actual.as_ref()))]
    Conflict {
        reference: String,
        expected: Option<Head>,
        actual: Option<Head>,
    },
    #[error(transparent)]
    Exhausted(#[from] IdsExhausted),
    /// The `git` binary could not be run.
    #[error("cannot run git {command}: {source}")]
    Transport {
        command: &'static str,
        #[source]
        source: std::io::Error,
    },
    /// `git fetch` or `git push` failed: for a push, nothing moved on the remote.
    #[error("git {command} refused: {reason}")]
    Rejected {
        command: &'static str,
        reason: String,
    },
    /// A record that spans a mission's board: only a group written on that board
    /// applies the rules between its entities, so `append` does not write it.
    #[error("{reference}: a flow record is written with write_group, on its mission's board")]
    NeedsGroup { reference: String },
    /// A counter whose last identifier does not exceed its parent commit's: it was moved
    /// back, so it would hand out numbers again.
    #[error("{reference}: last {last} does not exceed {parent}, the last of its parent commit")]
    CounterLowered {
        reference: String,
        last: String,
        parent: String,
    },
    /// A creation of an identifier its counter never handed out.
    #[error("{reference} was never allocated: its counter's last is {}", .last.as_deref().unwrap_or("nothing"))]
    NotAllocated {
        reference: String,
        last: Option<String>,
    },
    /// A lock file is held: by another writer, which the store waited for, by this same
    /// `Store` (a method that takes the lock was called while a writer held it), or by a
    /// writer that crashed and left it, in which case it must be removed by hand.
    #[error("{} is held by another writer, by this same process, or was left by one that crashed: remove it if no writer runs", .file.display())]
    Locked { file: PathBuf },
    /// No git repository holds the directory.
    #[error("no git repository here: {reason}")]
    NoRepository { reason: String },
    /// A name given as the authority that no configured remote has.
    #[error("{name:?} is not a configured remote (remotes: {})", if .remotes.is_empty() { "none".to_owned() } else { .remotes.join(", ") })]
    NotARemote { name: String, remotes: Vec<String> },
    /// A fix ref that may hold an item of `mission` cannot be read, so its board would
    /// read as if the item did not exist (NB-0023).
    #[error(
        "{reference} cannot be read and may be an item of {mission}: a board without it could read as complete, so nothing that advances {mission} is written"
    )]
    UnreadableItem {
        reference: String,
        mission: MissionId,
    },
    /// A path the content hash cannot cover: missing, outside the working tree, or
    /// holding no file.
    #[error("cannot hash {}: {reason}", .path.display())]
    Unhashable { path: PathBuf, reason: String },
    /// A record that cannot follow the head it is given.
    #[error("{reference}: {reason}")]
    WrongRecord {
        reference: String,
        reason: &'static str,
    },
    /// A role the drive does not let save or restore it.
    #[error("{role} may not {action} {drive}: {rule}")]
    DriveRefused {
        drive: DriveId,
        role: Role,
        action: &'static str,
        rule: String,
    },
    /// A drive's folder, or the tree a content ref holds, breaks the rules of DEC-0004;
    /// each issue names its file.
    #[error("{what}: {}", .issues.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))]
    DriveContent {
        what: String,
        issues: Vec<ContentIssue>,
    },
    /// A save whose folder was restored at a head the content ref has since moved
    /// from: nothing is merged, and nothing was written (DEC-0004, one writer at a time).
    #[error(
        "{reference} moved since the folder was restored at {}: its head is now {}, so nothing was saved",
        shown(.expected.as_ref()),
        shown(.actual.as_ref())
    )]
    DriveMoved {
        reference: String,
        expected: Option<Head>,
        actual: Option<Head>,
    },
    /// A drive's folder, or the file that excludes the drives' folders from the code,
    /// that cannot be read or written.
    #[error("{}: {reason}", .path.display())]
    DriveFolder { path: PathBuf, reason: String },
    /// A save number past a drive's last save: saves are numbered from 1, and 0 is the
    /// content before the first.
    #[error("{drive} has no save {save}: it has {saves} save{}", if *.saves == 1 { "" } else { "s" })]
    NoSuchSave {
        drive: DriveId,
        save: usize,
        saves: usize,
    },
    /// A drive whose content a human cleaned (DEC-0014): nothing of it is saved,
    /// restored or read again. `at` is in seconds since the Unix epoch.
    #[error("{drive} was cleaned at {} (Unix seconds): its content is gone for good", .at.as_unix_seconds())]
    DriveCleaned { drive: DriveId, at: Timestamp },
    /// A clean the authority did not take whole. When `sent` is false the authority
    /// refused the `Cleaned` event and nothing was deleted anywhere; when true the event
    /// is there but its content ref is not deleted. Either way the content ref here is
    /// kept, and a sync finishes the clean.
    #[error(
        "{}: {reason}; the content ref here is kept, and a sync finishes the clean",
        if *.sent {
            format!("the cleaned event of {drive} is on {remote}, but its content ref could not be deleted there")
        } else {
            format!("{remote} refused the cleaned event of {drive}, so its content was deleted nowhere")
        }
    )]
    CleanNotPushed {
        drive: DriveId,
        remote: String,
        sent: bool,
        reason: String,
    },
    /// The mission's worktree cannot be added: its path or branch is held by something
    /// else, or HEAD names no branch to start from.
    #[error("cannot add the worktree {}: {reason}", .path.display())]
    WorktreeHeld { path: PathBuf, reason: String },
    /// A worktree with changes git shows, which a removal would drop. `files` holds the
    /// first few; `more` counts the rest.
    #[error("the worktree {} holds uncommitted changes: {}{}", .path.display(), .files.join(", "), if *.more == 0 { String::new() } else { format!(" and {} more", .more) })]
    WorktreeDirty {
        path: PathBuf,
        files: Vec<String>,
        more: usize,
    },
    /// A merge with no base: this worktree's HEAD is detached.
    #[error("cannot merge: HEAD is detached, so there is no base branch to merge into")]
    MergeDetached,
    /// A merge whose base is itself a mission's branch.
    #[error("cannot merge into {branch}: it is a mission's branch, not a base")]
    MergeOntoMissionBranch { branch: String },
    /// A merge of a mission whose branch does not exist.
    #[error("cannot merge: the branch {branch} does not exist")]
    MissionBranchMissing { branch: String },
    /// A merge that conflicts. The merge was aborted and the temporary worktree at `path`
    /// is kept; `paths` are the conflicting files, and `tip` the commit of `base` the merge
    /// was tried on.
    #[error("the merge conflicts in {}; the temporary worktree {} is kept", .paths.join(", "), .path.display())]
    MergeConflict {
        path: PathBuf,
        paths: Vec<String>,
        base: String,
        tip: Head,
    },
    /// A base worktree with changes, which a fast-forward would mix with the merge:
    /// nothing moved. `files` holds the first few changes; `more` counts the rest.
    #[error("the base worktree {} holds uncommitted changes: {}{}; the checked merge {commit} is not applied", .worktree.display(), .files.join(", "), if *.more == 0 { String::new() } else { format!(" and {} more", .more) })]
    BaseDirty {
        worktree: PathBuf,
        files: Vec<String>,
        more: usize,
        commit: Head,
    },
    /// A base that moved since the merge was made: nothing moved.
    #[error("{base} moved from {expected} to {}; the checked merge {commit} is not applied", shown(.actual.as_ref()))]
    BaseMoved {
        base: String,
        expected: Head,
        actual: Option<Head>,
        commit: Head,
    },
    /// A clean the rules of DEC-0014 refuse: nothing was written.
    #[error(transparent)]
    NotCleanable(#[from] CleanRefusal),
}

impl StoreError {
    pub(crate) fn git(context: &'static str) -> impl FnOnce(gix::Error) -> Self {
        move |source| StoreError::Git { context, source }
    }

    /// Whether the error says what the refs hold is wrong, as opposed to the repository,
    /// git or the lock failing: a fetch reports the first kind and stops on the second.
    pub const fn is_about_content(&self) -> bool {
        match self {
            StoreError::Corrupt { .. }
            | StoreError::Invalid { .. }
            | StoreError::Missing { .. }
            | StoreError::Board(_)
            | StoreError::Refused(_)
            | StoreError::Exhausted(_)
            | StoreError::NeedsGroup { .. }
            | StoreError::CounterLowered { .. }
            | StoreError::NotAllocated { .. }
            | StoreError::WrongRecord { .. }
            | StoreError::UnreadableItem { .. }
            | StoreError::DriveContent { .. } => true,
            StoreError::Git { .. }
            | StoreError::Conflict { .. }
            | StoreError::Transport { .. }
            | StoreError::Rejected { .. }
            | StoreError::Locked { .. }
            | StoreError::NoRepository { .. }
            | StoreError::NotARemote { .. }
            | StoreError::Unhashable { .. }
            | StoreError::DriveRefused { .. }
            | StoreError::DriveMoved { .. }
            | StoreError::DriveFolder { .. }
            | StoreError::WorktreeHeld { .. }
            | StoreError::WorktreeDirty { .. }
            | StoreError::MergeDetached
            | StoreError::MergeOntoMissionBranch { .. }
            | StoreError::MissionBranchMissing { .. }
            | StoreError::MergeConflict { .. }
            | StoreError::BaseDirty { .. }
            | StoreError::BaseMoved { .. }
            | StoreError::NoSuchSave { .. }
            | StoreError::DriveCleaned { .. }
            | StoreError::NotCleanable(_)
            | StoreError::CleanNotPushed { .. } => false,
        }
    }

    pub(crate) fn corrupt(reference: &str, reason: impl Into<String>) -> Self {
        StoreError::Corrupt {
            reference: reference.to_owned(),
            reason: reason.into(),
        }
    }
}
