//! The embedded instruction texts, one per agent role (DEC-0037), each the method of a set
//! of skills of `.claude/skills/` (DEC-0011) adapted to a project that runs on Minifactory:
//!
//! - `author.md`: `write-mission` and `write-milestone`;
//! - `coder.md`: `implement-mission`, with its references `report-format.md` and `variants.md`;
//! - `reviewer.md`: `review-mission`, with its reference `note-template.md`, and
//!   `write-fix-brief`;
//! - `fixer.md`: `apply-fixes`.
//!
//! The texts and the skills are two sets kept in line by hand: a change of method touches
//! both.

use anyhow::Result;
#[cfg(test)]
use clap::Command;
use minifactory_model::Role;
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;

pub const AUTHOR: &str = include_str!("../instructions/author.md");
pub const CODER: &str = include_str!("../instructions/coder.md");
pub const REVIEWER: &str = include_str!("../instructions/reviewer.md");
pub const FIXER: &str = include_str!("../instructions/fixer.md");

/// Prints the text of an agent role. It reads nothing and needs no repository.
pub fn run(role: Role) -> Result<Output> {
    let text = match role {
        Role::Author => AUTHOR,
        Role::Coder => CODER,
        Role::Reviewer => REVIEWER,
        Role::Fixer => FIXER,
        Role::Human(_) => {
            return Err(Failure::new(
                format!("cannot print the instructions of {role}"),
                format!("{role} is not an agent role"),
                Some("give one of author, coder, reviewer, fixer".to_owned()),
            )
            .into());
        }
    };
    let lines = text.split_terminator('\n').map(str::to_owned).collect();
    Ok(Output::new(
        lines,
        json!({ "role": role.to_string(), "text": text }),
    ))
}

// Only the tests use it: no command checks a text at run time.
#[cfg(test)]
/// The commands of `text` that `commands` does not have: each `minifactory` followed by
/// one space and a word of lowercase letters and hyphens must name a top-level command,
/// and when that command has subcommands, the next word must name one of them. Returns
/// the offending words, such as `frobnicate` or `milestone finish`.
pub fn wrong_commands(text: &str, commands: &Command) -> Vec<String> {
    const MARK: &str = "minifactory ";
    let mut wrong = Vec::new();
    let mut rest = text;
    while let Some((_, tail)) = rest.split_once(MARK) {
        rest = tail;
        let (word, after) = word(rest);
        if word.is_empty() {
            continue;
        }
        let Some(command) = commands.find_subcommand(word) else {
            wrong.push(word.to_owned());
            continue;
        };
        if !command.has_subcommands() {
            continue;
        }
        let next = after.strip_prefix(' ').map_or("", |tail| word_of(tail));
        if command.find_subcommand(next).is_none() {
            wrong.push(format!("{word} {next}").trim_end().to_owned());
        }
    }
    wrong
}

#[cfg(test)]
/// The leading word of lowercase letters and hyphens, and what follows it.
fn word(text: &str) -> (&str, &str) {
    let end = text
        .find(|c: char| !(c.is_ascii_lowercase() || c == '-'))
        .unwrap_or(text.len());
    text.split_at(end)
}

#[cfg(test)]
fn word_of(text: &str) -> &str {
    word(text).0
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;
    use crate::cli::Cli;

    fn wrong(text: &str) -> Vec<String> {
        wrong_commands(text, &Cli::command())
    }

    #[test]
    fn flags_a_command_the_binary_lacks() {
        assert_eq!(wrong("run minifactory frobnicate now"), ["frobnicate"]);
    }

    #[test]
    fn flags_a_subcommand_the_binary_lacks() {
        assert_eq!(
            wrong("minifactory milestone finish MIL-0001"),
            ["milestone finish"]
        );
        assert_eq!(
            wrong("minifactory review invalid MIS-0001"),
            ["review invalid"]
        );
    }

    #[test]
    fn flags_a_command_with_subcommands_and_no_subcommand() {
        assert_eq!(wrong("run minifactory milestone\nthen stop"), ["milestone"]);
        assert_eq!(wrong("run minifactory milestone"), ["milestone"]);
    }

    #[test]
    fn accepts_the_commands_of_the_binary() {
        assert!(wrong("minifactory milestone tests-written MIL-0001 --files a").is_empty());
        assert!(wrong("`minifactory show MIS-0001`").is_empty());
        assert!(wrong("minifactory mission new --from plan.toml").is_empty());
        assert!(wrong("minifactory notebook --for MIS-0001").is_empty());
    }

    #[test]
    fn reads_a_path_or_the_product_name_as_no_command() {
        assert!(wrong(".minifactory/drives/DRV-0001/").is_empty());
        assert!(wrong("Minifactory runs the project").is_empty());
        assert!(wrong("minifactory <COMMAND>").is_empty());
    }

    #[test]
    fn the_embedded_texts_name_only_commands_of_the_binary() {
        for (role, text) in [
            ("author", AUTHOR),
            ("coder", CODER),
            ("reviewer", REVIEWER),
            ("fixer", FIXER),
        ] {
            assert_eq!(wrong(text), Vec::<String>::new(), "{role}");
        }
    }

    /// A merge round is the coder's to work and the reviewer's to judge (DEC-0042).
    #[test]
    fn the_coder_and_the_reviewer_say_what_a_merge_round_is() {
        for (role, text, words) in [
            (
                "coder",
                CODER,
                &[
                    "A merge round",
                    "merge commit",
                    "No rebase",
                    "no force push",
                    "both sides",
                    "minifactory checks",
                    "fix done",
                ][..],
            ),
            (
                "reviewer",
                REVIEWER,
                &[
                    "After a merge round",
                    "merge commit",
                    "diff since your last verdict",
                    "base brought",
                ][..],
            ),
            ("fixer", FIXER, &["Merge rounds are not yours"][..]),
        ] {
            for word in words {
                assert!(text.contains(word), "{role}: {word}");
            }
        }
    }

    /// What every text names: how to read the work, how to ask, the notebook, and the
    /// commands it never runs.
    const COMMON: [&str; 8] = [
        "minifactory show",
        "minifactory question ask",
        "--option",
        "MINIFACTORY_ANSWERS",
        "minifactory notebook",
        "minifactory mission ready",
        "minifactory merge",
        "minifactory orchestrate",
    ];

    /// A project on Minifactory has no such files and may not use Rust.
    const FORBIDDEN: [&str; 5] = ["work/", "mission.md", ".claude/", "fix-brief", "cargo"];

    fn required(role: &str) -> Vec<&'static str> {
        let own: &[&str] = match role {
            "coder" => &[
                "minifactory show",
                "minifactory milestone start",
                "minifactory milestone tests-written",
                "minifactory milestone implementation-done",
                "minifactory milestone done",
                "--files",
                "minifactory checks",
                "minifactory drive save",
                "milestones/",
                "minifactory show <MIL-ID>",
                "git worktree list",
            ],
            "fixer" => &[
                "minifactory show",
                "minifactory fix start",
                "minifactory fix done",
                "minifactory log",
                "minifactory checks",
                "fixes/",
                "minifactory show <FIX-ID>",
            ],
            "reviewer" => &[
                "minifactory show",
                "minifactory log",
                "minifactory checks",
                "minifactory review valid",
                "minifactory review not-valid",
                "--finding",
                "minifactory drive restore",
                "minifactory drive save",
                "minifactory show <FIX-ID>",
                "git worktree list",
            ],
            "author" => &[
                "minifactory mission new --from",
                "minifactory list decisions",
                "minifactory decision propose",
                "[[milestones]]",
            ],
            _ => &[],
        };
        COMMON.iter().chain(own).copied().collect()
    }

    #[test]
    fn each_text_names_the_commands_of_its_role() {
        for (role, text) in [
            ("author", AUTHOR),
            ("coder", CODER),
            ("reviewer", REVIEWER),
            ("fixer", FIXER),
        ] {
            for needed in required(role) {
                assert!(text.contains(needed), "{role} lacks {needed:?}");
            }
        }
    }

    #[test]
    fn no_text_names_a_file_of_this_repository_or_a_rust_tool() {
        for (role, text) in [
            ("author", AUTHOR),
            ("coder", CODER),
            ("reviewer", REVIEWER),
            ("fixer", FIXER),
        ] {
            for banned in FORBIDDEN {
                assert!(!text.contains(banned), "{role} holds {banned:?}");
            }
        }
    }
}
