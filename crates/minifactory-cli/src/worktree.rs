//! `minifactory worktree`: a mission's branch and worktree, with its drives restored there
//! (DEC-0022).

use anyhow::Result;

use crate::failure::Failure;
use crate::output::Output;

pub fn run(_id: &str, _remove: bool) -> Result<Output> {
    Err(Failure::new("cannot run minifactory worktree", "not implemented", None).into())
}
