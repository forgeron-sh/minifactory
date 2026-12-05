//! What the store reads about merges: the server merges a mission's change (DEC-0064), and
//! a clone only asks whether the base already holds a mission's branch, and reads what
//! it has committed.

use minifactory_model::MissionId;

use crate::{Head, Store, StoreError};

impl Store {
    /// Whether the mission's branch is merged into the base, by the rule of
    /// "already merged": the branch exists and has no commit the base lacks.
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
}
