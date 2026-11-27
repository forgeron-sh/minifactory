//! The list of projects: `projects.toml` in the user's configuration directory.

use std::path::{Path, PathBuf};

use crate::failure::Failure;
use crate::run::{ConfigVars, Platform};

/// The file name, beside `agent.toml`.
pub const FILE: &str = "projects.toml";

/// One project of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
}

/// Where `projects.toml` is, as text, so the Windows form keeps `\` on any host.
pub fn location(_platform: Platform, _vars: &ConfigVars<'_>) -> Result<PathBuf, String> {
    Err("not written".to_owned())
}

/// The projects `text` lists, in file order; `file` names the file in every refusal.
pub fn missing(file: &Path) -> Failure {
    Failure::new(
        format!("cannot use {}", file.display()),
        "not written",
        None,
    )
}

pub fn parse(_text: &str, file: &Path) -> Result<Vec<Project>, Failure> {
    Err(Failure::new(
        format!("cannot use {}", file.display()),
        "not written",
        None,
    ))
}
