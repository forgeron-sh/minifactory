//! The roles that act on a mission.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// How a human acted. The log keeps the two apart because the guarantee is weaker when
/// a human confirmed through an agent client than at a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HumanForm {
    Terminal,
    Mcp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Author,
    Coder,
    Reviewer,
    Fixer,
    Human(HumanForm),
}

impl Role {
    pub const ALL: [Role; 6] = [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Human(HumanForm::Terminal),
        Role::Human(HumanForm::Mcp),
    ];

    pub const fn is_human(self) -> bool {
        match self {
            Role::Human(HumanForm::Terminal | HumanForm::Mcp) => true,
            Role::Author | Role::Coder | Role::Reviewer | Role::Fixer => false,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Role::Author => "author",
            Role::Coder => "coder",
            Role::Reviewer => "reviewer",
            Role::Fixer => "fixer",
            Role::Human(HumanForm::Terminal) => "human",
            Role::Human(HumanForm::Mcp) => "human via mcp",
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
