//! The frozen case of the replay set (DEC-0088) and the score of a replay against its
//! reference outcome. Reading a case from text is not I/O; running it is a runner's job.

use serde::Deserialize;
use thiserror::Error;

/// The shortest and longest commit hash a case may name as its base.
const BASE_LEN: std::ops::RangeInclusive<usize> = 7..=64;

/// Why a case is in the set: it went well and must keep going well, or it failed and
/// measures what the factory cannot do yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaseKind {
    Regression,
    Capability,
}

/// What a run ended with, and what the reference of a case holds: whether the merged
/// diff's tests pass, and how many blocks the review raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    pub tests_pass: bool,
    pub blocks: u32,
}

/// The score of a replay. A single comparison, not a verdict: whether a change helps is
/// judged on paired runs, which is another mission's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    pub tests_pass: bool,
    /// Blocks above the reference's; fewer blocks than the reference score zero, so that
    /// a lucky review does not cancel a failure elsewhere.
    pub extra_blocks: u32,
}

impl Score {
    pub const fn of(reference: Outcome, replayed: Outcome) -> Self {
        Self {
            tests_pass: replayed.tests_pass,
            extra_blocks: replayed.blocks.saturating_sub(reference.blocks),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReplayError {
    #[error("the case is malformed: {0}")]
    Malformed(String),
    #[error("the base {0:?} is not a commit hash of 7 to 64 hexadecimal digits")]
    BadBase(String),
    #[error("the case holds no mission")]
    EmptyMission,
    #[error("the case has no name, or one that is not lowercase words joined by `-`: {0:?}")]
    BadName(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    name: String,
    kind: CaseKind,
    base: String,
    mission: String,
    reference: Outcome,
}

/// A frozen mission: its base commit, the mission as it was validated and the reference
/// outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayCase {
    name: String,
    kind: CaseKind,
    base: String,
    mission: String,
    reference: Outcome,
}

impl ReplayCase {
    /// Reads a case from its TOML text and checks it.
    pub fn parse(text: &str) -> Result<Self, ReplayError> {
        let raw: Raw =
            toml::from_str(text).map_err(|err| ReplayError::Malformed(err.message().to_owned()))?;
        let word = |part: &str| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        };
        if !raw.name.split('-').all(word) {
            return Err(ReplayError::BadName(raw.name));
        }
        if !BASE_LEN.contains(&raw.base.len()) || !raw.base.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(ReplayError::BadBase(raw.base));
        }
        if raw.mission.trim().is_empty() {
            return Err(ReplayError::EmptyMission);
        }
        Ok(Self {
            name: raw.name,
            kind: raw.kind,
            base: raw.base,
            mission: raw.mission,
            reference: raw.reference,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn kind(&self) -> CaseKind {
        self.kind
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn mission(&self) -> &str {
        &self.mission
    }

    pub const fn reference(&self) -> Outcome {
        self.reference
    }
}
