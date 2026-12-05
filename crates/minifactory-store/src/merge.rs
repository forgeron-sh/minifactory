//! Merging a mission's branch into the base in a temporary worktree, then moving the base
//! (DEC-0022, DEC-0024).
//!
//! The base is the branch checked out in the worktree the store was opened in. The merge
//! is made in a detached temporary worktree, so nothing of the human's tree is touched
//! until [`Store::move_base`], which only ever fast-forwards a clean one.

use std::collections::BTreeSet;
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
        if self.has_nothing_beyond(tip, &branch_ref)? {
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
        // A signature is a person's act, not the store's, and a signing program that
        // fails would read as a conflict below.
        let mut config = self.identity(&path);
        config.push("commit.gpgsign=false");
        let merged = self.git_output_in(
            &path,
            &config,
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
                return Err(StoreError::MergeConflict {
                    path,
                    paths,
                    base: base.to_owned(),
                    tip,
                });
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
    /// worktree must have no tracked change and no untracked file at a path the merge
    /// writes, and is fast-forwarded with `git merge --ff-only`. Other untracked files, such
    /// as a plan file, stay as they are. A dirty worktree or a moved tip is refused, and
    /// nothing is changed (DEC-0024).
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
            // Git's compare and swap with the old value is the one atomic move of a local
            // ref, and DEC-0026 names this as one of the two writers of `refs/heads/`.
            // The store's helper turns hooks off, so no `reference-transaction` runs.
            let swap = self.run_git(
                "update-ref",
                &[
                    "--no-deref",
                    &full,
                    &merge.commit.to_string(),
                    &merge.tip.to_string(),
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
        let mut files = self.tracked_changes(&entry.path)?;
        files.extend(self.overwritten_untracked(&entry.path, merge)?);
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

    /// The untracked files of `dir` that the fast-forward to the merge would overwrite: a
    /// file at a path the merge writes, a file where the merge needs a folder, and a file
    /// inside a folder where the merge writes a file.
    fn overwritten_untracked(
        &self,
        dir: &Path,
        merge: &PreparedMerge,
    ) -> Result<Vec<String>, StoreError> {
        let untracked = self.untracked_files(dir)?;
        if untracked.is_empty() {
            return Ok(Vec::new());
        }
        let written = self.git_output_in(
            dir,
            &[],
            "diff",
            &[
                "--name-only",
                "--no-renames",
                "-z",
                &merge.tip.to_string(),
                &merge.commit.to_string(),
            ],
        )?;
        let set: BTreeSet<&str> = untracked.iter().map(String::as_str).collect();
        let mut hits: BTreeSet<String> = BTreeSet::new();
        for path in written.split('\0').filter(|path| !path.is_empty()) {
            // The path itself, or an untracked file standing where one of its folders goes.
            for (index, _) in path.match_indices('/') {
                if set.contains(&path[..index]) {
                    hits.insert(path[..index].to_owned());
                }
            }
            if set.contains(path) {
                hits.insert(path.to_owned());
            }
            // Untracked files inside a folder the merge turns into a file.
            let inside = format!("{path}/");
            for found in set.range::<&str, _>(inside.as_str()..) {
                if !found.starts_with(&inside) {
                    break;
                }
                hits.insert((*found).to_owned());
            }
        }
        Ok(hits.into_iter().collect())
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

    /// Whether the mission's branch is merged into the base, by the rule of
    /// [`Prepared::AlreadyMerged`]: the branch exists and has no commit the base lacks.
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
    /// merged", for the merge and for the queue.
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
