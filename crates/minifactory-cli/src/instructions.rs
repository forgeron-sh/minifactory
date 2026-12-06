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
//! both. They differ in one place only, where a note goes: the texts write typed notes
//! with `minifactory note` and read them with `minifactory notes`, while the skills keep
//! writing `work/notebook/` files, because this repository does not run on Minifactory
//! (DEC-0001) and has no store to write notes in.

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
pub const STEWARD: &str = include_str!("../instructions/steward.md");

/// One role's method as a skill (DEC-0116): the folder `start` writes into the skills
/// folder of the agent tool.
#[derive(Debug, Clone, Copy)]
pub struct Skill {
    pub name: &'static str,
    pub description: &'static str,
    pub body: &'static str,
}

/// The skill of `role`, none for a role with no method of its own.
pub fn skill_of(role: Role) -> Option<Skill> {
    let (name, description, body) = match role {
        Role::Author => (
            "minifactory-write-mission",
            "Use when launched as the `author` of a Minifactory mission: turns an intent into a mission with checklist, scope and milestones a coder can carry out alone.",
            AUTHOR,
        ),
        Role::Coder => (
            "minifactory-implement-mission",
            "Use when launched as the `coder` of a Minifactory mission, or when resuming one: carries every milestone and checklist line to tested, committed and reported code, tests first.",
            CODER,
        ),
        Role::Reviewer => (
            "minifactory-review-mission",
            "Use when launched as the `reviewer` of a Minifactory mission: decides whether the result is true at this commit and writes the verdict and the notes.",
            REVIEWER,
        ),
        Role::Fixer => (
            "minifactory-apply-fixes",
            "Use when launched as the `fixer` of a Minifactory mission: works the open round's fix items one by one, tests first, and reports.",
            FIXER,
        ),
        Role::Steward | Role::Human(_) | Role::Policy => return None,
    };
    Some(Skill {
        name,
        description,
        body,
    })
}

impl Skill {
    /// The `SKILL.md` an agent tool loads: its front matter, then the method.
    pub fn file(&self) -> String {
        format!(
            "---\nname: {}\ndescription: {}\n---\n\n{}",
            self.name, self.description, self.body
        )
    }
}

/// The method of a role as text: the skill's body, or the steward's, which has no skill.
pub fn text_of(role: Role) -> Option<&'static str> {
    match role {
        Role::Steward => Some(STEWARD),
        Role::Author | Role::Coder | Role::Reviewer | Role::Fixer => {
            skill_of(role).map(|skill| skill.body)
        }
        Role::Human(_) | Role::Policy => None,
    }
}

/// Every skill the binary embeds.
pub fn all_skills() -> Vec<Skill> {
    [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer]
        .into_iter()
        .filter_map(skill_of)
        .collect()
}

/// Prints the text of an agent role. It reads nothing and needs no repository.
pub fn run(role: Role) -> Result<Output> {
    let text = match role {
        Role::Author => AUTHOR,
        Role::Coder => CODER,
        Role::Reviewer => REVIEWER,
        Role::Fixer => FIXER,
        Role::Steward => STEWARD,
        Role::Human(_) | Role::Policy => {
            return Err(Failure::new(
                format!("cannot print the instructions of {role}"),
                format!("{role} is not an agent role"),
                Some("give one of author, coder, reviewer, fixer, steward".to_owned()),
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
            ("steward", STEWARD),
        ] {
            assert_eq!(wrong(text), Vec::<String>::new(), "{role}");
        }
    }

    #[test]
    fn each_working_role_has_a_skill_named_after_its_method() {
        let names: Vec<_> = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer]
            .into_iter()
            .map(|role| skill_of(role).map(|skill| skill.name))
            .collect();
        assert_eq!(
            names,
            [
                Some("minifactory-write-mission"),
                Some("minifactory-implement-mission"),
                Some("minifactory-review-mission"),
                Some("minifactory-apply-fixes"),
            ]
        );
        assert!(skill_of(Role::Steward).is_none());
        assert!(skill_of(Role::Policy).is_none());
    }

    #[test]
    fn a_skill_body_is_the_text_the_instructions_command_prints() {
        for (role, text) in [
            (Role::Author, AUTHOR),
            (Role::Coder, CODER),
            (Role::Reviewer, REVIEWER),
            (Role::Fixer, FIXER),
        ] {
            assert_eq!(skill_of(role).map(|skill| skill.body), Some(text));
        }
    }

    #[test]
    fn no_skill_asks_the_agent_to_fetch_its_instructions_or_to_show_what_the_pack_holds() {
        let skills = all_skills();
        assert_eq!(skills.len(), 4);
        for skill in skills {
            for banned in [
                "minifactory instructions",
                "minifactory show <MIS-ID>",
                "minifactory show <MIL-ID>",
            ] {
                assert!(!skill.body.contains(banned), "{}: {banned}", skill.name);
            }
            assert!(
                skill.body.contains(".minifactory/"),
                "{} reads the workspace",
                skill.name
            );
        }
    }

    #[test]
    fn each_command_a_skill_names_exists_in_the_binary() {
        for skill in all_skills() {
            assert_eq!(wrong(skill.body), Vec::<String>::new(), "{}", skill.name);
        }
    }

    /// A skill name cannot collide with a skill the project already has: this
    /// repository's own `.claude/skills/` has none that starts with `minifactory-`.
    #[test]
    fn a_skill_name_carries_the_prefix_and_matches_its_description() {
        for skill in all_skills() {
            assert!(skill.name.starts_with("minifactory-"), "{}", skill.name);
            assert!(!skill.description.is_empty() && !skill.description.contains('\n'));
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

    /// The reviewer starts on a passing head and runs nothing (DEC-0064).
    #[test]
    fn the_reviewer_runs_no_build_or_test_and_never_runs_the_checks() {
        assert!(REVIEWER.contains("run no build, no test and no `minifactory checks`"));
        assert!(!REVIEWER.contains("Run `minifactory checks`"));
    }

    /// What every text names: how to read the work, how to ask, the notebook, and the
    /// commands it never runs.
    const COMMON: [&str; 6] = [
        "minifactory show",
        "minifactory notes",
        "minifactory question ask",
        "--option",
        "MINIFACTORY_ANSWERS",
        "minifactory mission ready",
    ];

    /// A project on Minifactory has no such files and may not use Rust.
    const FORBIDDEN: [&str; 7] = [
        "work/",
        "mission.md",
        ".claude/",
        "fix-brief",
        "cargo",
        "notebook",
        "Notebook",
    ];

    /// What the steward's text names: the commands it reads with, and its two writes.
    const STEWARD_REQUIRED: [&str; 11] = [
        "minifactory notes",
        "minifactory list deliveries",
        "minifactory show <DLV-ID>",
        "minifactory delivery new",
        "minifactory list decisions",
        "minifactory show <DEC-ID>",
        "AGENTS.md",
        "minifactory question ask",
        "--scope project --blocking false",
        "minifactory mission ready",
        "minifactory run",
    ];

    fn required(role: &str) -> Vec<&'static str> {
        // The steward is no mission's role: it has no options, answers or notes to write.
        if role == "steward" {
            return STEWARD_REQUIRED.to_vec();
        }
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
                "git worktree list",
                "minifactory notes --for",
                "minifactory notes --scope",
                "--blocking false",
                "Notes written",
            ],
            "fixer" => &[
                "minifactory show",
                "minifactory fix start",
                "minifactory fix done",
                "minifactory log",
                "minifactory checks",
                "fixes/",
                "minifactory show <FIX-ID>",
                "minifactory notes --for",
                "minifactory notes --scope",
                "--blocking false",
                "Notes written",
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
                "minifactory notes --scope <MIS-ID>",
                "minifactory notes --for <MIS-ID>",
                "minifactory note move-to-project",
                "minifactory note obsolete",
                "minifactory note archive",
                "minifactory note write",
                "--scope project",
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
            ("steward", STEWARD),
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
            ("steward", STEWARD),
        ] {
            // The workspace of `start` holds `mission.md` itself.
            let text = text.replace(".minifactory/mission.md", "");
            for banned in FORBIDDEN {
                assert!(!text.contains(banned), "{role} holds {banned:?}");
            }
        }
    }

    /// The `## Writing a note` section of a text, up to the next `## ` heading.
    fn note_section(text: &str) -> &str {
        let (_, tail) = text
            .split_once("## Writing a note\n")
            .expect("a `## Writing a note` section");
        tail.split_once("\n## ")
            .map_or(tail, |(section, _)| section)
    }

    /// The one line of `section` that holds `marker`.
    fn line_with<'a>(section: &'a str, marker: &str) -> &'a str {
        let lines: Vec<&str> = section.lines().filter(|l| l.contains(marker)).collect();
        assert_eq!(lines.len(), 1, "one line holds {marker:?}: {lines:?}");
        lines[0]
    }

    /// The `--option` words of a command line.
    fn options_of(line: &str) -> Vec<&str> {
        let mut options: Vec<&str> = line
            .split_whitespace()
            .filter(|word| word.starts_with("--"))
            .collect();
        options.sort_unstable();
        options.dedup();
        options
    }

    /// Each type with the options and the values DEC-0046 gives it.
    const TYPE_OPTIONS: [(&str, &[&str]); 5] = [
        (
            "debt",
            &[
                "--priority <urgent|high|medium|low>",
                "--effort <XS|S|M|L|XL>",
                "--link <path>@<commit>",
            ],
        ),
        (
            "defect",
            &[
                "--severity <critical|high|medium|low>",
                "--effort <XS|S|M|L|XL>",
                "--evidence <reproduced|read only>",
                "--actor <normal use|plausible misuse|crafted>",
                "--link <path>@<commit>",
            ],
        ),
        (
            "risk",
            &[
                "--severity <critical|high|medium|low>",
                "--actor <normal use|plausible misuse|crafted>",
                "--link <path>@<commit>",
            ],
        ),
        ("trap", &[]),
        ("note", &[]),
    ];

    /// One template per type, with exactly the property options `note write` requires.
    #[test]
    fn the_writing_texts_give_one_template_per_type() {
        for (role, text, scope) in [
            ("coder", CODER, "--scope <MIS-ID>"),
            ("fixer", FIXER, "--scope <MIS-ID>"),
            ("reviewer", REVIEWER, "--scope project"),
        ] {
            let section = note_section(text);
            for (kind, values) in TYPE_OPTIONS {
                // The tickets are written with `ticket new`, under the name of their type.
                let command = match kind {
                    "defect" => "minifactory ticket new bug ".to_owned(),
                    "debt" | "risk" => format!("minifactory ticket new {kind} "),
                    _ => format!("minifactory note write {kind} "),
                };
                let line = line_with(section, &command);
                let mut expected = vec!["--title", "--body", "--scope"];
                for value in values {
                    assert!(line.contains(value), "{role} {kind} lacks {value:?}");
                    expected.push(value.split_whitespace().next().unwrap_or_default());
                }
                expected.sort_unstable();
                assert_eq!(options_of(line), expected, "{role} {kind}");
                assert!(line.contains(scope), "{role} {kind} lacks {scope:?}");
                assert!(
                    line.contains("--title \"<one line, at most 120 characters>\""),
                    "{role} {kind} lacks the title"
                );
                assert!(line.contains("--body \""), "{role} {kind} lacks a body");
            }
        }
    }

    #[test]
    fn the_writing_texts_give_a_non_blocking_question_line() {
        for (role, text) in [("coder", CODER), ("fixer", FIXER), ("reviewer", REVIEWER)] {
            let section = note_section(text);
            let line = line_with(section, "minifactory question ask");
            assert!(line.contains("--option \"<a full answer>\""), "{role}");
            assert!(line.contains("--blocking false"), "{role}");
            assert_eq!(line.matches("--scope ").count(), 1, "{role}: {line}");
            assert!(section.contains("stops nothing"), "{role}");
            assert!(section.contains("blocking question"), "{role}");
        }
    }

    #[test]
    fn the_writing_texts_say_where_long_detail_goes() {
        for (role, text) in [("coder", CODER), ("fixer", FIXER), ("reviewer", REVIEWER)] {
            let section = note_section(text);
            assert!(section.contains("2048 bytes"), "{role}");
            assert!(section.contains("--link <DRV-ID>:<path>"), "{role}");
            assert!(section.contains("notes --for"), "{role}");
            assert_eq!(
                section.contains("findings/<name>.md"),
                role != "reviewer",
                "{role}"
            );
        }
    }

    /// The three sections differ by the scope and by the line on long detail only.
    #[test]
    fn the_writing_sections_are_the_same_apart_from_scope_and_detail() {
        let flatten = |text: &str| -> String {
            note_section(text)
                .replace("--scope <MIS-ID>", "--scope SCOPE")
                .replace("--scope project", "--scope SCOPE")
                .lines()
                .filter(|line| !line.contains("2048 bytes"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(flatten(CODER), flatten(FIXER));
        assert_eq!(flatten(CODER), flatten(REVIEWER));
    }

    /// The coder and the fixer write notes and claim fixes; the drive holds only detail.
    #[test]
    fn the_coder_and_the_fixer_name_no_notebook_and_claim_with_their_item() {
        for (role, text) in [("coder", CODER), ("fixer", FIXER)] {
            assert!(!text.to_lowercase().contains("notebook"), "{role}");
            assert!(!text.contains("findings/<MIS-ID>"), "{role}");
            assert!(!text.contains("Notebook candidates"), "{role}");
            assert!(!text.contains("minifactory note claim"), "{role}");
        }
    }

    /// The reviewer rules on every note the coder and the fixer wrote at the mission's scope.
    #[test]
    fn the_reviewer_rules_on_the_notes_of_the_mission_scope() {
        let text = REVIEWER;
        for word in [
            "## The notes",
            "every live note",
            "before the verdict",
            "a question is left for the human",
            "minifactory note obsolete <ID> \"<reason>\"",
            "minifactory note move-to-project <ID>",
            "Non-goals name note identifiers",
        ] {
            assert!(text.contains(word), "reviewer lacks {word:?}");
        }
    }

    #[test]
    fn the_coder_commits_the_tests_before_it_declares_them() {
        let declared = CODER
            .find("minifactory milestone tests-written")
            .expect("the coder declares its tests");
        let committed = CODER
            .find("`git commit` the tests")
            .expect("the coder commits its tests");
        assert!(committed < declared, "the commit comes first");
    }

    #[test]
    fn the_author_reads_notes() {
        assert!(AUTHOR.contains("minifactory notes"));
    }

    /// The steward's two writes, and no other command of the writing kind in its
    /// procedure: the rules name the refused commands, the procedure runs none of them.
    #[test]
    fn the_steward_asks_a_non_blocking_project_question_only() {
        let question = line_with(STEWARD, "--scope project --blocking false");
        assert!(question.contains("minifactory question ask"), "{question}");
        let procedure = STEWARD
            .split_once("## Procedure")
            .map(|(_, procedure)| procedure)
            .expect("a procedure");
        for never in [
            "minifactory note write",
            "minifactory mission new",
            "minifactory decision propose",
            "minifactory note obsolete",
        ] {
            assert!(!procedure.contains(never), "the procedure runs {never:?}");
            assert!(STEWARD.contains(never), "the rules lack {never:?}");
        }
        for word in [
            "never move a status of any entity",
            "Every other command is refused to you",
            "End the session",
        ] {
            assert!(STEWARD.contains(word), "the steward lacks {word:?}");
        }
    }
}
