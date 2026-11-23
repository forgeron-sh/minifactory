//! Typed identifiers. Each one prints exactly the text it was parsed from.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// A malformed identifier. It keeps the input so the message can quote it.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid {kind} identifier {input:?}: {expected}")]
pub struct IdError {
    kind: &'static str,
    input: String,
    expected: &'static str,
}

impl IdError {
    pub(crate) fn new(kind: &'static str, input: &str, expected: &'static str) -> Self {
        Self {
            kind,
            input: input.to_owned(),
            expected,
        }
    }
}

/// Parses `<prefix>-<digits>` in its canonical form only: at least four digits and no
/// leading zero beyond the padding, so printing the value gives the input back.
fn parse_numbered(
    kind: &'static str,
    prefix: &str,
    expected: &'static str,
    input: &str,
) -> Result<u32, IdError> {
    let fail = || IdError::new(kind, input, expected);
    let digits = input
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('-'))
        .ok_or_else(fail)?;
    if digits.len() < 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(fail());
    }
    let number: u32 = digits.parse().map_err(|_| fail())?;
    if format!("{number:04}") != digits {
        return Err(fail());
    }
    Ok(number)
}

macro_rules! numbered_id {
    ($(#[$doc:meta])* $name:ident, $prefix:literal, $kind:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u32);

        impl $name {
            pub const fn new(number: u32) -> Self {
                Self(number)
            }

            pub const fn number(self) -> u32 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!($prefix, "-{:04}"), self.0)
            }
        }

        impl FromStr for $name {
            type Err = IdError;

            fn from_str(input: &str) -> Result<Self, IdError> {
                parse_numbered(
                    $kind,
                    $prefix,
                    concat!("expected ", $prefix, "- followed by at least 4 digits"),
                    input,
                )
                .map(Self)
            }
        }
    };
}

numbered_id!(
    /// `MIS-0001`.
    MissionId,
    "MIS",
    "mission"
);
numbered_id!(
    /// `DEC-0001`.
    DecisionId,
    "DEC",
    "decision"
);

/// The name a mission or an agent uses to refer to a drive: letters, digits and `-`, so
/// it can also be a folder name and a ref component. A mission's own drive reuses the
/// mission identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DriveId(String);

impl DriveId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DriveId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for DriveId {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        let valid = !input.starts_with('-')
            && !input.is_empty()
            && input
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if valid {
            Ok(Self(input.to_owned()))
        } else {
            Err(IdError::new(
                "drive",
                input,
                "expected letters, digits and '-', not starting with '-'",
            ))
        }
    }
}

impl From<MissionId> for DriveId {
    fn from(mission: MissionId) -> Self {
        Self(mission.to_string())
    }
}

#[cfg(test)]
mod tests;
