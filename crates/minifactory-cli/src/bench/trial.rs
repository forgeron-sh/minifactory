//! The throwaway worktree of a try (DEC-0072): one per option, made from the commit the
//! repository is at, and gone whatever the try did.

use std::path::{Path, PathBuf};
use std::process::Command;

use minifactory_model::BenchId;

use crate::failure::Failure;
use crate::state::Store;

const WHAT: &str = "cannot make the worktree of a try";

fn git(root: &Path, args: &[&str]) -> Result<(), Failure> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|err| Failure::new(WHAT, format!("git did not run: {err}"), None))?;
    if output.status.success() {
        return Ok(());
    }
    Err(Failure::new(
        WHAT,
        format!(
            "git {} failed: {}",
            args.first().copied().unwrap_or_default(),
            String::from_utf8_lossy(&output.stderr)
        ),
        None,
    ))
}

/// Where the worktrees of tries go: the directory every worktree of the repository shares,
/// so nothing shows in `git status`.
fn folder(store: &Store, bench: BenchId, number: usize) -> PathBuf {
    store
        .common_dir()
        .join("minifactory-bench")
        .join(format!("{bench}-{number}"))
}

/// Runs `work` in a fresh detached worktree of the repository's current commit, then removes
/// the worktree. The removal happens whether `work` succeeded or not; when both fail, the
/// failure of `work` is reported and the leftover is named in it.
pub fn with_worktree<T>(
    store: &Store,
    bench: BenchId,
    number: usize,
    work: impl FnOnce(&Path) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let root = store
        .main_root()
        .map_err(|err| Failure::store(WHAT, &err))?;
    let path = folder(store, bench, number);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| Failure::new(WHAT, format!("{}: {err}", parent.display()), None))?;
    }
    let target = path.to_string_lossy().into_owned();
    // A try killed before it was removed leaves its folder and its registration behind, and
    // the next `add` would refuse for good.
    if path.exists() {
        git(
            &root,
            &["worktree", "remove", "--force", "--end-of-options", &target],
        )
        .or_else(|_| std::fs::remove_dir_all(&path).map_err(|err| Failure::new(WHAT, err, None)))?;
    }
    git(&root, &["worktree", "prune"])?;
    git(
        &root,
        &["worktree", "add", "--detach", "--end-of-options", &target],
    )?;
    let result = work(&path);
    let removed = git(
        &root,
        &["worktree", "remove", "--force", "--end-of-options", &target],
    )
    .and_then(|()| git(&root, &["worktree", "prune"]));
    match (result, removed) {
        (Ok(value), Ok(())) => Ok(value),
        (Ok(_), Err(left)) => Err(left),
        (Err(failure), Ok(())) => Err(failure),
        (Err(failure), Err(left)) => {
            Err(failure.with_also(&format!("the worktree {target} was left behind: {left}")))
        }
    }
}
