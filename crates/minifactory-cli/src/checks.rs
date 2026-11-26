//! The checks a repository names in `.minifactory/checks.toml` (DEC-0023): an ordered
//! list of programs that must all exit 0 before anything merges.

use std::num::NonZeroU64;

use crate::failure::Failure;

/// One check: a program and its arguments, run without a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// Also the name of its log, so it is restricted to what a file name can hold safely.
    pub name: String,
    pub command: Vec<String>,
    pub timeout_seconds: Option<NonZeroU64>,
}

/// Reads the text of the file called `file`, or the one-line failure that names it.
pub fn parse(_text: &str, _file: &str) -> Result<Vec<Check>, Failure> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests;
