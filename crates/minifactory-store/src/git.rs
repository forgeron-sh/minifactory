//! The `git` binary, for what gix does not implement (push, worktrees, merge). Every
//! call runs with the configuration of the user, minus what would change or break it.

use std::path::Path;
use std::process::Command;

use crate::{Store, StoreError};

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

/// Why a push was refused, on one line: the porcelain lines of stdout that start with
/// `!`, which name each ref and what the authority said about it, then every line of
/// stderr but git's advice, which holds the authority's own words (`remote: ...`) and
/// the failures that name no ref. The filter of [`reason`] drops both.
fn push_reason(stdout: &[u8], stderr: &[u8]) -> String {
    let stdout = String::from_utf8_lossy(stdout);
    let stderr = String::from_utf8_lossy(stderr);
    let refused = stdout.lines().map(str::trim).filter(|l| l.starts_with('!'));
    let said = stderr
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("hint:"));
    let lines: Vec<&str> = refused.chain(said).collect();
    if lines.is_empty() {
        "no output".to_owned()
    } else {
        lines.join("; ")
    }
}

impl Store {
    pub(crate) fn run_git(&self, command: &'static str, args: &[&str]) -> Result<(), StoreError> {
        self.git_output(command, args).map(|_| ())
    }

    /// What git printed on stdout, when it succeeded.
    pub(crate) fn git_output(
        &self,
        command: &'static str,
        args: &[&str],
    ) -> Result<String, StoreError> {
        self.git_in(None, &[], command, args)
    }

    /// [`Self::git_output`] run in the worktree `dir`, which may be another worktree than
    /// the one this store was opened in: git is told the directory instead of this
    /// store's git directory, and finds that worktree's own. `config` is `-c` pairs
    /// (`key=value`) added to the store's own.
    pub(crate) fn git_output_in(
        &self,
        dir: &Path,
        config: &[&str],
        command: &'static str,
        args: &[&str],
    ) -> Result<String, StoreError> {
        self.git_in(Some(dir), config, command, args)
    }

    fn git_in(
        &self,
        dir: Option<&Path>,
        config: &[&str],
        command: &'static str,
        args: &[&str],
    ) -> Result<String, StoreError> {
        let mut git = Command::new("git");
        // A relative URL of a remote is read against the process's directory, which is
        // wherever the human or a mission's worktree put it. Git itself reads it
        // against the main worktree when run there, so the store runs there too. A
        // store with no working tree keeps the process's directory.
        if dir.is_none() && self.workdir().is_some() {
            git.current_dir(self.main_root()?);
        }
        match dir {
            // Read-only commands of a worktree would otherwise refresh its index.
            Some(dir) => git.arg("-C").arg(dir).arg("--no-optional-locks"),
            None => git.arg("--git-dir").arg(self.repo.git_dir()),
        };
        let output = git
            // A fetch runs `git maintenance run --auto`, which can pack refs and objects
            // in this repository while another writer of the store reads or writes
            // them: loose refs vanish mid-listing and objects move. The store's own
            // transport never starts that work; a human runs it when no writer does.
            .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
            // What else of the user's configuration would change or break a push of
            // the refs it pushes: push negotiation runs a fetch of its own before the
            // push, a signed push fails on an authority that does not take one, and a
            // pre-push hook is written for code, so it may refuse refs it does not know.
            // Credentials and URL rewrites stay the user's: they say how to reach the
            // authority, which the store does not decide.
            .args([
                "-c",
                "push.negotiate=false",
                "-c",
                "push.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(config.iter().flat_map(|pair| ["-c", pair]))
            .arg(command)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .output()
            .map_err(|source| StoreError::Transport { command, source })?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            let reason = if command == "push" {
                push_reason(&output.stdout, &output.stderr)
            } else {
                reason(&output.stderr)
            };
            Err(StoreError::Rejected { command, reason })
        }
    }
}

impl Store {
    /// Pushes the local branch `branch` to the remote's branch of the same name, never
    /// forced: a branch that does not move forward on the remote is refused and left.
    pub fn push_branch(&self, remote: &str, branch: &str) -> Result<(), StoreError> {
        let refspec = format!("refs/heads/{branch}:refs/heads/{branch}");
        self.run_git(
            "push",
            &["--porcelain", "--end-of-options", remote, &refspec],
        )
    }

    /// The branch the remote's HEAD names, `None` when it names nothing: a HEAD that
    /// names a branch the remote does not have yet is not listed by git.
    pub fn remote_default_branch(&self, remote: &str) -> Result<Option<String>, StoreError> {
        let listed = self.git_output(
            "ls-remote",
            &["--symref", "--end-of-options", remote, "HEAD"],
        )?;
        Ok(listed.lines().find_map(|line| {
            let (target, name) = line.split_once('\t')?;
            let branch = target.strip_prefix("ref: refs/heads/")?;
            (name == "HEAD").then(|| branch.to_owned())
        }))
    }
}
