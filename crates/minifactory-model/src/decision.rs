//! The template of a decision (DEC-0068): what is decided, what we gain, what we risk, how
//! big it is, when it would be wrong and what it came from, in common language so it can
//! be read fast. A decision may also carry the delta it applies when it is accepted.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionKind {
    Product,
    Architecture,
    Process,
}

impl DecisionKind {
    pub const ALL: [DecisionKind; 3] = [
        DecisionKind::Product,
        DecisionKind::Architecture,
        DecisionKind::Process,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            DecisionKind::Product => "product",
            DecisionKind::Architecture => "architecture",
            DecisionKind::Process => "process",
        }
    }
}

impl fmt::Display for DecisionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown decision kind {0:?}, expected product, architecture or process")]
pub struct KindError(String);

impl FromStr for DecisionKind {
    type Err = KindError;

    fn from_str(input: &str) -> Result<Self, KindError> {
        DecisionKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == input)
            .ok_or_else(|| KindError(input.to_owned()))
    }
}

/// How big a decision is, from `XS` to `XL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Size {
    #[serde(rename = "XS")]
    Xs,
    #[serde(rename = "S")]
    S,
    #[serde(rename = "M")]
    M,
    #[serde(rename = "L")]
    L,
    #[serde(rename = "XL")]
    Xl,
}

impl Size {
    pub const ALL: [Size; 5] = [Size::Xs, Size::S, Size::M, Size::L, Size::Xl];

    pub const fn as_str(self) -> &'static str {
        match self {
            Size::Xs => "XS",
            Size::S => "S",
            Size::M => "M",
            Size::L => "L",
            Size::Xl => "XL",
        }
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown size {0:?}, expected XS, S, M, L or XL")]
pub struct SizeError(String);

impl FromStr for Size {
    type Err = SizeError;

    fn from_str(input: &str) -> Result<Self, SizeError> {
        Size::ALL
            .into_iter()
            .find(|size| size.as_str() == input)
            .ok_or_else(|| SizeError(input.to_owned()))
    }
}

/// The template of a decision. `gain`, `risk` and `size` are never empty: a decision that
/// does not say what it buys and what it costs is a text, not a decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub kind: DecisionKind,
    /// What is decided, in one or two sentences.
    pub decided: String,
    pub gain: String,
    pub risk: String,
    pub size: Size,
    /// What the size means here, such as "1 mission".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub size_means: String,
    /// The condition that would make the decision wrong.
    pub review_if: String,
    /// What it came from: a pitch, a bench, a question, a ticket or the human.
    pub from: String,
}

impl Template {
    /// The first field that is empty, when there is one. `size_means` may be left out.
    pub fn missing(&self) -> Option<&'static str> {
        let fields: [(&'static str, &str); 5] = [
            ("decided", &self.decided),
            ("gain", &self.gain),
            ("risk", &self.risk),
            ("review_if", &self.review_if),
            ("from", &self.from),
        ];
        fields
            .into_iter()
            .find_map(|(name, text)| text.trim().is_empty().then_some(name))
    }
}
