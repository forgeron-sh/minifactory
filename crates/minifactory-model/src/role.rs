//! The roles that act on a mission.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// How a human acted. DEC-0010 leaves the terminal as the only form: a human gate is
/// never confirmed through an agent client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HumanForm {
    Terminal,
}

/// Written as its text in a snapshot, and read back through the same parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Role {
    Author,
    Coder,
    Reviewer,
    Fixer,
    /// Launched by `run --steward`, bound to the project and not to a mission (DEC-0051).
    Steward,
    Human(HumanForm),
    /// The project's own policy acting when a delay has passed (DEC-0074): not a person
    /// and not an agent, so a human gate never counts it as the human (DEC-0010). Only the
    /// server writes it, from its own sweep.
    Policy,
}

impl Role {
    pub const ALL: [Role; 7] = [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
        Role::Human(HumanForm::Terminal),
        Role::Policy,
    ];

    pub const fn is_human(self) -> bool {
        match self {
            Role::Human(HumanForm::Terminal) => true,
            Role::Author
            | Role::Coder
            | Role::Reviewer
            | Role::Fixer
            | Role::Steward
            | Role::Policy => false,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Role::Author => "author",
            Role::Coder => "coder",
            Role::Reviewer => "reviewer",
            Role::Fixer => "fixer",
            Role::Steward => "steward",
            Role::Human(HumanForm::Terminal) => "human",
            Role::Policy => "policy",
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown role {0:?}")]
pub struct RoleError(String);

impl TryFrom<String> for Role {
    type Error = RoleError;

    fn try_from(text: String) -> Result<Self, RoleError> {
        text.parse()
    }
}

impl From<Role> for String {
    fn from(role: Role) -> Self {
        role.as_str().to_owned()
    }
}

impl FromStr for Role {
    type Err = RoleError;

    fn from_str(input: &str) -> Result<Self, RoleError> {
        Role::ALL
            .into_iter()
            .find(|role| role.as_str() == input)
            .ok_or_else(|| RoleError(input.to_owned()))
    }
}

#[cfg(test)]
mod tests;
