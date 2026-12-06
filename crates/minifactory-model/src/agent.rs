//! The agents of the factory, declared once (DEC-0092): name, kind, what starts it, whether
//! it has a skill, what it reads and writes. `agents list` and each agent's `--help` read
//! this table and nothing else.

use std::collections::BTreeSet;
use std::fmt;

use thiserror::Error;

use crate::settings::AgentRole;

/// Words that are subcommands of `agents`, so no agent can be named so.
pub const RESERVED: [&str; 2] = ["list", "file"];

/// Where an agent works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentKind {
    /// On one mission, from its worktree, launched by `minifactory run <MIS-ID>`.
    Mission,
    /// On the project root, writing records only, launched by `minifactory agents <name> run`.
    Factory,
}

impl AgentKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            AgentKind::Mission => "mission",
            AgentKind::Factory => "factory",
        }
    }
}

impl fmt::Display for AgentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One agent as declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentDecl {
    pub name: String,
    pub kind: AgentKind,
    /// What starts it, in words.
    pub trigger: String,
    /// What it is for.
    pub purpose: String,
    /// False for an agent declared before its skill exists: its `run` says so.
    pub has_skill: bool,
    pub reads: String,
    pub writes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AgentsError {
    #[error("an agent cannot be named {0:?}: it is a subcommand of agents")]
    Reserved(String),
    #[error("agent {0:?} is declared twice")]
    Duplicate(String),
    #[error("agent name {0:?} is not a lowercase word")]
    BadName(String),
    #[error("agent {0:?} has no known role in Settings")]
    NoRole(String),
}

/// The declared agents, in declaration order, valid by construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agents(Vec<AgentDecl>);

impl Agents {
    /// The table of `decls`, or why it cannot load: a reserved or malformed name, a name
    /// declared twice, or a name Settings has no role for.
    pub fn new(decls: Vec<AgentDecl>) -> Result<Self, AgentsError> {
        let mut seen = BTreeSet::new();
        for decl in &decls {
            let name = decl.name.as_str();
            if RESERVED.contains(&name) {
                return Err(AgentsError::Reserved(decl.name.clone()));
            }
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase()) {
                return Err(AgentsError::BadName(decl.name.clone()));
            }
            if !seen.insert(name) {
                return Err(AgentsError::Duplicate(decl.name.clone()));
            }
            if name.parse::<AgentRole>().is_err() {
                return Err(AgentsError::NoRole(decl.name.clone()));
            }
        }
        Ok(Self(decls))
    }

    /// The factory's eight agents.
    pub fn declared() -> Result<Self, AgentsError> {
        let mission = |name: &str, trigger: &str, purpose: &str, reads: &str, writes: &str| {
            decl(
                name,
                AgentKind::Mission,
                trigger,
                purpose,
                true,
                reads,
                writes,
            )
        };
        let factory = |name: &str, trigger: &str, purpose: &str, has_skill, reads, writes| {
            decl(
                name,
                AgentKind::Factory,
                trigger,
                purpose,
                has_skill,
                reads,
                writes,
            )
        };
        Self::new(vec![
            mission(
                "author",
                "a mission in draft",
                "writes the mission and cuts it into milestones",
                "the decisions, the product, the code",
                "the mission and its milestones",
            ),
            mission(
                "coder",
                "a mission ready or validated",
                "carries a mission's milestones, tests first, one commit each",
                "the mission, the code",
                "the mission's branch and its report",
            ),
            mission(
                "reviewer",
                "a mission whose milestones are in review",
                "judges the diff against the mission and the decisions",
                "the diff, the mission, the decisions",
                "findings and the verdict",
            ),
            mission(
                "fixer",
                "a mission with findings to fix",
                "fixes what a review found, one round",
                "the findings, the code",
                "the mission's branch",
            ),
            factory(
                "inspection",
                "every N missions (Settings)",
                "inspects the whole code base for what no single mission sees",
                false,
                "the code, the product, the decisions",
                "records only",
            ),
            factory(
                "steward",
                "every N missions (Settings), or the human",
                "reads the course of the project and proposes initiatives",
                true,
                "the decisions, the missions, the notes",
                "records only",
            ),
            factory(
                "product",
                "a merged mission",
                "keeps the product page in step with what merged",
                false,
                "the merged missions, the product",
                "records only",
            ),
            factory(
                "bench",
                "a bench asked by the human, the product role or the steward",
                "takes a problem through frame, research, tries and a recommendation",
                true,
                "the problem, the decisions, the Architecture, the research",
                "records only",
            ),
        ])
    }

    pub fn all(&self) -> &[AgentDecl] {
        &self.0
    }

    pub fn get(&self, name: &str) -> Option<&AgentDecl> {
        self.0.iter().find(|decl| decl.name == name)
    }
}

fn decl(
    name: &str,
    kind: AgentKind,
    trigger: &str,
    purpose: &str,
    has_skill: bool,
    reads: &str,
    writes: &str,
) -> AgentDecl {
    AgentDecl {
        name: name.to_owned(),
        kind,
        trigger: trigger.to_owned(),
        purpose: purpose.to_owned(),
        has_skill,
        reads: reads.to_owned(),
        writes: writes.to_owned(),
    }
}

#[cfg(test)]
mod tests;
