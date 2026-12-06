//! Who calls the CLI (DEC-0010): the human, or an agent session launched to do a role.

use std::fmt;

use minifactory_model::Role;

use crate::failure::Failure;

/// The environment variable an orchestrated agent session carries its role in.
pub const ROLE_VAR: &str = "MINIFACTORY_ROLE";

/// The actor of a command, as the log will record it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Human,
    /// Holds an agent role only: `author`, `coder`, `reviewer`, `fixer` or `steward`.
    Agent(Role),
}

impl Actor {
    /// The actor of this process, from its role marker. A value that is not UTF-8 is
    /// refused like any other unknown value, shown lossily.
    pub fn from_env() -> Result<Self, Failure> {
        match std::env::var_os(ROLE_VAR) {
            None => Self::from_marker(None),
            Some(value) => Self::from_marker(Some(&value.to_string_lossy())),
        }
    }

    /// The actor a role marker names (DEC-0012): no marker is the human, an agent role
    /// is that agent, and anything else is refused, since a session whose marker is
    /// mistyped would otherwise pass every human gate.
    pub fn from_marker(marker: Option<&str>) -> Result<Self, Failure> {
        let Some(marker) = marker else {
            return Ok(Actor::Human);
        };
        match marker.parse::<Role>() {
            Ok(role) if !role.is_human() => Ok(Actor::Agent(role)),
            Ok(_) | Err(_) => Err(Failure::new(
                format!("cannot run with {ROLE_VAR}={marker:?}"),
                "a role marker that is set must be exactly one of author, coder, reviewer, \
                 fixer, steward (DEC-0012)",
                Some(format!("unset {ROLE_VAR}, or set it to one of them")),
            )
            .refused()),
        }
    }
}

/// The actor a commit's `Written-by:` role names (DEC-0032): the human, or that agent.
impl From<Role> for Actor {
    fn from(role: Role) -> Self {
        if role.is_human() {
            Actor::Human
        } else {
            Actor::Agent(role)
        }
    }
}

impl fmt::Display for Actor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Actor::Human => f.write_str("human"),
            Actor::Agent(role) => write!(f, "agent:{role}"),
        }
    }
}

/// Refuses a human gate to an agent actor, naming the command and the role.
pub fn require_human(actor: Actor, command: &str) -> Result<(), Failure> {
    match actor {
        Actor::Human => Ok(()),
        Actor::Agent(_) => Err(Failure::new(
            format!("cannot run minifactory {command} as {actor}"),
            format!(
                "{command} is a human gate, which an agent session with a role never passes (DEC-0010)"
            ),
            Some(format!(
                "the human runs minifactory {command}, or has an agent without {ROLE_VAR} run it"
            )),
        )
        .refused()),
    }
}

/// Refuses a role-owned command to an agent of another role. The human may take any
/// step (DEC-0010): only a role marker restricts.
pub fn require_role(actor: Actor, owner: Role, command: &str) -> Result<(), Failure> {
    match actor {
        Actor::Agent(role) if role != owner => Err(Failure::new(
            format!("cannot run minifactory {command} as {actor}"),
            format!("{command} is a step of the {owner}, and this session's role is {role}"),
            Some(format!(
                "the {owner}'s session runs minifactory {command}, or the human does"
            )),
        )
        .refused()),
        Actor::Human | Actor::Agent(_) => Ok(()),
    }
}

/// [`require_role`] for this process's actor, which it returns so the command reads the
/// marker once.
pub fn owned_by(owner: Role, command: &str) -> Result<Actor, Failure> {
    let actor = Actor::from_env()?;
    require_role(actor, owner, command)?;
    Ok(actor)
}

#[cfg(test)]
mod tests {
    use minifactory_model::HumanForm;

    use super::*;

    const AGENTS: [(&str, Role); 5] = [
        ("author", Role::Author),
        ("coder", Role::Coder),
        ("reviewer", Role::Reviewer),
        ("fixer", Role::Fixer),
        ("steward", Role::Steward),
    ];

    #[test]
    fn an_agent_role_marker_makes_an_agent_actor() {
        for (marker, role) in AGENTS {
            let actor = Actor::from_marker(Some(marker)).unwrap();
            assert_eq!(actor, Actor::Agent(role));
            assert_eq!(actor.to_string(), format!("agent:{marker}"));
        }
    }

    #[test]
    fn a_role_read_from_a_commit_is_the_human_or_that_agent() {
        assert_eq!(Actor::from(Role::Human(HumanForm::Terminal)), Actor::Human);
        for (_, role) in AGENTS {
            assert_eq!(Actor::from(role), Actor::Agent(role));
        }
    }

    #[test]
    fn no_marker_is_the_human() {
        let actor = Actor::from_marker(None).unwrap();
        assert_eq!(actor, Actor::Human);
        assert_eq!(actor.to_string(), "human");
    }

    /// DEC-0012: a marker that is set but is not exactly an agent role is refused.
    #[test]
    fn any_other_marker_is_refused_on_one_line_naming_the_variable_and_the_value() {
        for marker in [
            "",
            "human",
            "human via mcp",
            "Coder",
            " coder",
            "coder ",
            "agent:coder",
            "orchestrator",
        ] {
            let line = Actor::from_marker(Some(marker))
                .expect_err(marker)
                .to_string();
            assert_eq!(line.lines().count(), 1, "{line}");
            assert!(line.contains(ROLE_VAR), "{line}");
            assert!(line.contains(&format!("{marker:?}")), "{line}");
            assert!(
                line.contains("author, coder, reviewer, fixer, steward"),
                "{line}"
            );
            assert!(
                line.contains(&format!("fix: unset {ROLE_VAR}, or set it to one of them")),
                "{line}"
            );
        }
    }

    #[test]
    fn require_human_refuses_every_agent_role_and_names_the_command_and_the_role() {
        for (marker, _) in AGENTS {
            let actor = Actor::from_marker(Some(marker)).unwrap();
            let failure = require_human(actor, "accept").unwrap_err();
            let line = failure.to_string();
            assert!(line.contains("accept"), "{line}");
            assert!(line.contains(&format!("agent:{marker}")), "{line}");
            assert!(line.contains("fix:"), "{line}");
            assert_eq!(line.lines().count(), 1, "{line}");
        }
    }

    #[test]
    fn require_human_accepts_the_human() {
        for command in ["accept", "ready", "answer", "approve"] {
            assert_eq!(require_human(Actor::Human, command), Ok(()));
        }
        assert_eq!(
            require_human(Actor::from_marker(None).unwrap(), "accept"),
            Ok(())
        );
    }

    #[test]
    fn require_role_accepts_the_owner_and_the_human_and_refuses_the_others() {
        for (owner_marker, owner) in AGENTS {
            assert_eq!(require_role(Actor::Human, owner, "step"), Ok(()));
            for (marker, role) in AGENTS {
                let result = require_role(Actor::Agent(role), owner, "step");
                if role == owner {
                    assert_eq!(result, Ok(()), "{marker}");
                } else {
                    let line = result.unwrap_err().to_string();
                    assert!(line.contains("minifactory step"), "{line}");
                    assert!(line.contains(&format!("agent:{marker}")), "{line}");
                    assert!(line.contains(owner_marker), "{line}");
                    assert!(line.contains("fix:"), "{line}");
                    assert_eq!(line.lines().count(), 1, "{line}");
                }
            }
        }
    }
}
