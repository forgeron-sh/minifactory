//! The repository and its settings that the CLI keeps: where the store writes, and which
//! remote is the authority it synchronizes with.

use std::cell::Cell;
use std::path::Path;

use crate::lock::LOCK_WAIT;
use crate::{Store, StoreError};

/// The git config key that names the authority remote.
pub const AUTHORITY_KEY: &str = "minifactory.authority";

impl Store {
    /// Opens the repository that holds `dir`, looking in its parents as git does.
    pub fn discover(dir: impl AsRef<Path>) -> Result<Self, StoreError> {
        let repo = gix::discover(dir.as_ref()).map_err(|err| StoreError::NoRepository {
            reason: err.to_string(),
        })?;
        Ok(Self {
            repo,
            holds_lock: Cell::new(false),
            lock_wait: LOCK_WAIT,
        })
    }

    /// The directory that holds the refs every worktree shares, the store's among them.
    pub fn common_dir(&self) -> &Path {
        self.repo.common_dir()
    }

    /// The root of this worktree, where `.minifactory/` lives; `None` for a bare
    /// repository.
    pub fn workdir(&self) -> Option<&Path> {
        self.repo.workdir()
    }

    /// The line of `info/exclude` that keeps the drives' folders out of the code, and the
    /// file that holds it.
    fn exclusion(&self) -> (String, std::path::PathBuf) {
        let line = format!("/{}/", crate::layout::LOCAL_DIR);
        (line, self.repo.common_dir().join("info").join("exclude"))
    }

    /// What `file` holds, empty when it does not exist.
    fn read_exclude(file: &Path) -> Result<String, StoreError> {
        match std::fs::read_to_string(file) {
            Ok(text) => Ok(text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(err) => Err(StoreError::DriveFolder {
                path: file.to_path_buf(),
                reason: err.to_string(),
            }),
        }
    }

    /// Whether `info/exclude` holds the line [`Self::exclude_local_dir`] writes. It
    /// writes nothing.
    pub fn excludes_local_dir(&self) -> Result<bool, StoreError> {
        let (line, file) = self.exclusion();
        let current = Self::read_exclude(&file)?;
        Ok(current.lines().any(|existing| existing.trim() == line))
    }

    /// Adds `/.minifactory/` to `info/exclude` in the directory every worktree shares,
    /// so the drives' folders stay out of the code's history in each of them. Returns
    /// whether the line was added; it is added once.
    pub fn exclude_local_dir(&self) -> Result<bool, StoreError> {
        let (line, file) = self.exclusion();
        let info = self.repo.common_dir().join("info");
        let fail = |err: std::io::Error| StoreError::DriveFolder {
            path: file.clone(),
            reason: err.to_string(),
        };
        let current = Self::read_exclude(&file)?;
        if current.lines().any(|existing| existing.trim() == line) {
            return Ok(false);
        }
        let mut text = current;
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&line);
        text.push('\n');
        std::fs::create_dir_all(&info).map_err(fail)?;
        std::fs::write(&file, text).map_err(fail)?;
        Ok(true)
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
        // The repository's own config alone: a global config that names the same remote
        // is not this repository's, and a clone that lacks that file would lose it.
        let local = self.git_output(
            "config",
            &[
                "--local",
                "--default",
                "",
                "--get",
                "--end-of-options",
                AUTHORITY_KEY,
            ],
        )?;
        if local.trim_end() == remote {
            return Ok(());
        }
        self.run_git(
            "config",
            &["--local", "--end-of-options", AUTHORITY_KEY, remote],
        )
    }
}
