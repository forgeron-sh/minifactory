//! The code host behind the factory (DEC-0107): what the server asks of the place a
//! mission's code is reviewed and merged. The trait speaks of changes, heads and checks,
//! never of a host's own words; GitHub is the first implementation, in `github`.
//!
//! Calls block: the flow runs them off the async workers.

use minifactory_model::research::Changed;
use minifactory_model::{ChangeId, ChangeRuns, ChangeText, Checks, Head, Mergeability};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CodeError {
    /// The host could not be reached, or sent something unreadable.
    #[error("{host}: {cause}")]
    Unreachable { host: &'static str, cause: String },
    /// The host refused a request, with its status and its own words.
    #[error("{host} refused {what}: {status} {message}")]
    Refused {
        host: &'static str,
        what: String,
        status: u16,
        message: String,
    },
    /// The server's credentials for the host are unusable.
    #[error("{host}: {cause}")]
    Credentials { host: &'static str, cause: String },
}

/// A change to open: a branch of `repository` that the base should take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenChange<'a> {
    pub repository: &'a str,
    pub branch: &'a str,
    pub text: &'a ChangeText,
}

/// The workflow file of a run, as it was at the run's head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowText {
    pub path: String,
    pub text: String,
}

pub trait CodeBackend: Send + Sync {
    /// Opens the change of `branch`, or returns the one already open for it, so a retry
    /// after a crash opens nothing twice.
    fn open_change(&self, open: &OpenChange<'_>) -> Result<ChangeId, CodeError>;

    /// Rewrites a change's title and body.
    fn update_change(
        &self,
        repository: &str,
        change: &ChangeId,
        text: &ChangeText,
    ) -> Result<(), CodeError>;

    /// Puts a label on a change, making the label if the host has none of that name.
    fn label_change(
        &self,
        repository: &str,
        change: &ChangeId,
        label: &str,
    ) -> Result<(), CodeError>;

    /// The checks at the change's head now. A failed job carries the end of its log.
    fn checks(&self, repository: &str, change: &ChangeId) -> Result<Checks, CodeError>;

    /// The runs of the checks at the change's head now, with their jobs: those at an older
    /// head are not listed (DEC-0085).
    fn runs(&self, repository: &str, change: &ChangeId) -> Result<ChangeRuns, CodeError>;

    /// The whole log of the job called `job` in run `run`, as the host keeps it.
    fn job_log(&self, repository: &str, run: u64, job: &str) -> Result<String, CodeError>;

    /// The workflow file run `run` ran, read at the run's head.
    fn workflow(&self, repository: &str, run: u64) -> Result<WorkflowText, CodeError>;

    /// Asks the host to run the failed jobs of run `run` again.
    fn rerun_failed(&self, repository: &str, run: u64) -> Result<(), CodeError>;

    /// Merges the change by squash, only if its branch still is at `head`.
    fn merge(&self, repository: &str, change: &ChangeId, head: &Head) -> Result<(), CodeError>;

    fn mergeability(&self, repository: &str, change: &ChangeId) -> Result<Mergeability, CodeError>;

    /// Closes an issue of `repository` by its number, as completed. Closing a closed
    /// issue is not an error.
    fn close_issue(&self, repository: &str, number: u64) -> Result<(), CodeError>;

    /// The branch changes are merged into.
    fn base(&self, repository: &str) -> Result<String, CodeError>;

    /// The paths changed between `since` and the head of the base branch, with the old
    /// path of each rename. The entries of the answer are empty.
    fn changed_paths(&self, repository: &str, since: &str) -> Result<Changed, CodeError>;
}
