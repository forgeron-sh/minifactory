//! The repository and its settings that the CLI keeps: where the store writes, and which
//! remote is the authority it synchronizes with.

use std::path::Path;

use crate::{Store, StoreError};

/// The git config key that names the authority remote.
pub const AUTHORITY_KEY: &str = "minifactory.authority";

impl Store {
    /// Opens the repository that holds `dir`, looking in its parents as git does.
    pub fn discover(dir: impl AsRef<Path>) -> Result<Self, StoreError> {
        let repo = gix::discover(dir.as_ref()).map_err(|err| StoreError::NoRepository {
            reason: err.to_string(),
        })?;
        Ok(Self { repo })
    }

    /// The directory that holds the refs every worktree shares, the store's among them.
    pub fn common_dir(&self) -> &Path {
        self.repo.common_dir()
    }

    /// The names of the configured remotes, in name order.
    pub fn remotes(&self) -> Vec<String> {
        self.repo
            .remote_names()
            .into_iter()
            .map(|name| name.to_string())
            .collect()
    }

    /// The authority recorded in the repository's config, if any. It is a remote's name,
    /// unless someone edited the config by hand: the caller checks it is one.
    pub fn authority(&self) -> Option<String> {
        self.repo
            .config_snapshot()
            .string(AUTHORITY_KEY)
            .map(|value| value.to_string())
    }

    /// Records `remote` as the authority, in the repository's own config. The store names
    /// its tracking refs after the remote, so only a configured remote's name is accepted:
    /// a URL or a path would make every fetch fail while pushes still went through.
    pub fn set_authority(&self, remote: &str) -> Result<(), StoreError> {
        let remotes = self.remotes();
        if !remotes.iter().any(|name| name == remote) {
            return Err(StoreError::NotARemote {
                name: remote.to_owned(),
                remotes,
            });
        }
        if self.authority().as_deref() == Some(remote) {
            return Ok(());
        }
        self.run_git(
            "config",
            &["--local", "--end-of-options", AUTHORITY_KEY, remote],
        )
    }
}
