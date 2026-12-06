//! The version of the instructions set, its changelog and the report format the coder follows.

const VERSION: &str = include_str!("../../../instructions/VERSION");
const CHANGELOG: &str = include_str!("../../../instructions/CHANGELOG.md");
const REPORT_FORMAT: &str =
    include_str!("../../../.claude/skills/implement-mission/references/report-format.md");

fn before(first: &str, second: &str) -> bool {
    CHANGELOG
        .find(first)
        .is_some_and(|at| CHANGELOG.find(second).is_some_and(|later| at < later))
}

#[test]
fn the_version_is_4_6_0_and_its_changelog_entry_stands_above_4_5_0() {
    assert_eq!(VERSION.trim(), "4.6.0");
    assert!(CHANGELOG.contains("## 4.6.0 ("));
    assert!(before("## 4.6.0", "## 4.5.0"));
}

#[test]
fn the_report_format_names_the_tests_removed_section_before_dependencies() {
    assert!(before_in(
        REPORT_FORMAT,
        "**Tests removed.**",
        "**Dependencies.**"
    ));
    assert!(REPORT_FORMAT.contains("reads this section by its heading"));
}

fn before_in(text: &str, first: &str, second: &str) -> bool {
    text.find(first)
        .is_some_and(|at| text.find(second).is_some_and(|later| at < later))
}
