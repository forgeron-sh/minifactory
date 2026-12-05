//! The mission check of DEC-0086 stage 2: what a program can decide about a mission's
//! branch before anyone reads it. It fails like a test, so none of it is ever a finding of
//! the review (DEC-0085). The caller reads git; this module only judges what it is given.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use thiserror::Error;

use crate::glob;

/// A path the branch changes. A rename gives the path it had at the base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub path: String,
    pub from: Option<String>,
}

/// One commit of the branch, oldest first, with the paths it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggedCommit {
    pub id: String,
    pub subject: String,
    pub paths: Vec<String>,
}

/// A changed Rust file's text at the base and at the head; `None` where it does not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePair {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Everything the check reads.
#[derive(Debug, Clone, Copy)]
pub struct MissionCheck<'a> {
    /// The mission's own folder, where the coder writes its report and notes: inside,
    /// whatever `touches` says.
    pub folder: &'a str,
    pub touches: &'a [String],
    /// How many milestones the mission lists.
    pub milestones: usize,
    pub changed: &'a [Changed],
    pub commits: &'a [LoggedCommit],
    pub sources: &'a [SourcePair],
    pub lock_before: Option<&'a str>,
    pub lock_after: Option<&'a str>,
    /// The coder's `report.md`, if there is one.
    pub report: Option<&'a str>,
}

/// One rule the branch breaks. Its text names the file, the commit or the package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Breach {
    OutsideTouches { path: String },
    MilestoneWithoutCommit { milestone: u32 },
    CodeBeforeTests { milestone: u32, commit: String },
    TestsAndCodeInOneCommit { milestone: u32, commit: String },
    TestRemoved { name: String, path: String },
    TestIgnored { name: String, path: String },
    DependencyWithoutReason { package: String },
}

impl fmt::Display for Breach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Breach::OutsideTouches { path } => {
                write!(f, "{path}: changed, and outside the mission's touches")
            }
            Breach::MilestoneWithoutCommit { milestone } => write!(
                f,
                "milestone {milestone}: no commit names it (`milestone {milestone}` in the subject)"
            ),
            Breach::CodeBeforeTests { milestone, commit } => write!(
                f,
                "milestone {milestone}: {commit} changes code and no test of the milestone comes before it"
            ),
            Breach::TestsAndCodeInOneCommit { milestone, commit } => write!(
                f,
                "milestone {milestone}: {commit} holds its tests and all its code, so the tests were not committed first"
            ),
            Breach::TestRemoved { name, path } => write!(
                f,
                "{path}: the test {name} is removed, and the report's \"Tests removed\" section does not list it with a reason"
            ),
            Breach::TestIgnored { name, path } => write!(f, "{path}: the test {name} is ignored"),
            Breach::DependencyWithoutReason { package } => write!(
                f,
                "Cargo.lock: {package} is added, and the report's dependencies section does not name it"
            ),
        }
    }
}

/// What the check needs of a `mission.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionFile {
    pub touches: Vec<String>,
    pub milestones: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MissionFileError {
    #[error("the mission has no front matter between `+++` lines")]
    NoFrontMatter,
    #[error("the front matter does not read: {0}")]
    FrontMatter(String),
}

#[derive(serde::Deserialize)]
struct FrontMatter {
    #[serde(default)]
    touches: Vec<String>,
}

/// Reads the `+++` TOML front matter and counts the numbered items of `## Milestones`.
pub fn parse_mission(text: &str) -> Result<MissionFile, MissionFileError> {
    let rest = text
        .strip_prefix("+++\n")
        .ok_or(MissionFileError::NoFrontMatter)?;
    let (front, body) = rest
        .split_once("\n+++")
        .ok_or(MissionFileError::NoFrontMatter)?;
    let front: FrontMatter = toml::from_str(front)
        .map_err(|err| MissionFileError::FrontMatter(err.message().to_owned()))?;
    let mut milestones = 0_usize;
    let mut inside = false;
    for line in body.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            inside = heading.trim() == "Milestones";
            continue;
        }
        if inside && numbered(line) {
            milestones = milestones.saturating_add(1);
        }
    }
    Ok(MissionFile {
        touches: front.touches,
        milestones,
    })
}

/// Whether `line` starts a top-level numbered item, `1. …`.
fn numbered(line: &str) -> bool {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    digits > 0
        && line
            .get(digits..)
            .is_some_and(|rest| rest.starts_with(". "))
}

/// What a path holds, for the order of a milestone's commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Test,
    Code,
    Other,
}

const CODE: [&str; 12] = [
    "rs", "py", "ts", "tsx", "js", "jsx", "go", "java", "kt", "c", "cpp", "h",
];

/// A test is a file under a `tests` directory, or a file named `tests.rs`, `*_tests.rs`
/// or `*_test.rs`, as this repository lays them out. A `#[cfg(test)]` module inside a
/// code file counts as code: telling it apart would mean reading the diff's hunks.
pub fn kind_of(path: &str) -> PathKind {
    let mut parts: Vec<&str> = path.split('/').collect();
    let Some(file) = parts.pop() else {
        return PathKind::Other;
    };
    let Some((stem, extension)) = file.rsplit_once('.') else {
        return PathKind::Other;
    };
    if !CODE.contains(&extension) {
        return PathKind::Other;
    }
    if parts.contains(&"tests")
        || stem == "tests"
        || stem.ends_with("_tests")
        || stem.ends_with("_test")
    {
        PathKind::Test
    } else {
        PathKind::Code
    }
}

/// Runs every rule; an empty answer is a pass. Breaches come by rule, then in a stable
/// order inside each rule.
pub fn check(input: &MissionCheck<'_>) -> Vec<Breach> {
    let mut found = outside_touches(input);
    found.extend(milestone_order(input));
    let explained = section(input.report.unwrap_or_default(), "tests removed");
    found.extend(tests_lost(input.sources, &explained));
    found.extend(unexplained_packages(input));
    found
}

fn inside(input: &MissionCheck<'_>, path: &str) -> bool {
    path.strip_prefix(input.folder)
        .is_some_and(|rest| rest.starts_with('/'))
        || input.touches.iter().any(|touch| glob::matches(touch, path))
}

fn outside_touches(input: &MissionCheck<'_>) -> Vec<Breach> {
    let paths: BTreeSet<&str> = input
        .changed
        .iter()
        .flat_map(|changed| std::iter::once(changed.path.as_str()).chain(changed.from.as_deref()))
        .filter(|path| !inside(input, path))
        .collect();
    paths
        .into_iter()
        .map(|path| Breach::OutsideTouches {
            path: path.to_owned(),
        })
        .collect()
}

/// The milestone a commit names in its subject, as `milestone 3`, any case.
fn milestone_of(subject: &str) -> Option<u32> {
    let lower = subject.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(at) = rest.find("milestone ") {
        let before = lower.len().saturating_sub(rest.len()).saturating_add(at);
        let word_start = before == 0
            || lower
                .get(..before)
                .and_then(|text| text.chars().next_back())
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        let after = rest
            .get(at.saturating_add("milestone ".len())..)
            .unwrap_or_default();
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        let ends = after
            .get(digits.len()..)
            .and_then(|text| text.chars().next())
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        if word_start
            && ends
            && let Ok(number) = digits.parse()
        {
            return Some(number);
        }
        rest = after;
    }
    None
}

fn milestone_order(input: &MissionCheck<'_>) -> Vec<Breach> {
    let mut by_milestone: BTreeMap<u32, Vec<&LoggedCommit>> = BTreeMap::new();
    for commit in input.commits {
        if let Some(milestone) = milestone_of(&commit.subject) {
            by_milestone.entry(milestone).or_default().push(commit);
        }
    }
    let has = |commit: &LoggedCommit, kind: PathKind| {
        commit.paths.iter().any(|path| kind_of(path) == kind)
    };
    let mut found = Vec::new();
    let listed = u32::try_from(input.milestones).unwrap_or(u32::MAX);
    for milestone in 1..=listed {
        if !by_milestone.contains_key(&milestone) {
            found.push(Breach::MilestoneWithoutCommit { milestone });
        }
    }
    for (milestone, commits) in by_milestone {
        // The first commit that changes code, not the first commit: a commit of docs or
        // configuration first must not open a way around the rule.
        let Some(code_at) = commits
            .iter()
            .position(|commit| has(commit, PathKind::Code))
        else {
            continue;
        };
        let test_at = commits
            .iter()
            .position(|commit| has(commit, PathKind::Test));
        let Some(code) = commits.get(code_at) else {
            continue;
        };
        let later_code = commits
            .iter()
            .skip(code_at.saturating_add(1))
            .any(|commit| has(commit, PathKind::Code));
        match test_at {
            Some(at) if at < code_at => {}
            Some(at) if at == code_at && later_code => {}
            Some(at) if at == code_at => found.push(Breach::TestsAndCodeInOneCommit {
                milestone,
                commit: code.id.clone(),
            }),
            Some(_) | None => found.push(Breach::CodeBeforeTests {
                milestone,
                commit: code.id.clone(),
            }),
        }
    }
    found.sort_by_key(|breach| match breach {
        Breach::MilestoneWithoutCommit { milestone }
        | Breach::CodeBeforeTests { milestone, .. }
        | Breach::TestsAndCodeInOneCommit { milestone, .. } => *milestone,
        Breach::OutsideTouches { .. }
        | Breach::TestRemoved { .. }
        | Breach::TestIgnored { .. }
        | Breach::DependencyWithoutReason { .. } => 0,
    });
    found
}

/// A test function of a Rust source: its name and whether it is ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TestFn {
    name: String,
    ignored: bool,
}

/// The functions marked `#[test]` or `#[<path>::test]`, read line by line: the attributes
/// above a `fn` belong to it. Enough for rustfmt'd code; a test written by a macro is not
/// seen.
fn tests_in(text: &str) -> Vec<TestFn> {
    let mut found = Vec::new();
    let mut is_test = false;
    let mut ignored = false;
    // Brackets still open in an attribute wrapped over several lines.
    let mut open = 0_usize;
    for line in text.lines() {
        let line = line.trim();
        if open > 0 {
            open = depth_after(open, line);
            continue;
        }
        if let Some(attribute) = line.strip_prefix("#[") {
            let head = attribute
                .split(['(', ']', ' ', '='])
                .next()
                .unwrap_or_default();
            if head == "test" || head.ends_with("::test") {
                is_test = true;
            }
            if head == "ignore" {
                ignored = true;
            }
            open = depth_after(1, attribute);
            continue;
        }
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if is_test && let Some(name) = fn_name(line) {
            found.push(TestFn {
                name: name.to_owned(),
                ignored,
            });
        }
        is_test = false;
        ignored = false;
    }
    found
}

/// The brackets still open after `text`, from `open`. Brackets inside string literals are
/// counted too; rustfmt'd attributes do not hold any that are unbalanced.
fn depth_after(open: usize, text: &str) -> usize {
    text.chars().fold(open, |depth, c| match c {
        '[' | '(' => depth.saturating_add(1),
        ']' | ')' => depth.saturating_sub(1),
        _ => depth,
    })
}

/// The name a `fn` line declares, after any qualifiers.
fn fn_name(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    loop {
        let word = words.next()?;
        if word == "fn" {
            let rest = words.next()?;
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            return rest.get(..end).filter(|name| !name.is_empty());
        }
        if !matches!(word, "pub" | "async" | "unsafe" | "const") && !word.starts_with("pub(") {
            return None;
        }
    }
}

/// Tests removed or newly ignored across the changed files taken together, so a test
/// moved from one changed file to another is neither. A removal the report's "Tests
/// removed" section explains is accepted; an ignored test never is.
fn tests_lost(sources: &[SourcePair], explained: &[&str]) -> Vec<Breach> {
    let mut before: BTreeMap<String, Vec<(&str, bool)>> = BTreeMap::new();
    let mut after: BTreeMap<String, Vec<(&str, bool)>> = BTreeMap::new();
    for source in sources {
        for (side, text) in [(&mut before, &source.before), (&mut after, &source.after)] {
            for test in tests_in(text.as_deref().unwrap_or_default()) {
                side.entry(test.name)
                    .or_default()
                    .push((source.path.as_str(), test.ignored));
            }
        }
    }
    let mut removed = Vec::new();
    let mut ignored = Vec::new();
    for (name, was) in &before {
        let now = after.get(name).map_or(0, Vec::len);
        if explained.iter().any(|line| gives_reason(line, name)) {
            continue;
        }
        for (path, _) in was.iter().skip(now) {
            removed.push(Breach::TestRemoved {
                name: name.clone(),
                path: (*path).to_owned(),
            });
        }
    }
    for (name, now) in &after {
        let count = |list: &[(&str, bool)]| list.iter().filter(|(_, ignored)| *ignored).count();
        let was = before.get(name).map_or(0, |list| count(list));
        let newly: Vec<&&str> = now
            .iter()
            .filter(|(_, ignored)| *ignored)
            .map(|(path, _)| path)
            .skip(was)
            .collect();
        for path in newly {
            ignored.push(Breach::TestIgnored {
                name: name.clone(),
                path: (*path).to_owned(),
            });
        }
    }
    removed.extend(ignored);
    removed
}

/// The packages of a `Cargo.lock` that come from a source: the workspace's own crates
/// have none and are no dependency.
fn sourced_packages(lock: &str) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    for package in lock.split("[[package]]").skip(1) {
        let value = |key: &str| {
            package.lines().find_map(|line| {
                let (left, right) = line.split_once('=')?;
                (left.trim() == key).then(|| right.trim().trim_matches('"'))
            })
        };
        if let (Some(name), Some(_)) = (value("name"), value("source")) {
            found.insert(name);
        }
    }
    found
}

/// The lines of the report's section whose heading holds `title` (lowercase), up to the
/// next heading of the same level or above.
fn section<'a>(report: &'a str, title: &str) -> Vec<&'a str> {
    let mut lines = Vec::new();
    let mut level: Option<usize> = None;
    for line in report.lines() {
        let hashes = line.chars().take_while(|c| *c == '#').count();
        let heading = hashes > 0 && line.get(hashes..).is_some_and(|rest| rest.starts_with(' '));
        if heading {
            match level {
                Some(open) if hashes > open => {}
                Some(_) | None => {
                    level = line.to_ascii_lowercase().contains(title).then_some(hashes);
                    continue;
                }
            }
        }
        if level.is_some() {
            lines.push(line);
        }
    }
    lines
}

/// Whether `name` stands as a whole word in `line`: a crate name holds `-` and `_`, so
/// they count as part of the word.
fn names(line: &str, name: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    line.match_indices(name).any(|(at, _)| {
        let before = line.get(..at).and_then(|text| text.chars().next_back());
        let after = line
            .get(at.saturating_add(name.len())..)
            .and_then(|text| text.chars().next());
        !before.is_some_and(part) && !after.is_some_and(part)
    })
}

/// Whether `line` names `name` and holds another word after it: a bare name explains
/// nothing, and the reviewer judges the reason (DEC-0085).
fn gives_reason(line: &str, name: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    line.match_indices(name).any(|(at, _)| {
        let before = line.get(..at).and_then(|text| text.chars().next_back());
        let rest = line
            .get(at.saturating_add(name.len())..)
            .unwrap_or_default();
        !before.is_some_and(part)
            && !rest.chars().next().is_some_and(part)
            && rest
                .split(|c: char| !part(c))
                .any(|word| !word.is_empty() && word != name)
    })
}

fn unexplained_packages(input: &MissionCheck<'_>) -> Vec<Breach> {
    let before = sourced_packages(input.lock_before.unwrap_or_default());
    let after = sourced_packages(input.lock_after.unwrap_or_default());
    let section = section(input.report.unwrap_or_default(), "dependenc");
    after
        .difference(&before)
        .filter(|package| !section.iter().any(|line| names(line, package)))
        .map(|package| Breach::DependencyWithoutReason {
            package: (*package).to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
