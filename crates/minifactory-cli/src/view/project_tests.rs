//! MIS-0122 milestone 3: the facts of the Project page, read as the commands read them,
//! on temporary repositories.

use std::path::{Path, PathBuf};
use std::process::Command;

use minifactory_model::{Drive, DriveId, Layout, Role, Scope, SessionEvent};
use minifactory_store::{Record};
use crate::state::{Store};

use super::ledger_tests::graded;
use super::project::{Project, State, read};
use super::tests::Fixture;
use crate::actor::Actor;
use crate::cli::NoteType;

pub(super) fn human() -> Role {
    crate::drive::role_of(Actor::Human)
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

pub(super) const TWO_SMALL_DEBTS: &str = r#"
[[rule]]
name = "small-debts"
types = ["debt"]
status = ["open"]
effort = ["S"]
at_least = 2

[rule.propose]
title = "Harden a file"
difficulty = "low"
model = "sonnet"
"#;

pub(crate) const AGENT: &str = "command = [\"agent\"]\nprompt = \"p\"\n";
pub(crate) const AGENT_WITH_MODELS: &str = "command = [\"agent\"]\nprompt = \"p\"\n[models]\nauthor = \"opus\"\nreviewer = \"opus\"\nfixer = \"sonnet\"\nsteward = \"sonnet\"\n";

/// A repository, a folder for `agent.toml` outside it, and, once asked, an authority.
pub(crate) struct Repo {
    pub(crate) f: Fixture,
    config: tempfile::TempDir,
    authority: Option<tempfile::TempDir>,
}

impl Repo {
    pub(crate) fn new() -> Self {
        Self {
            f: Fixture::empty(),
            config: tempfile::tempdir().expect("tempdir"),
            authority: None,
        }
    }

    /// What `init --authority origin` and a first `sync` leave: the remote and the
    /// authority recorded, the exclusion, the rules file, the project drive, all sent.
    pub(crate) fn initialised(rules: &str) -> Self {
        let mut repo = Self::new();
        let bare = tempfile::tempdir().expect("tempdir");
        git(bare.path(), &["init", "-q", "--bare"]);
        let url = bare.path().display().to_string();
        git(repo.f.path(), &["remote", "add", "origin", &url]);
        git(
            repo.f.path(),
            &["config", "minifactory.authority", "origin"],
        );
        repo.authority = Some(bare);
        repo.f.store.exclude_local_dir().expect("excluded");
        repo.write(".minifactory/rules.toml", rules);
        let id = repo.f.store.allocate::<DriveId>(human()).expect("id");
        repo.f
            .store
            .append::<Drive>(
                id,
                None,
                &Record::Created(Drive::new(id, "project", Scope::Project, Layout::Free)),
                human(),
            )
            .expect("drive");
        repo.synced();
        repo
    }

    pub(super) fn write(&self, relative: &str, text: &str) {
        let path = self.f.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(path, text).expect("written");
    }

    pub(crate) fn agent(&self, text: Option<&str>) -> PathBuf {
        let path = self.config.path().join("agent.toml");
        if let Some(text) = text {
            std::fs::write(&path, text).expect("written");
        }
        path
    }

    /// A store opened now: one opened before the configuration changed does not see it.
    pub(super) fn store(&self) -> Store {
        Store::open(self.f.path()).expect("opens")
    }

    pub(super) fn synced(&self) {
        self.store().sync("origin").expect("synced");
    }

    pub(super) fn read(&self) -> Project {
        let agent = self.agent(None);
        read(&self.store(), Ok(&agent))
    }
}

fn item<'a>(project: &'a Project, section: &str, label: &str) -> &'a super::project::Item {
    project
        .sections
        .iter()
        .find(|found| found.title == section)
        .unwrap_or_else(|| panic!("no section {section}: {:?}", project.sections))
        .items
        .iter()
        .find(|found| found.label == label)
        .unwrap_or_else(|| panic!("no item {label} in {section}: {:?}", project.sections))
}

fn value<'a>(project: &'a Project, section: &str, label: &str) -> &'a str {
    &item(project, section, label).value
}

fn next<'a>(project: &'a Project, section: &str, label: &str) -> Option<&'a str> {
    item(project, section, label).next.as_deref()
}

#[test]
fn the_page_has_four_sections_in_the_order_of_the_decision() {
    let repo = Repo::new();
    let project = repo.read();
    let titles: Vec<&str> = project.sections.iter().map(|s| s.title).collect();
    assert_eq!(titles, ["Configuration", "Authority", "Agent", "Rules"]);
}

#[test]
fn after_init_with_an_authority_and_no_write_since_sync_everything_is_set() {
    let repo = Repo::initialised(TWO_SMALL_DEBTS);
    let project = repo.read();
    assert_eq!(
        value(&project, "Configuration", "Project drive"),
        "DRV-0001"
    );
    assert_eq!(
        value(&project, "Configuration", "rules.toml"),
        "present, 1 rule"
    );
    assert_eq!(
        value(&project, "Configuration", "Exclusion"),
        "/.minifactory/ excluded"
    );
    assert_eq!(value(&project, "Authority", "Authority"), "origin");
    assert_eq!(value(&project, "Authority", "Unsent"), "0 unsent");
    assert_eq!(next(&project, "Authority", "Unsent"), None);
    assert!(!project.no_authority);
    assert_eq!(project.unsent, 0);
    for label in ["Project drive", "rules.toml", "Exclusion"] {
        assert_eq!(item(&project, "Configuration", label).state, State::Done);
        assert_eq!(next(&project, "Configuration", label), None, "{label}");
    }
}

#[test]
fn a_repository_without_init_shows_each_missing_piece_with_its_command() {
    let repo = Repo::new();
    let project = repo.read();
    for label in ["Project drive", "rules.toml", "Exclusion"] {
        assert_eq!(
            value(&project, "Configuration", label),
            "missing",
            "{label}"
        );
        assert_eq!(item(&project, "Configuration", label).state, State::Missing);
        assert_eq!(
            next(&project, "Configuration", label),
            Some("minifactory init"),
            "{label}"
        );
    }
    assert_eq!(value(&project, "Authority", "Authority"), "none");
    assert_eq!(
        next(&project, "Authority", "Authority"),
        Some("minifactory init --authority <remote>")
    );
    assert!(project.no_authority);
}

#[test]
fn a_bare_repository_shows_the_worktree_items_as_no_worktree_and_the_rest_as_read() {
    let dir = tempfile::tempdir().expect("tempdir");
    git(dir.path(), &["init", "-q", "--bare"]);
    let store = Store::open(dir.path()).expect("opens");
    let config = tempfile::tempdir().expect("tempdir");
    let agent = config.path().join("agent.toml");
    let project = read(&store, Ok(&agent));
    for label in ["rules.toml", "Exclusion", "checks.toml"] {
        assert_eq!(
            value(&project, "Configuration", label),
            "no worktree",
            "{label}"
        );
    }
    assert_eq!(value(&project, "Configuration", "Project drive"), "missing");
    assert_eq!(value(&project, "Rules", "Rules"), "no rules");
}

#[test]
fn a_rules_file_that_is_refused_says_why_and_the_rules_say_none() {
    let repo = Repo::initialised("[[rule]]\nname = \"a\"\nbogus = 1\n");
    let project = repo.read();
    let line = value(&project, "Configuration", "rules.toml");
    assert!(line.starts_with("refused: "), "{line}");
    assert!(line.contains("bogus"), "{line}");
    assert_eq!(
        item(&project, "Configuration", "rules.toml").state,
        State::Refused
    );
    assert_eq!(value(&project, "Rules", "Rules"), "no rules");
}

#[test]
fn a_rules_file_of_comments_holds_no_rule() {
    let repo = Repo::initialised("# [[rule]]\n");
    let project = repo.read();
    assert_eq!(
        value(&project, "Configuration", "rules.toml"),
        "present, no rule"
    );
    assert_eq!(value(&project, "Rules", "Rules"), "no rules");
}

#[test]
fn checks_missing_say_to_create_the_file_and_add_it_by_force() {
    let repo = Repo::initialised("");
    let project = repo.read();
    assert_eq!(value(&project, "Configuration", "checks.toml"), "missing");
    assert_eq!(
        next(&project, "Configuration", "checks.toml"),
        Some("create it, then git add -f .minifactory/checks.toml")
    );
}

const TWO_CHECKS: &str = "[[check]]\nname = \"build\"\ncommand = [\"cargo\", \"build\"]\n\n[[check]]\nname = \"test\"\ncommand = [\"cargo\", \"test\"]\n";

#[test]
fn checks_present_and_untracked_name_both_checks_and_say_to_add_the_file() {
    let repo = Repo::initialised("");
    repo.write(".minifactory/checks.toml", TWO_CHECKS);
    let project = repo.read();
    let line = value(&project, "Configuration", "checks.toml");
    assert!(line.contains("build") && line.contains("test"), "{line}");
    assert_eq!(
        next(&project, "Configuration", "checks.toml"),
        Some("git add -f .minifactory/checks.toml")
    );
}

#[test]
fn checks_present_and_tracked_need_nothing() {
    let repo = Repo::initialised("");
    repo.write(".minifactory/checks.toml", TWO_CHECKS);
    git(repo.f.path(), &["add", "-f", ".minifactory/checks.toml"]);
    let project = repo.read();
    assert_eq!(next(&project, "Configuration", "checks.toml"), None);
    assert_eq!(
        item(&project, "Configuration", "checks.toml").state,
        State::Done
    );
}

#[test]
fn checks_that_parse_refuses_give_its_reason() {
    let repo = Repo::initialised("");
    repo.write(
        ".minifactory/checks.toml",
        "[[check]]\nname = \"Bad Name\"\ncommand = [\"x\"]\n",
    );
    let project = repo.read();
    let line = value(&project, "Configuration", "checks.toml");
    let wanted = crate::checks::parse(
        "[[check]]\nname = \"Bad Name\"\ncommand = [\"x\"]\n",
        crate::checks::FILE,
    )
    .expect_err("refused");
    assert!(line.starts_with("refused: "), "{line}");
    assert!(
        line.contains(&wanted.json_value()["why"].as_str().expect("why").to_owned()),
        "{line}"
    );
    assert_eq!(
        item(&project, "Configuration", "checks.toml").state,
        State::Refused
    );
}

#[test]
fn an_authority_that_is_not_a_remote_is_refused_and_counts_as_none() {
    let repo = Repo::new();
    git(
        repo.f.path(),
        &[
            "config",
            "minifactory.authority",
            "https://example.com/x.git",
        ],
    );
    let project = repo.read();
    let line = value(&project, "Authority", "Authority");
    assert!(line.starts_with("refused: "), "{line}");
    assert!(line.contains("configured remote name"), "{line}");
    assert_eq!(
        item(&project, "Authority", "Authority").state,
        State::Refused
    );
    assert!(project.no_authority);
}

#[test]
fn a_write_after_sync_is_one_unsent_ref_with_the_command_that_sends_it() {
    let repo = Repo::initialised("");
    repo.f.mission("A new mission", 1);
    let project = repo.read();
    assert_eq!(
        project.unsent, 4,
        "the mission, its milestone and their counters"
    );
    assert_eq!(value(&project, "Authority", "Unsent"), "4 unsent");
    assert_eq!(
        next(&project, "Authority", "Unsent"),
        Some("minifactory sync")
    );
}

#[test]
fn a_sync_after_a_write_leaves_nothing_unsent() {
    let repo = Repo::initialised("");
    repo.f.mission("A new mission", 1);
    repo.synced();
    assert_eq!(repo.read().unsent, 0);
}

#[test]
fn without_agent_toml_every_role_cannot_run_and_the_page_says_where_the_file_goes() {
    let repo = Repo::initialised("");
    let project = repo.read();
    let path = repo.agent(None).display().to_string();
    assert_eq!(value(&project, "Agent", "agent.toml"), path);
    for label in ["author", "coder", "reviewer", "fixer", "steward"] {
        assert!(
            value(&project, "Agent", label).starts_with("cannot run: "),
            "{label}"
        );
        assert_eq!(item(&project, "Agent", label).state, State::Missing);
    }
    assert_eq!(project.cannot_run.len(), 5);
}

#[test]
fn with_models_each_role_can_run_and_a_missing_entry_names_what_to_add() {
    let repo = Repo::initialised("");
    repo.agent(Some(AGENT_WITH_MODELS));
    let project = repo.read();
    for label in ["author", "coder", "reviewer", "fixer", "steward"] {
        assert_eq!(value(&project, "Agent", label), "can run", "{label}");
        assert_eq!(next(&project, "Agent", label), None);
    }
    assert!(project.cannot_run.is_empty());

    repo.agent(Some(AGENT));
    let project = repo.read();
    assert_eq!(value(&project, "Agent", "coder"), "can run");
    assert_eq!(project.cannot_run.len(), 4);
    let fix = next(&project, "Agent", "steward").expect("a fix");
    assert!(
        fix.starts_with("add steward = \"<model>\" under [models] in "),
        "{fix}"
    );
}

#[test]
fn a_rule_that_proposes_from_two_debts_names_the_rule_and_both_ids() {
    // The rules run after each note, so the file comes after the notes: a rule that had
    // already proposed would leave "nothing now".
    let repo = Repo::initialised("");
    let first = graded(&repo.f, NoteType::Debt, "one", Some("medium"));
    let second = graded(&repo.f, NoteType::Debt, "two", Some("medium"));
    repo.write(".minifactory/rules.toml", TWO_SMALL_DEBTS);
    let project = repo.read();
    assert_eq!(
        value(&project, "Rules", "small-debts"),
        format!("would propose a mission from {first} {second}")
    );
}

#[test]
fn a_rule_with_nothing_to_do_says_so() {
    let repo = Repo::initialised(TWO_SMALL_DEBTS);
    let project = repo.read();
    assert_eq!(value(&project, "Rules", "small-debts"), "nothing now");
}

#[test]
fn an_alert_rule_and_a_question_rule_have_their_own_words() {
    let rules = r#"
[[rule]]
name = "criticals"
types = ["defect"]
status = ["open"]
severity = ["critical"]
at_least = 1

[rule.alert]
title = "A critical defect is open"
level = "critical"

[[rule]]
name = "old-risks"
types = ["risk"]
status = ["open"]
at_least = 1

[rule.inbox]
title = "A risk is open"
"#;
    let repo = Repo::initialised("");
    let defect = graded(&repo.f, NoteType::Defect, "bad", Some("critical"));
    let risk = graded(&repo.f, NoteType::Risk, "worrying", Some("high"));
    repo.write(".minifactory/rules.toml", rules);
    let project = repo.read();
    assert_eq!(
        value(&project, "Rules", "criticals"),
        format!("would raise an alert from {defect}")
    );
    assert_eq!(
        value(&project, "Rules", "old-risks"),
        format!("would ask a question from {risk}")
    );
}

#[test]
fn the_steward_schedule_says_how_many_missions_are_still_due() {
    let repo = Repo::initialised("[steward]\nevery = 3\n");
    repo.f.done_mission("done once");
    let project = repo.read();
    let line = value(&project, "Rules", "Steward");
    assert!(line.contains("every 3 missions done"), "{line}");
    assert!(line.contains("due after 2 more done"), "{line}");
}

#[test]
fn a_steward_that_is_due_says_due_now() {
    let repo = Repo::initialised("[steward]\nevery = 1\n");
    repo.f.done_mission("done once");
    let line = value(&repo.read(), "Rules", "Steward").to_owned();
    assert!(line.contains("every 1 missions done"), "{line}");
    assert!(line.contains("due now"), "{line}");
}

#[test]
fn a_running_steward_session_is_named() {
    let repo = Repo::initialised("[steward]\nevery = 3\n");
    let now = repo.f.now.as_unix_seconds();
    let heartbeat = SessionEvent::Heartbeat {
        at: minifactory_model::Timestamp::from_unix_seconds(now - 5),
    };
    let id = repo.f.steward_session(now - 60, &[heartbeat]);
    let line = value(&repo.read(), "Rules", "Steward").to_owned();
    assert!(line.contains(&format!("running {id}")), "{line}");
}

#[test]
fn rules_without_a_steward_table_say_no_schedule() {
    let repo = Repo::initialised(TWO_SMALL_DEBTS);
    assert_eq!(
        value(&repo.read(), "Rules", "Steward"),
        "no [steward] schedule"
    );
}

#[test]
fn a_read_that_fails_gives_its_item_the_error_and_the_other_items_go_on() {
    let repo = Repo::initialised(TWO_SMALL_DEBTS);
    // A folder where the file should be: it exists and cannot be read.
    std::fs::create_dir_all(repo.f.path().join(".minifactory/checks.toml")).expect("folder");
    let project = repo.read();
    let checks = item(&project, "Configuration", "checks.toml");
    assert_eq!(checks.state, State::Refused);
    assert!(
        checks.value.starts_with("cannot read: "),
        "{}",
        checks.value
    );
    assert_eq!(
        value(&project, "Configuration", "Project drive"),
        "DRV-0001"
    );
    assert_eq!(
        value(&project, "Configuration", "rules.toml"),
        "present, 1 rule"
    );
    assert_eq!(value(&project, "Authority", "Authority"), "origin");
    assert_eq!(project.sections.len(), 4);
}
