//! The top-level `--help`: the commands in circles (DEC-0040) and the exit codes
//! (DEC-0041). clap groups subcommands under one heading only, so the circles are written
//! here, in one place, and a test keeps them in step with the commands.

use clap::{Command, CommandFactory};

use crate::actor::Actor;
use crate::cli::Cli;

/// One circle of commands: its heading, and each command with its summary.
struct Circle {
    heading: &'static str,
    commands: &'static [(&'static str, &'static str)],
}

/// What the human does.
const WORK: Circle = Circle {
    heading: "Work",
    commands: &[
        (
            "init",
            "Set up this repository: rules.toml and the project drive",
        ),
        (
            "project",
            "Connect this repository to a project of a Minifactory server",
        ),
        ("login", "Keep the token for a server, read from stdin"),
        (
            "machine",
            "Set up or show this machine's projects and pools of runners",
        ),
        (
            "doctor",
            "Check that this machine can run the factory, and what is missing",
        ),
        (
            "runner",
            "Claim the jobs of this machine's projects and run them",
        ),
        (
            "decision",
            "Propose a decision, or accept, reject or supersede one",
        ),
        (
            "research",
            "Write research, or list and show it with how stale it is",
        ),
        (
            "mission",
            "Create a mission, validate, hold, release, resolve or abandon it",
        ),
        (
            "delivery",
            "Create a delivery, plan it, or start, review, finish or abandon it",
        ),
        (
            "pitch",
            "Write a pitch, explore and shape it, drop it, or propose the bet on it",
        ),
        (
            "initiative",
            "Create an initiative, plan it, move it, or record a reading of its measure",
        ),
        ("run", "Ask the server to run missions on a runner"),
        (
            "replay",
            "Ask for a frozen case to run under an instructions version and model",
        ),
        ("answer", "Answer an open question, blocking or not"),
        ("settings", "Show the factory's Settings, or set one key"),
        ("note", "Write a trap or a ticket, or move a trap"),
        (
            "ticket",
            "Write or list tickets, accept one out of triage or set it aside",
        ),
        (
            "bench",
            "Pose a problem for a rational decision, read a bench or drop it",
        ),
    ],
};

/// What the human reads.
const READ: Circle = Circle {
    heading: "Read",
    commands: &[
        ("show", "One entity; for a mission, its board"),
        ("logs", "The last lines of a session's log"),
        ("log", "The events of one entity, or of every entity"),
        (
            "list",
            "The entities of one type, with --state and --mission",
        ),
        ("search", "The entities that hold a text"),
        ("diff", "What changed between two saves of a drive"),
        (
            "rules",
            "What each rule of .minifactory/rules.toml would do; writes nothing",
        ),
        ("events", "Query the project's events on its server"),
    ],
};

/// What an agent session runs.
const AGENT: Circle = Circle {
    heading: "Agent",
    commands: &[
        (
            "start",
            "Write the workspace of a mission under .minifactory/",
        ),
        (
            "finish",
            "End the session, refusing while something is left undone",
        ),
        ("instructions", "Print the method of an agent role"),
        ("milestone", "The coder's steps on a milestone"),
        ("review", "The reviewer's verdict on a mission"),
        ("fix", "The fixer's steps on the items of a round"),
        ("question", "Ask the human a question"),
        (
            "report",
            "Say what slowed you down; never fails the session",
        ),
        ("drive", "Save the mission drive"),
    ],
};

/// Kept for repair and for CI: named in no list, answering `--help` by name. Only the test
/// that every command is classed reads it. `notes` is retired (DEC-0067): it only fails,
/// naming what replaced it.
#[cfg(test)]
const REPAIR: &[&str] = &["worktree", "checks", "check", "agents", "notes"];

/// Every command a circle or the repair list holds, so a test can compare them with the
/// commands clap knows.
#[cfg(test)]
fn classed() -> Vec<&'static str> {
    [&WORK, &READ, &AGENT]
        .iter()
        .flat_map(|circle| circle.commands.iter().map(|(name, _)| *name))
        .chain(REPAIR.iter().copied())
        .collect()
}

const EXIT_CODES: &str = "Exit codes:
  0    done
  1    stopped or failed: a check, a merge, a stop that needs the human
  2    wrong usage
  3    refused: a human gate run by an agent, a role whose turn it is not
  124  a session timed out";

fn circle_text(circle: &Circle) -> String {
    let width = circle
        .commands
        .iter()
        .map(|(name, _)| name.len())
        .max()
        .unwrap_or(0);
    let mut text = format!("{}:\n", circle.heading);
    for (name, summary) in circle.commands {
        text.push_str(&format!("  {name:<width$}  {summary}\n"));
    }
    text
}

/// The help of `minifactory`: the agents' circle first when `agent` is set, then the
/// human's circle and the reads, the options and the exit codes.
fn text(agent: bool) -> String {
    let mut circles = Vec::new();
    if agent {
        circles.push(circle_text(&AGENT));
    }
    circles.push(circle_text(&WORK));
    circles.push(circle_text(&READ));
    format!(
        "{{about-with-newline}}\n{{usage-heading}} {{usage}}\n\n{}\nOptions:\n{{options}}\n\n{EXIT_CODES}\n",
        circles.join("\n")
    )
}

/// The command line grammar, with the help of this process: the agents' circle first when
/// the role marker names an agent role.
pub fn command() -> Command {
    let agent = matches!(Actor::from_env(), Ok(Actor::Agent(_)));
    Cli::command().help_template(text(agent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_is_in_one_circle_or_in_the_repair_list_and_no_other_is() {
        let mut known: Vec<String> = Cli::command()
            .get_subcommands()
            .map(|command| command.get_name().to_owned())
            .filter(|name| name != "help")
            .collect();
        known.sort();
        let mut classed: Vec<String> = classed().into_iter().map(str::to_owned).collect();
        classed.sort();
        assert_eq!(classed, known);
    }

    #[test]
    fn the_human_sees_work_then_read_and_the_agent_sees_its_circle_first() {
        let human = text(false);
        assert!(!human.contains("Agent:"));
        assert!(human.find("Work:") < human.find("Read:"));
        let agent = text(true);
        assert!(agent.find("Agent:") < agent.find("Work:"));
    }

    #[test]
    fn the_help_ends_with_the_exit_codes() {
        assert!(text(false).trim_end().ends_with("124  a session timed out"));
    }
}
