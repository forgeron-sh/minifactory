//! What a command prints when it fails: what failed, why, and the command that fixes
//! it, on one line.

use std::fmt;

use minifactory_store::StoreError;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    what: String,
    why: String,
    fix: Option<String>,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.what, self.why)?;
        if let Some(fix) = &self.fix {
            write!(f, "; fix: {fix}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Failure {}

/// A message on one line, whatever its source printed.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Failure {
    pub fn new(what: impl Into<String>, why: impl fmt::Display, fix: Option<String>) -> Self {
        Self {
            what: one_line(&what.into()),
            why: one_line(&why.to_string()),
            fix: fix.map(|fix| one_line(&fix)),
        }
    }

    /// A store error, with the command that fixes it when there is one.
    pub fn store(what: impl Into<String>, err: &StoreError) -> Self {
        let fix = match err {
            StoreError::Locked { file } => Some(format!(
                "remove {} if no minifactory command is running",
                file.display()
            )),
            StoreError::NoRepository { .. } => {
                Some("run minifactory inside a git repository, or git init".to_owned())
            }
            StoreError::NotARemote { .. } => Some(
                "git remote add <name> <url>, then minifactory init --authority <name>".to_owned(),
            ),
            StoreError::CleanNotPushed { remote, .. } => Some(format!(
                "minifactory sync once {remote} takes it finishes the clean"
            )),
            StoreError::Git { .. }
            | StoreError::Corrupt { .. }
            | StoreError::Invalid { .. }
            | StoreError::Missing { .. }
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
            | StoreError::WrongRecord { .. }
            | StoreError::Unhashable { .. }
            | StoreError::UnreadableItem { .. }
            | StoreError::DriveRefused { .. }
            | StoreError::DriveContent { .. }
            | StoreError::DriveMoved { .. }
            | StoreError::DriveFolder { .. }
            | StoreError::NoSuchSave { .. }
            | StoreError::DriveCleaned { .. }
            | StoreError::NotCleanable(_) => None,
        };
        Self::new(what, err, fix)
    }

    /// A store error, with the store's own fix when it has one, else `fix`: a refusal
    /// of the model is fixed by looking at where the entity is, not by the store.
    pub fn store_or(what: impl Into<String>, err: &StoreError, fix: String) -> Self {
        let failure = Self::store(what, err);
        match failure.fix {
            Some(_) => failure,
            None => Self {
                fix: Some(one_line(&fix)),
                ..failure
            },
        }
    }

    /// A command line clap cannot parse.
    pub fn usage(err: &clap::Error) -> Self {
        let rendered = err.render().to_string();
        let first = rendered
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("cannot parse the command line");
        let why = first.strip_prefix("error:").unwrap_or(first).trim();
        Self::new(
            "invalid command line",
            why,
            Some("minifactory --help".to_owned()),
        )
    }

    /// Any error a command returns: a failure it built, or a cause chain on one line.
    pub fn from_error(err: &anyhow::Error) -> Self {
        match err.downcast_ref::<Failure>() {
            Some(failure) => failure.clone(),
            None => Self::new("minifactory failed", format!("{err:#}"), None),
        }
    }

    /// The failure alone, as one JSON value.
    pub fn json(&self) -> String {
        json!({ "error": self.json_value() }).to_string()
    }

    pub fn json_value(&self) -> serde_json::Value {
        json!({
            "what": self.what,
            "why": self.why,
            "fix": self.fix,
        })
    }
}
