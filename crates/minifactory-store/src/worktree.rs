//! A mission's worktree and branch (DEC-0022): `minifactory/<MIS-ID>`, checked out at
//! `.minifactory/worktrees/<MIS-ID>/` under the main worktree's root.

use std::path::{Path, PathBuf};

use minifactory_model::MissionId;

use crate::{Store, StoreError};

/// The worktree of a mission, after an add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionWorktree {
    pub path: PathBuf,
    /// False when the worktree was already there on the mission's branch.
    pub created: bool,
}

/// What a removal did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub path: PathBuf,
    /// False when no worktree existed.
    pub removed: bool,
}

/// How many uncommitted files a refusal names.
pub(crate) const NAMED: usize = 5;

/// One entry of `git worktree list --porcelain`: where it is and the branch it holds.
pub(crate) struct Entry {
    pub(crate) path: PathBuf,
    pub(crate) branch: Option<String>,
}

impl Store {
    /// The root of the main worktree: the parent of the directory every worktree shares.
    pub fn main_root(&self) -> Result<PathBuf, StoreError> {
        let common = self.common_dir();
        let common = common
            .canonicalize()
            .map_err(|err| StoreError::DriveFolder {
                path: common.to_path_buf(),
                reason: err.to_string(),
            })?;
        common
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| StoreError::NoRepository {
                reason: "the repository has no main worktree".to_owned(),
            })
    }

    /// Where a worktree the store makes is, by its folder name.
    pub(crate) fn worktree_path(&self, name: &str) -> Result<PathBuf, StoreError> {
        Ok(self
            .main_root()?
            .join(crate::layout::LOCAL_DIR)
            .join("worktrees")
            .join(name))
    }

    fn mission_path(&self, mission: MissionId) -> Result<PathBuf, StoreError> {
        self.worktree_path(&mission.to_string())
    }

    pub(crate) fn worktrees(&self) -> Result<Vec<Entry>, StoreError> {
        let listing = self.git_output("worktree", &["list", "--porcelain"])?;
        let mut entries: Vec<Entry> = Vec::new();
        for line in listing.lines() {
            if let Some(path) = line.strip_prefix("worktree ") {
                entries.push(Entry {
                    path: PathBuf::from(path),
                    branch: None,
                });
            } else if let (Some(branch), Some(last)) =
                (line.strip_prefix("branch "), entries.last_mut())
            {
                last.branch = Some(branch.to_owned());
            }
        }
        Ok(entries)
    }

    /// The worktree git lists at `path`, if any.
    pub(crate) fn worktree_at(&self, path: &Path) -> Result<Option<Entry>, StoreError> {
        let wanted = path.canonicalize().ok();
        Ok(self.worktrees()?.into_iter().find(|entry| {
            entry.path == path || (wanted.is_some() && entry.path.canonicalize().ok() == wanted)
        }))
    }

    fn branch_exists(&self, name: &str) -> Result<bool, StoreError> {
        let out = self.git_output(
            "for-each-ref",
            &["--format=%(objectname)", &format!("refs/heads/{name}")],
        )?;
        Ok(!out.trim().is_empty())
    }

    /// The path of the mission's worktree when git lists one there, `None` otherwise: a
    /// plain folder at that path is not one.
    pub fn mission_worktree(&self, mission: MissionId) -> Result<Option<PathBuf>, StoreError> {
        let path = self.mission_path(mission)?;
        Ok(self.worktree_at(&path)?.map(|_| path))
    }

    /// Creates the mission's branch and worktree, or finds them. The branch starts at
    /// the commit of the branch this worktree has checked out, and an existing branch is
    /// checked out as it is, never moved.
    pub fn add_mission_worktree(&self, mission: MissionId) -> Result<MissionWorktree, StoreError> {
        let path = self.mission_path(mission)?;
        let branch = format!("minifactory/{mission}");
        let full = format!("refs/heads/{branch}");
        let held = |reason: String| StoreError::WorktreeHeld {
            path: path.clone(),
            reason,
        };
        if let Some(entry) = self.worktree_at(&path)? {
            if entry.branch.as_deref() != Some(full.as_str()) {
                let on = entry.branch.as_deref().unwrap_or("a detached HEAD");
                return Err(held(format!("it is a worktree on {on}, not on {branch}")));
            }
            self.exclude_local_dir()?;
            return Ok(MissionWorktree {
                path,
                created: false,
            });
        }
        if path.exists() {
            return Err(held(
                "it exists and is not a worktree of this repository".to_owned(),
            ));
        }
        let target = path.to_string_lossy().into_owned();
        if self.branch_exists(&branch)? {
            self.run_git("worktree", &["add", "--end-of-options", &target, &branch])?;
        } else {
            let base = self
                .git_output("rev-parse", &["--symbolic-full-name", "HEAD"])?
                .trim()
                .to_owned();
            if !base.starts_with("refs/heads/") {
                return Err(held(format!(
                    "HEAD is detached, so there is no base branch to start {branch} from"
                )));
            }
            self.run_git(
                "worktree",
                &["add", "-b", &branch, "--end-of-options", &target, &base],
            )?;
        }
        self.exclude_local_dir()?;
        Ok(MissionWorktree {
            path,
            created: true,
        })
    }

    /// The paths `git status --porcelain` shows in `dir`, untracked ones included and
    /// ignored ones excluded.
    pub(crate) fn uncommitted(&self, dir: &Path) -> Result<Vec<String>, StoreError> {
        let status = self.git_output_in(dir, &[], "status", &["--porcelain"])?;
        Ok(status
            .lines()
            .map(|line| line.get(3..).unwrap_or(line).to_owned())
            .collect())
    }

    /// Removes the mission's worktree and keeps its branch. Refused while the worktree
    /// has uncommitted changes.
    pub fn remove_mission_worktree(&self, mission: MissionId) -> Result<Removal, StoreError> {
        let path = self.mission_path(mission)?;
        if self.worktree_at(&path)?.is_none() {
            return Ok(Removal {
                path,
                removed: false,
            });
        }
        let mut files = self.uncommitted(&path)?;
        if !files.is_empty() {
            let more = files.len().saturating_sub(NAMED);
            files.truncate(NAMED);
            return Err(StoreError::WorktreeDirty { path, files, more });
        }
        // A drive restored read-only leaves folders their owner cannot write, and git
        // cannot delete a file from one. Only what is under the drives' folder is touched.
        let drives = path.join(crate::layout::LOCAL_DIR).join("drives");
        if std::fs::symlink_metadata(&drives).is_ok() {
            crate::drive::make_writable(&drives)?;
        }
        let target = path.to_string_lossy().into_owned();
        self.run_git("worktree", &["remove", "--end-of-options", &target])?;
        Ok(Removal {
            path,
            removed: true,
        })
    }
}
