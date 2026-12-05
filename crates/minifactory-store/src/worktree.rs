//! A mission's worktree and branch (DEC-0022): `minifactory/<MIS-ID>`, checked out at
//! `.minifactory/worktrees/<MIS-ID>/` under the main worktree's root.

use std::path::{Path, PathBuf};

use minifactory_model::MissionId;

use crate::{Head, Store, StoreError};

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
        self.status_paths(dir, &[])
    }

    /// The paths of tracked files that differ from `HEAD` in `dir`, staged or not.
    pub(crate) fn tracked_changes(&self, dir: &Path) -> Result<Vec<String>, StoreError> {
        self.status_paths(dir, &["--untracked-files=no"])
    }

    fn status_paths(&self, dir: &Path, extra: &[&str]) -> Result<Vec<String>, StoreError> {
        let mut args = vec!["--porcelain"];
        args.extend_from_slice(extra);
        let status = self.git_output_in(dir, &[], "status", &args)?;
        Ok(status
            .lines()
            .map(|line| line.get(3..).unwrap_or(line).to_owned())
            .collect())
    }

    /// Whether the mission's branch tip was merged into the main worktree's branch: that
    /// branch holds a merge commit whose non-first parent is the tip. The main worktree is
    /// asked, not this one, which may be the mission's own.
    fn merged_into_main_base(&self, mission: MissionId) -> Result<bool, StoreError> {
        let root = self.main_root()?;
        let branch_ref = format!("refs/heads/minifactory/{mission}");
        let head =
            self.git_output_in(&root, &[], "rev-parse", &["--symbolic-full-name", "HEAD"])?;
        let Some(base) = head.trim().strip_prefix("refs/heads/") else {
            return Ok(false);
        };
        if base.starts_with("minifactory/") {
            return Ok(false);
        }
        // A branch that does not exist is no merged branch.
        let Ok(tip) = self.git_output_in(&root, &[], "rev-parse", &[&branch_ref]) else {
            return Ok(false);
        };
        let tip = tip.trim();
        // A merge commit of the base whose non-first parent is the branch's tip: the
        // base holds that merge. A branch with no commit of its own, or one that moved on
        // after the merge, has none.
        let merges =
            self.git_output_in(&root, &[], "rev-list", &["--merges", "--parents", "HEAD"])?;
        Ok(merges
            .lines()
            .any(|line| line.split(' ').skip(2).any(|parent| parent == tip)))
    }

    /// Removes the mission's worktree and keeps its branch. Refused while the worktree
    /// has uncommitted changes. Once the branch is merged into the base, untracked files
    /// are not changes: they are what the checks generated for a branch now in the base.
    pub fn remove_mission_worktree(&self, mission: MissionId) -> Result<Removal, StoreError> {
        let path = self.mission_path(mission)?;
        if self.worktree_at(&path)?.is_none() {
            return Ok(Removal {
                path,
                removed: false,
            });
        }
        let merged = self.merged_into_main_base(mission)?;
        let mut files = if merged {
            self.tracked_changes(&path)?
        } else {
            self.uncommitted(&path)?
        };
        if !files.is_empty() {
            let more = files.len().saturating_sub(NAMED);
            files.truncate(NAMED);
            return Err(StoreError::WorktreeDirty { path, files, more });
        }
        // A drive restored read-only leaves folders their owner cannot write, and git
        // cannot delete a file from one. Only what is under the drives' folder is touched.
        let drives = path.join(crate::layout::LOCAL_DIR).join("drives");
        if std::fs::symlink_metadata(&drives).is_ok() {
            crate::folder::make_writable(&drives)?;
        }
        let target = path.to_string_lossy().into_owned();
        // Git refuses a worktree with untracked files unless forced. Nothing tracked is
        // changed here, and what is untracked is dropped only for a merged branch.
        if merged {
            self.run_git(
                "worktree",
                &["remove", "--force", "--end-of-options", &target],
            )?;
        } else {
            self.run_git("worktree", &["remove", "--end-of-options", &target])?;
        }
        Ok(Removal {
            path,
            removed: true,
        })
    }
}

impl Store {
    /// Whether the mission's branch is merged into the base, by one rule: the branch exists and has no commit the base lacks.
    /// False when it does not exist, when it has such a commit, and when the current
    /// branch is detached or a mission's, so there is no base.
    pub fn branch_merged(&self, mission: MissionId) -> Result<bool, StoreError> {
        // The branch first: a repository with no commit has no branch and no HEAD to
        // read either.
        let branch_ref = format!("refs/heads/minifactory/{mission}");
        if self.commit_of(&branch_ref)?.is_none() {
            return Ok(false);
        }
        // `symbolic-ref` reads HEAD without resolving it, so a branch with no commit
        // yet is a base like another, and not merged. A detached HEAD makes the quiet
        // form exit with no output at all, which `Rejected` carries as "no output".
        let head = match self.git_output("symbolic-ref", &["-q", "HEAD"]) {
            Ok(head) => head.trim().to_owned(),
            Err(StoreError::Rejected { reason, .. }) if reason == "no output" => {
                return Ok(false);
            }
            Err(err) => return Err(err),
        };
        let Some(base) = head.strip_prefix("refs/heads/") else {
            return Ok(false);
        };
        if base.starts_with("minifactory/") {
            return Ok(false);
        }
        let Some(tip) = self.commit_of(&head)? else {
            return Ok(false);
        };
        self.has_nothing_beyond(tip, &branch_ref)
    }

    /// Whether `branch_ref` has no commit that `tip` lacks: the one rule of "already
    /// merged".
    fn has_nothing_beyond(&self, tip: Head, branch_ref: &str) -> Result<bool, StoreError> {
        let ahead = self.git_output(
            "rev-list",
            &["--count", &format!("{tip}..{branch_ref}"), "--"],
        )?;
        Ok(ahead.trim() == "0")
    }

    /// The text of `path` in `HEAD` of this worktree, `None` when `HEAD` holds no such file
    /// or there is no commit. A reason git gives for a failed read is not told apart: the
    /// caller asks whether the file is committed, and for any failure it is not.
    pub fn committed_text(&self, path: &str) -> Result<Option<String>, StoreError> {
        match self.git_output("cat-file", &["blob", &format!("HEAD:{path}")]) {
            Ok(text) => Ok(Some(text)),
            Err(StoreError::Rejected { .. }) => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Whether `path` is in the index of this worktree.
    pub fn is_tracked(&self, path: &str) -> Result<bool, StoreError> {
        let listed = self.git_output("ls-files", &["--", path])?;
        Ok(!listed.trim().is_empty())
    }

    /// The commit a ref names, `None` when it does not exist.
    fn commit_of(&self, name: &str) -> Result<Option<Head>, StoreError> {
        let out = self.git_output("for-each-ref", &["--format=%(objectname)", name])?;
        let id = out.trim();
        if id.is_empty() {
            return Ok(None);
        }
        id.parse::<Head>()
            .map(Some)
            .map_err(|err| StoreError::corrupt(name, err.to_string()))
    }
}
