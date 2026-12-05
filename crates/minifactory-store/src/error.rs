use std::path::PathBuf;

use minifactory_model::drive::CleanRefusal;
use minifactory_model::{BoardError, ContentIssue, DriveId, Refusal, Role, Timestamp};
use thiserror::Error;

use crate::Head;

fn shown(head: Option<&Head>) -> String {
    head.map_or_else(|| "nothing".to_owned(), ToString::to_string)
}

fn shown_sequence(sequence: Option<u64>) -> String {
    sequence.map_or_else(|| "nothing".to_owned(), |sequence| sequence.to_string())
}

/// Why the store could not read or write, or why the project's server did not take a
/// write. Messages are one line.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("{context}: {source}")]
    Git {
        context: &'static str,
        #[source]
        source: gix::Error,
    },
    /// What git holds is not what the store expects.
    #[error("{reference}: {reason}")]
    Corrupt { reference: String, reason: String },
    #[error("{reference} does not exist")]
    Missing { reference: String },
    #[error(transparent)]
    Board(#[from] BoardError),
    /// The model refuses the event: nothing was written.
    #[error(transparent)]
    Refused(#[from] Refusal),
    /// An entity no longer is at the sequence its writer read: another writer got there
    /// first, and `actual` is where it is now (DEC-0105).
    #[error("{reference} moved: read at {}, now at {}", shown_sequence(*.expected), shown_sequence(*.actual))]
    Conflict {
        reference: String,
        expected: Option<u64>,
        actual: Option<u64>,
    },
    /// The project's server did not take the request: it could not be reached, is not a
    /// Minifactory server, or refused with `message` (a role that may not, a write that
    /// breaks a rule of the model).
    #[error("{message}")]
    Server { message: String },
    /// A role the drive does not let save or restore it.
    #[error("{role} may not {action} {drive}: {rule}")]
    DriveRefused {
        drive: DriveId,
        role: Role,
        action: &'static str,
        rule: String,
    },
    /// A drive's folder breaks the rules of DEC-0004; each issue names its file.
    #[error("{what}: {}", .issues.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))]
    DriveContent {
        what: String,
        issues: Vec<ContentIssue>,
    },
    /// A save whose folder was restored at a save the drive has since moved from:
    /// nothing is merged, and nothing was written (DEC-0004, one writer at a time).
    #[error(
        "{reference} moved since the folder was restored at save {}: it is now at save {}, so nothing was saved",
        shown_sequence(*.expected),
        shown_sequence(*.actual)
    )]
    DriveMoved {
        reference: String,
        expected: Option<u64>,
        actual: Option<u64>,
    },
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
    /// A clean the rules of DEC-0014 refuse: nothing was written.
    #[error(transparent)]
    NotCleanable(#[from] CleanRefusal),
    /// The `git` binary could not be run.
    #[error("cannot run git {command}: {source}")]
    Transport {
        command: &'static str,
        #[source]
        source: std::io::Error,
    },
    /// `git` refused: for a push, nothing moved on the remote.
    #[error("git {command} refused: {reason}")]
    Rejected {
        command: &'static str,
        reason: String,
    },
    /// No git repository holds the directory.
    #[error("no git repository here: {reason}")]
    NoRepository { reason: String },
    /// A path the content hash cannot cover: missing, outside the working tree, or
    /// holding no file.
    #[error("cannot hash {}: {reason}", .path.display())]
    Unhashable { path: PathBuf, reason: String },
    /// A drive's folder that cannot be read or written.
    #[error("{}: {reason}", .path.display())]
    DriveFolder { path: PathBuf, reason: String },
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
}

impl StoreError {
    pub(crate) fn git(context: &'static str) -> impl FnOnce(gix::Error) -> Self {
        move |source| StoreError::Git { context, source }
    }

    /// Whether the error says what the server holds is wrong, as opposed to the server,
    /// the repository or git failing: a read that reports the first kind goes on.
    pub const fn is_about_content(&self) -> bool {
        match self {
            StoreError::Corrupt { .. } | StoreError::Missing { .. } | StoreError::Board(_) => true,
            StoreError::Git { .. }
            | StoreError::Refused(_)
            | StoreError::Conflict { .. }
            | StoreError::Server { .. }
            | StoreError::NotCleanable(_)
            | StoreError::Transport { .. }
            | StoreError::Rejected { .. }
            | StoreError::NoRepository { .. }
            | StoreError::Unhashable { .. }
            | StoreError::DriveFolder { .. }
            | StoreError::DriveRefused { .. }
            | StoreError::DriveContent { .. }
            | StoreError::DriveMoved { .. }
            | StoreError::NoSuchSave { .. }
            | StoreError::DriveCleaned { .. }
            | StoreError::WorktreeHeld { .. }
            | StoreError::WorktreeDirty { .. }
            | StoreError::MergeDetached
            | StoreError::MergeOntoMissionBranch { .. }
            | StoreError::MissionBranchMissing { .. }
            | StoreError::MergeConflict { .. }
            | StoreError::BaseDirty { .. }
            | StoreError::BaseMoved { .. } => false,
        }
    }

    pub(crate) fn corrupt(reference: &str, reason: impl Into<String>) -> Self {
        StoreError::Corrupt {
            reference: reference.to_owned(),
            reason: reason.into(),
        }
    }
}
