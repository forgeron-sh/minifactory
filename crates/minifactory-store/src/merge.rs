//! Merging a mission's branch into the base in a temporary worktree, then moving the base
//! (DEC-0022, DEC-0024).
//!
//! The base is the branch checked out in the worktree the store was opened in. The merge
//! is made in a detached temporary worktree, so nothing of the human's tree is touched
//! until [`Store::move_base`], which only ever fast-forwards a clean one.

use std::path::{Path, PathBuf};
use std::process::Command;

use minifactory_model::MissionId;

use crate::{Head, Removal, Store, StoreError};

/// How many changed paths a refusal names.
const NAMED: usize = 5;

/// A merge commit made in a temporary worktree, not yet applied to the base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedMerge {
    /// The base branch, without `refs/heads/`.
    pub base: String,
    pub commit: Head,
    /// The base's tip the merge started from.
    pub tip: Head,
    /// The temporary worktree, which holds the merge commit and, later, the checks' logs.
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
    /// The mission's branch is already an ancestor of the base: nothing was done.
    AlreadyMerged,
    Ready(PreparedMerge),
}

/// A worktree git lists, with the branch it has checked out.
struct Listed {
    path: PathBuf,
    branch: Option<String>,
}

impl Store {
    /// Merges the mission's branch into the base in a temporary worktree at
    /// `<main root>/.minifactory/worktrees/merge-<MIS-ID>/`, with a merge commit that is
    /// never a fast-forward. A worktree left there by an earlier merge is replaced. On a
    /// conflict the merge is aborted and that worktree is kept. The base does not move.
    pub fn prepare_merge(&self, mission: MissionId) -> Result<Prepared, StoreError> {
        let head = self
            .git_output("rev-parse", &["--symbolic-full-name", "HEAD"])?
            .trim()
            .to_owned();
        let Some(base) = head.strip_prefix("refs/heads/") else {
            return Err(StoreError::MergeDetached);
        };
        if base.starts_with("minifactory/") {
            return Err(StoreError::MergeOntoMissionBranch {
                branch: base.to_owned(),
            });
        }
        let branch = format!("minifactory/{mission}");
        let branch_ref = format!("refs/heads/{branch}");
        if self.commit_of(&branch_ref)?.is_none() {
            return Err(StoreError::MissionBranchMissing { branch });
        }
        let tip = self.commit_of(&head)?.ok_or_else(|| StoreError::Missing {
            reference: head.clone(),
        })?;
        let ahead = self.git_output(
            "rev-list",
            &["--count", &format!("{tip}..{branch_ref}"), "--"],
        )?;
        if ahead.trim() == "0" {
            return Ok(Prepared::AlreadyMerged);
        }

        let path = self.merge_path(mission)?;
        self.clear_leftover(&path)?;
        let target = path.to_string_lossy().into_owned();
        self.run_git(
            "worktree",
            &[
                "add",
                "--detach",
                "--end-of-options",
                &target,
                &tip.to_string(),
            ],
        )?;
        self.exclude_local_dir()?;

        let message = format!("Merge {mission} into {base}");
        let mut args = identity(&path);
        args.extend(
            ["merge", "--no-ff", "--no-edit", "-m", &message, &branch_ref].map(str::to_owned),
        );
        let merged = run_in(&path, "merge", &args)?;
        if !merged.success {
            let conflicts = run_in(
                &path,
                "diff",
                &strings(&["diff", "--name-only", "--diff-filter=U"]),
            )?;
            let paths: Vec<String> = conflicts.stdout.lines().map(str::to_owned).collect();
            if paths.is_empty() {
                return Err(StoreError::Rejected {
                    command: "merge",
                    reason: merged.reason,
                });
            }
            run_in(&path, "merge", &strings(&["merge", "--abort"]))?.ok("merge")?;
            return Err(StoreError::MergeConflict { path, paths });
        }
        let commit = run_in(&path, "rev-parse", &strings(&["rev-parse", "HEAD"]))?
            .ok("rev-parse")?
            .trim()
            .parse::<Head>()
            .map_err(|err| StoreError::Corrupt {
                reference: "HEAD".to_owned(),
                reason: err.to_string(),
            })?;
        Ok(Prepared::Ready(PreparedMerge {
            base: base.to_owned(),
            commit,
            tip,
            path,
        }))
    }

    /// Moves the base to the merge commit. Checked out nowhere, its ref is updated only if
    /// it still points at the tip the merge started from. Checked out in a worktree, that
    /// worktree must have no change, ignored files aside, and is fast-forwarded with
    /// `git merge --ff-only`. A dirty worktree or a moved tip is refused, and nothing is
    /// changed (DEC-0024).
    pub fn move_base(&self, merge: &PreparedMerge) -> Result<(), StoreError> {
        let full = format!("refs/heads/{}", merge.base);
        let actual = self.commit_of(&full)?;
        let moved = || StoreError::BaseMoved {
            base: merge.base.clone(),
            expected: merge.tip,
            actual,
            commit: merge.commit,
        };
        if actual != Some(merge.tip) {
            return Err(moved());
        }
        let checked_out = self
            .listed()?
            .into_iter()
            .find(|entry| entry.branch.as_deref() == Some(full.as_str()));
        let Some(entry) = checked_out else {
            // A push of the repository to itself is git's compare and swap for one ref:
            // the lease names the tip the merge started from. It is not an update of the
            // store's own refs, which only `write.rs` makes.
            let lease = format!("--force-with-lease={full}:{}", merge.tip);
            let source = format!("{}:{full}", merge.commit);
            let repository = self.common_dir().to_string_lossy().into_owned();
            let swap = self.run_git("push", &["--no-verify", &lease, &repository, &source]);
            return match swap {
                Ok(()) => Ok(()),
                // The ref moved between the read above and the swap.
                Err(err @ StoreError::Rejected { .. }) => Err(match self.commit_of(&full)? {
                    actual if actual != Some(merge.tip) => StoreError::BaseMoved {
                        base: merge.base.clone(),
                        expected: merge.tip,
                        actual,
                        commit: merge.commit,
                    },
                    Some(_) | None => err,
                }),
                Err(err) => Err(err),
            };
        };
        let mut files = uncommitted(&entry.path)?;
        if !files.is_empty() {
            let more = files.len().saturating_sub(NAMED);
            files.truncate(NAMED);
            return Err(StoreError::BaseDirty {
                worktree: entry.path,
                files,
                more,
                commit: merge.commit,
            });
        }
        let mut args = identity(&entry.path);
        args.extend(["merge", "--ff-only", &merge.commit.to_string()].map(str::to_owned));
        run_in(&entry.path, "merge", &args)?.ok("merge")?;
        Ok(())
    }

    /// Removes the temporary worktree of the mission's merge, with whatever it holds.
    pub fn remove_merge_worktree(&self, mission: MissionId) -> Result<Removal, StoreError> {
        let path = self.merge_path(mission)?;
        if !self.is_listed(&path)? {
            return Ok(Removal {
                path,
                removed: false,
            });
        }
        let target = path.to_string_lossy().into_owned();
        self.run_git(
            "worktree",
            &["remove", "--force", "--end-of-options", &target],
        )?;
        Ok(Removal {
            path,
            removed: true,
        })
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

    fn merge_path(&self, mission: MissionId) -> Result<PathBuf, StoreError> {
        let common = self.common_dir();
        let common = common
            .canonicalize()
            .map_err(|err| StoreError::DriveFolder {
                path: common.to_path_buf(),
                reason: err.to_string(),
            })?;
        let root = common.parent().ok_or_else(|| StoreError::NoRepository {
            reason: "the repository has no main worktree".to_owned(),
        })?;
        Ok(root
            .join(crate::layout::LOCAL_DIR)
            .join("worktrees")
            .join(format!("merge-{mission}")))
    }

    fn listed(&self) -> Result<Vec<Listed>, StoreError> {
        let listing = self.git_output("worktree", &["list", "--porcelain"])?;
        let mut entries: Vec<Listed> = Vec::new();
        for line in listing.lines() {
            if let Some(path) = line.strip_prefix("worktree ") {
                entries.push(Listed {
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

    fn is_listed(&self, path: &Path) -> Result<bool, StoreError> {
        let wanted = path.canonicalize().ok();
        Ok(self.listed()?.iter().any(|entry| {
            entry.path == path || (wanted.is_some() && entry.path.canonicalize().ok() == wanted)
        }))
    }

    /// Removes what an earlier merge left at `path`: a worktree, which only ever holds a
    /// merge that did not land. A plain folder is not one and is refused.
    fn clear_leftover(&self, path: &Path) -> Result<(), StoreError> {
        if self.is_listed(path)? {
            let target = path.to_string_lossy().into_owned();
            if path.exists() {
                self.run_git(
                    "worktree",
                    &["remove", "--force", "--end-of-options", &target],
                )?;
            } else {
                self.run_git("worktree", &["prune"])?;
            }
        }
        if path.exists() {
            return Err(StoreError::WorktreeHeld {
                path: path.to_path_buf(),
                reason: "it exists and is not a worktree of this repository".to_owned(),
            });
        }
        Ok(())
    }
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

/// What `git` printed, and whether it succeeded.
struct Ran {
    success: bool,
    stdout: String,
    reason: String,
}

impl Ran {
    fn ok(self, command: &'static str) -> Result<String, StoreError> {
        if self.success {
            Ok(self.stdout)
        } else {
            Err(StoreError::Rejected {
                command,
                reason: self.reason,
            })
        }
    }
}

/// Runs git in the worktree `dir`. The store's own helper fixes the git directory, so it
/// cannot work inside another worktree; the flags are the same as its.
fn run_in(dir: &Path, command: &'static str, args: &[String]) -> Result<Ran, StoreError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
        .args(["-c", "core.hooksPath=/dev/null", "--no-optional-locks"])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .output()
        .map_err(|source| StoreError::Transport { command, source })?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
    let reason = [text(&output.stderr), text(&output.stdout)]
        .into_iter()
        .find(|part| !part.is_empty())
        .unwrap_or_else(|| "git gave no reason".to_owned());
    Ok(Ran {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        reason: reason.lines().last().unwrap_or_default().to_owned(),
    })
}

/// The user's identity stays theirs; a machine that has none gets a fixed one, so the
/// merge commit does not depend on a configuration the orchestrator cannot see.
fn identity(dir: &Path) -> Vec<String> {
    let known =
        run_in(dir, "var", &strings(&["var", "GIT_COMMITTER_IDENT"])).is_ok_and(|ran| ran.success);
    if known {
        Vec::new()
    } else {
        strings(&[
            "-c",
            "user.name=Minifactory",
            "-c",
            "user.email=minifactory@localhost",
        ])
    }
}

/// The paths `git status --porcelain` shows in `dir`, untracked ones included and ignored
/// ones excluded.
fn uncommitted(dir: &Path) -> Result<Vec<String>, StoreError> {
    let ran = run_in(dir, "status", &strings(&["status", "--porcelain"]))?;
    Ok(ran
        .ok("status")?
        .lines()
        .map(|line| line.get(3..).unwrap_or(line).to_owned())
        .collect())
}
