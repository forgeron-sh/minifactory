//! The repository and its settings that the CLI keeps: where it is, and what its own
//! config holds.

use std::path::Path;

use crate::{Store, StoreError};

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

    /// What the repository's own config holds under `key`, `None` when it holds nothing.
    /// The repository's own config alone: a global config is not this project's.
    pub fn config_value(&self, key: &str) -> Result<Option<String>, StoreError> {
        let value = self.git_output(
            "config",
            &["--local", "--default", "", "--get", "--end-of-options", key],
        )?;
        let value = value.trim_end();
        Ok((!value.is_empty()).then(|| value.to_owned()))
    }

    /// Records `value` under `key` in the repository's own config.
    pub fn set_config_value(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.run_git("config", &["--local", "--end-of-options", key, value])
    }
}
