//! `minifactory overview`: one read-only line per project of `projects.toml` (DEC-0030).

mod model;
mod projects;

#[cfg(test)]
mod model_tests;
#[cfg(test)]
mod projects_tests;

use anyhow::Result;

use crate::failure::Failure;
use crate::output::Output;

pub fn run(_json: bool) -> Result<Output> {
    Err(Failure::new("overview", "not written", None).into())
}
