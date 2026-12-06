use super::*;
use crate::architecture::Architecture;
use crate::id::ArchitectureId;

const COPY: &str = "# Project

## Where things are

- `work/` the work.

## Code rules

- `cargo check -p <crate>` after each edit.
- No unwrap, panic, or unchecked index outside tests.
  It also holds for examples.
- Libraries use thiserror.

## Writing

- Everything is in English.
";

fn rules(drafts: &[ArchitectureDraft]) -> Vec<String> {
    drafts
        .iter()
        .map(|draft| match draft {
            Draft::Add {
                content: Content::Convention(convention),
                ..
            } => convention.rule.clone(),
            Draft::Add { .. } | Draft::Change { .. } | Draft::End { .. } => {
                panic!("an import only adds conventions")
            }
        })
        .collect()
}

#[test]
fn each_bullet_of_the_code_rules_becomes_one_convention() {
    let drafts = conventions_from(COPY, 1);
    assert_eq!(
        rules(&drafts),
        [
            "`cargo check -p <crate>` after each edit.",
            "No unwrap, panic, or unchecked index outside tests. It also holds for examples.",
            "Libraries use thiserror.",
        ]
    );
}

#[test]
fn the_conventions_name_claude_md_as_their_source_and_count_from_the_start_given() {
    let drafts = conventions_from(COPY, 5);
    let ids: Vec<String> = drafts
        .iter()
        .filter_map(|draft| match draft {
            Draft::Add { content, .. } => Some(content.id().to_string()),
            Draft::Change { .. } | Draft::End { .. } => None,
        })
        .collect();
    assert_eq!(ids, ["CNV-0005", "CNV-0006", "CNV-0007"]);
    for draft in &drafts {
        let Draft::Add {
            content: Content::Convention(convention),
            ..
        } = draft
        else {
            panic!("an import only adds conventions");
        };
        assert_eq!(convention.source, ConventionSource::ClaudeMd);
        assert_eq!(convention.broken, 0);
    }
}

#[test]
fn a_file_without_code_rules_gives_nothing() {
    assert!(conventions_from("# Project\n\n## Writing\n\n- Be brief.\n", 1).is_empty());
}

#[test]
fn the_import_applies_as_a_delta() {
    let drafts = conventions_from(COPY, 1);
    let next = Architecture::empty(ArchitectureId::new(1))
        .applying(crate::DecisionId::new(70), &drafts)
        .unwrap();
    assert_eq!(next.entries.len(), 3);
}

#[test]
fn every_code_rule_of_this_repository_is_imported() {
    // CLAUDE.md is the one line `@AGENTS.md` (Codebase's base layer): the rules are in AGENTS.md.
    let text = include_str!("../../../../../AGENTS.md");
    let expected = text
        .split("## Code rules")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .map_or(0, |section| {
            section
                .lines()
                .filter(|line| line.starts_with("- "))
                .count()
        });
    assert!(expected >= 5);
    assert_eq!(conventions_from(text, 1).len(), expected);
}
