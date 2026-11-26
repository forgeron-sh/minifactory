//! Merging a mission's branch into the base in a temporary worktree, then moving the base
//! (DEC-0022, DEC-0024).
//!
//! The base is the branch checked out in the worktree the store was opened in. The merge
//! is made in a detached temporary worktree, so nothing of the human's tree is touched
//! until [`Store::move_base`], which only ever fast-forwards a clean one.

use std::path::{Path, PathBuf};

use minifactory_model::MissionId;

use crate::worktree::NAMED;
use crate::{Head, Removal, Store, StoreError};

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

        let path = self.worktree_path(&format!("merge-{mission}"))?;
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
        let identity = self.identity(&path);
        let merged = self.git_output_in(
            &path,
            &identity,
            "merge",
            &["--no-ff", "--no-edit", "-m", &message, &branch_ref],
        );
        match merged {
            Ok(_) => {}
            Err(StoreError::Rejected { reason, .. }) => {
                // A diff that fails too is no list of conflicts: the merge's own reason
                // is then the answer.
                let paths: Vec<String> = self
                    .git_output_in(&path, &[], "diff", &["--name-only", "--diff-filter=U"])
                    .map(|out| out.lines().map(str::to_owned).collect())
                    .unwrap_or_default();
                if paths.is_empty() {
                    return Err(StoreError::Rejected {
                        command: "merge",
                        reason,
                    });
                }
                self.git_output_in(&path, &[], "merge", &["--abort"])?;
                return Err(StoreError::MergeConflict { path, paths });
            }
            Err(err) => return Err(err),
        }
        let commit = self
            .git_output_in(&path, &[], "rev-parse", &["HEAD"])?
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
            .worktrees()?
            .into_iter()
            .find(|entry| entry.branch.as_deref() == Some(full.as_str()));
        let Some(entry) = checked_out else {
            // A push of the repository to itself is git's compare and swap for one ref:
            // the lease names the tip the merge started from. It is not an update of the
            // store's own refs, which only `write.rs` makes.
            let lease = format!("--force-with-lease={full}:{}", merge.tip);
            let source = format!("{}:{full}", merge.commit);
            let repository = self.common_dir().to_string_lossy().into_owned();
            // The local transport hands the receiving side none of this process's
            // configuration, so it is given its own: the repository's receive-side hooks
            // run no more than the store's other commands do.
            let swap = self.run_git(
                "push",
                &[
                    "--no-verify",
                    "--receive-pack=git -c core.hooksPath=/dev/null receive-pack",
                    &lease,
                    &repository,
                    &source,
                ],
            );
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
        let mut files = self.uncommitted(&entry.path)?;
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
        let identity = self.identity(&entry.path);
        self.git_output_in(
            &entry.path,
            &identity,
            "merge",
            &["--ff-only", &merge.commit.to_string()],
        )?;
        Ok(())
    }

    /// Removes the temporary worktree of the mission's merge, with whatever it holds.
    pub fn remove_merge_worktree(&self, mission: MissionId) -> Result<Removal, StoreError> {
        let path = self.worktree_path(&format!("merge-{mission}"))?;
        if self.worktree_at(&path)?.is_none() {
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

    /// Removes what an earlier merge left at `path`: a worktree, which only ever holds a
    /// merge that did not land. A plain folder is not one and is refused.
    fn clear_leftover(&self, path: &Path) -> Result<(), StoreError> {
        if self.worktree_at(path)?.is_some() {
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

impl Store {
    /// The user's identity stays theirs; a machine that has none gets a fixed one, so the
    /// merge commit does not depend on a configuration the orchestrator cannot see.
    fn identity(&self, dir: &Path) -> Vec<&'static str> {
        let known = self
            .git_output_in(dir, &[], "var", &["GIT_COMMITTER_IDENT"])
            .is_ok();
        if known {
            Vec::new()
        } else {
            vec!["user.name=Minifactory", "user.email=minifactory@localhost"]
        }
    }
}
