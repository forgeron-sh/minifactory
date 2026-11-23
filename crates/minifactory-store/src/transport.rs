//! Moving refs to and from the authority remote. Transport calls the `git` binary,
//! because gix does not implement push; refs and objects are still read and written
//! with gix.

use std::process::Command;

use crate::layout;
use crate::read::{Stray, StrayReason};
use crate::write::Move;
use crate::{Head, Store, StoreError};

/// What a fetch did to the local Minifactory refs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fetched {
    /// Refs moved forward, or created, to what the remote holds.
    pub forwarded: Vec<String>,
    /// Refs written here on a head the remote has since moved past. They are left as
    /// they are: a push of them is refused, and the work on them must be done again on
    /// the remote's head.
    pub diverged: Vec<String>,
    /// Refs of the remote that the layout would not name, so not created here.
    pub refused: Vec<Stray>,
    /// Refs moved here whose latest commit does not hold what their history makes: an
    /// entity whose snapshot differs from its replay, or a counter moved back. They are
    /// stored all the same, so the misuse stays visible.
    pub tampered: Vec<Flagged>,
    /// Missions whose refs moved here and whose board no longer reads back.
    pub boards: Vec<Flagged>,
}

/// A ref a fetch reports, and why, on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flagged {
    pub reference: String,
    pub reason: String,
}

/// Where a fetch records what `remote` holds, apart from the local refs, so that a
/// local ref ahead of the remote is neither refused nor moved back by the fetch.
fn tracking_root(remote: &str) -> String {
    format!("refs/remotes/{remote}/minifactory/")
}

/// The lines of git's error output that say why, on one line.
fn reason(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let reasons: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| {
            line.starts_with("error:")
                || line.starts_with("fatal:")
                || line.starts_with('!')
                || line.contains("rejected")
        })
        .collect();
    if reasons.is_empty() {
        lines.last().copied().unwrap_or("no output").to_owned()
    } else {
        reasons.join("; ")
    }
}

impl Store {
    fn run_git(&self, command: &'static str, args: &[&str]) -> Result<(), StoreError> {
        let output = Command::new("git")
            .arg("--git-dir")
            .arg(self.repo.git_dir())
            .arg(command)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .output()
            .map_err(|source| StoreError::Transport { command, source })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(StoreError::Rejected {
                command,
                reason: reason(&output.stderr),
            })
        }
    }

    /// Whether `ancestor` is `head` or one of its ancestors. The store writes linear
    /// histories, so following the first parent is enough.
    fn leads_to(&self, ancestor: Head, head: Head) -> Result<bool, StoreError> {
        let mut next = Some(head);
        while let Some(current) = next {
            if current == ancestor {
                return Ok(true);
            }
            let commit = self
                .repo
                .find_commit(current.0)
                .map_err(StoreError::git("cannot read a commit"))?;
            next = commit.parent_ids().next().map(|id| Head(id.detach()));
        }
        Ok(false)
    }

    /// Fetches what `remote` holds under `refs/minifactory/`, then moves each local ref
    /// that is behind it forward, or creates it, in one transaction like any other
    /// write. A local ref ahead of the remote is left for the push; one that diverged is
    /// left as it is and reported. A ref of the remote whose name the layout would not
    /// produce, or that is symbolic, is not created or moved here, and is reported. It holds the store-wide lock, as every write of
    /// several refs does.
    pub fn fetch(&self, remote: &str) -> Result<Fetched, StoreError> {
        let _held = self.lock()?;
        self.fetch_locked(remote)
    }

    fn fetch_locked(&self, remote: &str) -> Result<Fetched, StoreError> {
        let tracking = tracking_root(remote);
        // Forced and pruned: these refs only mirror the remote, nothing is written on them.
        let refspec = format!("+{root}*:{tracking}*", root = layout::ROOT);
        self.run_git(
            "fetch",
            &[
                "--no-write-fetch-head",
                "--no-tags",
                "--prune",
                // The remote is the caller's string: never an option, whatever it starts with.
                "--end-of-options",
                remote,
                &refspec,
            ],
        )?;

        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let mut fetched = Fetched::default();
        let mut moves = Vec::new();
        for found in platform
            .prefixed(tracking.as_str())
            .map_err(StoreError::git("cannot list refs"))?
        {
            let found = found.map_err(|err| StoreError::corrupt(&tracking, err.to_string()))?;
            let name = found.name().as_bstr().to_string();
            let Some(suffix) = name.strip_prefix(&tracking) else {
                continue;
            };
            let reference = format!("{}{suffix}", layout::ROOT);
            if layout::named(&reference).is_none() {
                fetched.refused.push(Stray {
                    reference,
                    reason: StrayReason::Misnamed,
                });
                continue;
            }
            let Some(theirs) = found.target().try_id().map(|id| Head(id.to_owned())) else {
                fetched.refused.push(Stray {
                    reference,
                    reason: StrayReason::Symbolic,
                });
                continue;
            };
            let ours = self.head_of(&reference)?;
            let forward = match ours {
                None => true,
                Some(ours) if ours == theirs => false,
                Some(ours) if self.leads_to(ours, theirs)? => true,
                Some(ours) if self.leads_to(theirs, ours)? => false,
                Some(_) => {
                    fetched.diverged.push(reference);
                    continue;
                }
            };
            if forward {
                fetched.forwarded.push(reference.clone());
                moves.push(Move {
                    reference,
                    expected: ours,
                    new: theirs,
                });
            }
        }
        if !moves.is_empty() {
            self.transact(&moves)?;
        }
        Ok(fetched)
    }

    /// Pushes every local Minifactory ref to `remote` in one atomic push: the remote
    /// moves all of them or none, and refuses any that does not move forward, so a push
    /// over a stale head fails as a whole. Each ref is moved by compare-and-swap on the
    /// remote, against the value it advertised when the push began. It holds the
    /// store-wide lock, so it never reads a group that is being written.
    pub fn push(&self, remote: &str) -> Result<(), StoreError> {
        let _held = self.lock()?;
        self.push_locked(remote)
    }

    fn push_locked(&self, remote: &str) -> Result<(), StoreError> {
        // No `+`: a ref that does not move forward is refused.
        let refspec = format!("{root}*:{root}*", root = layout::ROOT);
        self.run_git(
            "push",
            &[
                "--atomic",
                "--porcelain",
                "--end-of-options",
                remote,
                &refspec,
            ],
        )
    }

    /// Fetches from the authority, then pushes to it. When a ref diverged, the push is
    /// refused as a whole and nothing moves on the authority. The store-wide lock is held
    /// from the fetch to the end of the push.
    pub fn sync(&self, remote: &str) -> Result<Fetched, StoreError> {
        let _held = self.lock()?;
        let fetched = self.fetch_locked(remote)?;
        self.push_locked(remote)?;
        Ok(fetched)
    }
}
