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

const NAME_MAX: usize = 40;
const TIMEOUT_MAX: u64 = 86_400;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    check: Vec<Entry>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    command: Vec<String>,
    timeout_seconds: Option<i64>,
}

/// Whether `name` can be a file name under `.minifactory/checks/` and nothing else.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_MAX
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Reads the text of the file called `file`, or the one-line failure that names it. The
/// whole file is checked before any check is returned, so none runs from a file that is
/// refused.
pub fn parse(text: &str, file: &str) -> Result<Vec<Check>, Failure> {
    let refused = |why: String| {
        Failure::new(
            format!("cannot use the checks in {file}"),
            why,
            Some(FORMAT.to_owned()),
        )
    };
    let parsed: File = toml::from_str(text).map_err(|err| refused(err.message().to_owned()))?;
    if parsed.check.is_empty() {
        return Err(refused("it has no [[check]]".to_owned()));
    }
    let mut checks: Vec<Check> = Vec::new();
    for entry in parsed.check {
        let name = entry.name;
        if !valid_name(&name) {
            return Err(refused(format!(
                "the name {name:?} is not 1 to {NAME_MAX} characters from a-z, 0-9 and -, not starting with -"
            )));
        }
        if checks.iter().any(|check| check.name == name) {
            return Err(refused(format!("the name {name:?} is used twice")));
        }
        if entry.command.is_empty() {
            return Err(refused(format!("the command of {name:?} is empty")));
        }
        let timeout_seconds = match entry.timeout_seconds {
            None => None,
            Some(seconds) => Some(
                u64::try_from(seconds)
                    .ok()
                    .filter(|seconds| *seconds <= TIMEOUT_MAX)
                    .and_then(NonZeroU64::new)
                    .ok_or_else(|| {
                        refused(format!(
                            "timeout_seconds of {name:?} is {seconds}, not from 1 to {TIMEOUT_MAX}"
                        ))
                    })?,
            ),
        };
        checks.push(Check {
            name,
            command: entry.command,
            timeout_seconds,
        });
    }
    Ok(checks)
}

/// What a fix for a refused file points at.
const FORMAT: &str =
    "[[check]] with name, command (a program and its arguments) and optional timeout_seconds";

/// `minifactory checks`.
pub fn run() -> anyhow::Result<crate::output::Output> {
    Ok(crate::output::Output::new(
        Vec::new(),
        serde_json::json!({}),
    ))
}

#[cfg(test)]
mod tests;
