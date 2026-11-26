//! `minifactory merge`: a done mission's branch is merged into the base in a temporary
//! worktree, checked, and the base moved (DEC-0022, DEC-0023, DEC-0024).

use std::path::Path;

use crate::failure::Failure;
use crate::output::Output;

pub fn run(_input: &str) -> anyhow::Result<Output> {
    let _unused = tail(Path::new("."));
    Err(Failure::new("cannot merge", "not written yet", None).into())
}

/// The last lines of the log at `path`, as far as it can be read.
fn tail(_path: &Path) -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests;
