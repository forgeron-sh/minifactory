//! `minifactory overview`: one read-only line per project of `projects.toml` (DEC-0030).

mod model;
mod projects;
mod screen;

#[cfg(test)]
mod model_tests;
#[cfg(test)]
mod projects_tests;
#[cfg(test)]
mod screen_tests;

use std::io::IsTerminal;

use anyhow::Result;

use crate::failure::Failure;
use crate::output::Output;

use self::model::{Line, read_all};

/// The overview as printed: one line per project, or one JSON value.
pub fn printed(lines: &[Line]) -> Output {
    Output::new(
        lines.iter().map(Line::text).collect(),
        serde_json::json!({ "projects": lines.iter().map(Line::json).collect::<Vec<_>>() }),
    )
}

pub fn run(json: bool) -> Result<Output> {
    let file = projects::path()?;
    let projects = projects::load(&file)?;
    if !json && std::io::stdout().is_terminal() {
        return Err(Failure::new("overview", "the screen is not written", None).into());
    }
    Ok(printed(&read_all(&projects, crate::write::now())))
}
