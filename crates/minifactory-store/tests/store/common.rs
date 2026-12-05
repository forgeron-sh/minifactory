//! Helpers shared by the store's tests. They drive the `git` binary directly, so what
//! they write and check does not depend on the store's own code.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use minifactory_store::Store;
use tempfile::TempDir;

/// Runs git in `dir` and returns its trimmed output. Fails the test when git fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    git_with_input(dir, args, &[])
}

pub fn git_with_input(dir: &Path, args: &[&str], input: &[u8]) -> String {
    git_with_env(dir, args, input, &[])
}

/// [`git_with_input`] with more variables in the environment of the command.
pub fn git_with_env(dir: &Path, args: &[&str], input: &[u8], env: &[(&str, &str)]) -> String {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        // A machine's global configuration may sign commits with a program that fails.
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "commit.gpgsign")
        .env("GIT_CONFIG_VALUE_0", "false")
        .envs(env.iter().copied())
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@localhost")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@localhost")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A git repository in a temporary directory, removed with the value.
pub struct Repo {
    _dir: TempDir,
    pub path: PathBuf,
}

impl Repo {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repo");
        std::fs::create_dir(&path).unwrap();
        git(&path, &["init", "-q"]);
        Self { _dir: dir, path }
    }

    pub fn store(&self) -> Store {
        Store::open(&self.path).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.path, args)
    }

    /// Where a ref points, or `None` when it does not exist.
    pub fn ref_target(&self, name: &str) -> Option<String> {
        let out = git(
            &self.path,
            &["for-each-ref", "--format=%(objectname)", name],
        );
        (!out.is_empty()).then_some(out)
    }
}
