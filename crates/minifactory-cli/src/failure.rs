//! What a command prints when it fails: what failed, why, and the command that fixes
//! it, on one line.

use std::fmt;

use minifactory_store::StoreError;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    what: String,
    why: String,
    fix: Option<String>,
    /// A second command that also helps, when the first fix is not the only way out.
    also: Option<String>,
    /// The exit code: 1 for a stop or a failure, 3 for a refusal (DEC-0041).
    code: u8,
}

/// The exit code of a command that failed.
pub const FAILED: u8 = 1;
/// The exit code of a command that was refused: a human gate run by an agent, a role
/// whose turn it is not, a role marker that is not one.
pub const REFUSED: u8 = 3;
/// A command line that parses but asks for something that makes no sense.
pub const USAGE: u8 = 2;

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.what, self.why)?;
        if let Some(fix) = &self.fix {
            write!(f, "; fix: {fix}")?;
        }
        if let Some(also) = &self.also {
            write!(f, "; also: {also}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Failure {}

/// A message on one line, whatever its source printed.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Failure {
    pub fn new(what: impl Into<String>, why: impl fmt::Display, fix: Option<String>) -> Self {
        Self {
            what: one_line(&what.into()),
            why: one_line(&why.to_string()),
            fix: fix.map(|fix| one_line(&fix)),
            also: None,
            code: FAILED,
        }
    }

    /// This failure with a second command after its fix.
    #[must_use]
    pub fn with_also(self, also: &str) -> Self {
        Self {
            also: Some(one_line(also)),
            ..self
        }
    }

    /// This failure as a refusal, which exits 3.
    #[must_use]
    pub fn refused(self) -> Self {
        Self {
            code: REFUSED,
            ..self
        }
    }

    /// This failure as wrong usage, which exits 2.
    #[must_use]
    pub fn usage_error(self) -> Self {
        Self {
            code: USAGE,
            ..self
        }
    }

    pub const fn code(&self) -> u8 {
        self.code
    }

    /// A store error, with the command that fixes it when there is one.
    pub fn store(what: impl Into<String>, err: &StoreError) -> Self {
        let fix = match err {
            StoreError::Locked { file } => Some(format!(
                "remove {} if no minifactory command is running",
                file.display()
            )),
            StoreError::NoRepository { .. } => {
                Some("run minifactory inside a git repository, or git init".to_owned())
            }
            StoreError::NotARemote { .. } => Some(
                "git remote add <name> <url>, then minifactory init --authority <name>".to_owned(),
            ),
            StoreError::CleanNotPushed { remote, .. } => Some(format!(
                "minifactory sync once {remote} takes it finishes the clean"
            )),
            StoreError::Git { .. }
            | StoreError::Corrupt { .. }
            | StoreError::Invalid { .. }
            | StoreError::Missing { .. }
            | StoreError::Board(_)
            | StoreError::Refused(_)
            | StoreError::Conflict { .. }
            | StoreError::Exhausted(_)
            | StoreError::Transport { .. }
            | StoreError::Rejected { .. }
            | StoreError::WorktreeHeld { .. }
            | StoreError::WorktreeDirty { .. }
            | StoreError::MergeDetached
            | StoreError::MergeOntoMissionBranch { .. }
            | StoreError::MissionBranchMissing { .. }
            | StoreError::MergeConflict { .. }
            | StoreError::BaseDirty { .. }
            | StoreError::BaseMoved { .. }
            | StoreError::NeedsGroup { .. }
            | StoreError::CounterLowered { .. }
            | StoreError::NotAllocated { .. }
            | StoreError::WrongRecord { .. }
            | StoreError::Unhashable { .. }
            | StoreError::UnreadableItem { .. }
            | StoreError::DriveRefused { .. }
            | StoreError::DriveContent { .. }
            | StoreError::DriveMoved { .. }
            | StoreError::DriveFolder { .. }
            | StoreError::NoSuchSave { .. }
            | StoreError::DriveCleaned { .. }
            | StoreError::NotCleanable(_) => None,
        };
        Self::new(what, err, fix)
    }

    /// A store error, with the store's own fix when it has one, else `fix`: a refusal
    /// of the model is fixed by looking at where the entity is, not by the store.
    pub fn store_or(what: impl Into<String>, err: &StoreError, fix: String) -> Self {
        let failure = Self::store(what, err);
        match failure.fix {
            Some(_) => failure,
            None => Self {
                fix: Some(one_line(&fix)),
                ..failure
            },
        }
    }

    /// A command line clap cannot parse.
    pub fn usage(err: &clap::Error) -> Self {
        let rendered = err.render().to_string();
        let mut lines = rendered
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty());
        let first = lines.next().unwrap_or("cannot parse the command line");
        let mut why = first
            .strip_prefix("error:")
            .unwrap_or(first)
            .trim()
            .to_owned();
        // A missing argument says what it is on the lines after its first (`<MIS-ID>`),
        // which end at clap's own `Usage:` line.
        if why.ends_with(':') {
            for line in lines.take_while(|line| !line.starts_with("Usage:")) {
                why.push(' ');
                why.push_str(line);
            }
        }
        let why = why.as_str();
        Self::new(
            "invalid command line",
            why,
            Some("minifactory --help".to_owned()),
        )
    }

    /// Any error a command returns: a failure it built, or a cause chain on one line.
    pub fn from_error(err: &anyhow::Error) -> Self {
        match err.downcast_ref::<Failure>() {
            Some(failure) => failure.clone(),
            None => Self::new("minifactory failed", format!("{err:#}"), None),
        }
    }

    /// The failure for stderr in the human form: `✗ what`, the reason indented two
    /// spaces, then `  → fix`.
    pub fn human(&self, colour: bool) -> String {
        use crate::ui::{Tone, paint_with};
        let mut text = paint_with(colour, Tone::Danger, &format!("✗ {}", self.what));
        text.push_str(&format!("\n  {}", self.why));
        if let Some(fix) = &self.fix {
            text.push_str(&format!(
                "\n  {}",
                paint_with(colour, Tone::Dim, &format!("→ {fix}"))
            ));
        }
        if let Some(also) = &self.also {
            text.push_str(&format!(
                "\n  {}",
                paint_with(colour, Tone::Dim, &format!("→ {also}"))
            ));
        }
        text
    }

    /// The failure for stderr in the plain form: one line.
    pub fn plain(&self) -> String {
        format!("minifactory: {self}")
    }

    /// The failure for stderr in the JSON form: one flat object.
    pub fn json_flat(&self) -> String {
        let mut value = json!({ "error": self.what, "why": self.why, "fix": self.fix });
        self.add_also(&mut value);
        value.to_string()
    }

    /// The failure alone, as one JSON value.
    pub fn json(&self) -> String {
        json!({ "error": self.json_value() }).to_string()
    }

    pub fn json_value(&self) -> serde_json::Value {
        let mut value = json!({
            "what": self.what,
            "why": self.why,
            "fix": self.fix,
        });
        self.add_also(&mut value);
        value
    }

    /// DEC-0041: the JSON only adds fields, so `also` is a key only when it is set.
    fn add_also(&self, value: &mut serde_json::Value) {
        if let (Some(also), Some(object)) = (&self.also, value.as_object_mut()) {
            object.insert("also".to_owned(), json!(also));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn without() -> Failure {
        Failure::new(
            "no project",
            "not a repository",
            Some("minifactory init".into()),
        )
    }

    fn with() -> Failure {
        without().with_also("minifactory view --all")
    }

    #[test]
    fn a_failure_without_also_prints_what_it_always_did() {
        let failure = without();
        assert_eq!(
            failure.human(false),
            "✗ no project\n  not a repository\n  → minifactory init"
        );
        assert_eq!(
            failure.plain(),
            "minifactory: no project: not a repository; fix: minifactory init"
        );
        assert_eq!(
            failure.json_flat(),
            r#"{"error":"no project","fix":"minifactory init","why":"not a repository"}"#
        );
        assert_eq!(
            failure.json_value(),
            serde_json::json!({"what":"no project","why":"not a repository","fix":"minifactory init"})
        );
    }

    #[test]
    fn also_is_one_more_arrow_line_in_the_human_form() {
        assert_eq!(
            with().human(false),
            "✗ no project\n  not a repository\n  → minifactory init\n  → minifactory view --all"
        );
    }

    #[test]
    fn also_follows_the_fix_in_the_plain_form() {
        assert_eq!(
            with().plain(),
            "minifactory: no project: not a repository; fix: minifactory init; also: minifactory view --all"
        );
    }

    #[test]
    fn also_is_a_key_of_both_json_forms_only_when_set() {
        let flat: serde_json::Value = serde_json::from_str(&with().json_flat()).unwrap();
        assert_eq!(flat["also"], "minifactory view --all");
        assert_eq!(with().json_value()["also"], "minifactory view --all");
        let flat: serde_json::Value = serde_json::from_str(&without().json_flat()).unwrap();
        assert!(flat.get("also").is_none(), "{flat}");
        assert!(without().json_value().get("also").is_none());
    }
}
