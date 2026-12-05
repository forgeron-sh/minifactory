//! MIS-0088: `minifactory rules check` lists what each rule of `.minifactory/rules.toml`
//! would do and writes nothing; the rules run after `note write`, `question ask` and a
//! review verdict, write a draft mission, a raised alert or an open non-blocking question,
//! and decide nothing (DEC-0050).

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::note::{NoteLink, NoteScope};
use minifactory_model::{
    AlertId, DebtId, Declaration, Ending, EntityId, MissionId, MissionSnapshot, MissionState,
    Question, QuestionId, Role, SessionEvent, SessionId,
};
use serde_json::{Value, json};

use crate::common::*;
use crate::drive::code_commit;
use crate::questions::session;

const FILE: &str = ".minifactory/rules.toml";

/// Five open `XS` debts on one file make a draft mission.
const MISSION_RULE: &str = r#"
[[rule]]
name = "small-debts"
types = ["debt"]
status = ["open"]
effort = ["XS"]
group = "file"
at_least = 5

[rule.propose]
title = "Harden a file"
difficulty = "low"
model = "sonnet"
"#;

/// One critical defect makes an alert.
const ALERT_RULE: &str = r#"
[[rule]]
name = "critical-defect"
types = ["defect"]
status = ["open"]
severity = ["critical"]
at_least = 1

[rule.alert]
title = "A critical defect is open"
level = "critical"
"#;

/// A non-blocking question that two missions outlived makes an inbox entry.
const INBOX_RULE: &str = r#"
[[rule]]
name = "question-left-open"
types = ["question"]
status = ["open"]
blocking = false
missions_since = 2
at_least = 1

[rule.inbox]
title = "A question has waited two missions"
"#;

/// Five notes of two types, counted together and not by file.
const MIXED_RULE: &str = r#"
[[rule]]
name = "five-notes"
types = ["debt", "defect"]
status = ["open"]
at_least = 5

[rule.propose]
title = "Fix five notes"
difficulty = "low"
model = "sonnet"
"#;

/// A repository with a commit, initialised, and no rules file: `init` writes one with
/// only comments, which holds no rule.
fn repo() -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    repo
}

fn set_rules(repo: &Repo, text: &str) {
    write_file(&repo.path, FILE, text);
}

fn head(repo: &Repo) -> String {
    repo.git(&["rev-parse", "HEAD"])
}

/// The identifier a note write printed: the second word of its first line.
fn id_of(run: &Run) -> String {
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

/// An open `XS` debt on `file`, written by the human.
fn debt(repo: &Repo, file: &str) -> Run {
    let link = format!("{file}@{}", head(repo));
    run(
        &repo.path,
        &[
            "note",
            "write",
            "debt",
            "--title",
            &format!("Tidy {file}"),
            "--scope",
            "project",
            "--priority",
            "low",
            "--effort",
            "XS",
            "--link",
            &link,
        ],
    )
}

fn defect_args<'a>(severity: &'a str, scope: &'a str) -> Vec<&'a str> {
    vec![
        "note",
        "write",
        "defect",
        "--title",
        "It breaks",
        "--scope",
        scope,
        "--severity",
        severity,
        "--effort",
        "S",
        "--evidence",
        "reproduced",
        "--actor",
        "normal use",
    ]
}

/// The binary as an agent `role` in `session`.
fn as_agent(dir: &Path, role: &str, session: SessionId, args: &[&str]) -> Run {
    let output = minifactory(dir)
        .env("MINIFACTORY_ROLE", role)
        .env("MINIFACTORY_SESSION", session.to_string())
        .args(args)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// A write run as the human that must succeed, whatever it printed.
fn go(dir: &Path, args: &[&str]) -> Run {
    let run = run(dir, args);
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    run
}

fn lines(run: &Run) -> Vec<&str> {
    run.stdout.lines().collect()
}

/// Every ref with its target, by name.
fn ref_map(repo: &Repo) -> BTreeMap<String, String> {
    refs(&repo.path)
        .into_iter()
        .map(|line| {
            let (name, target) = line.split_once(' ').unwrap();
            (name.to_owned(), target.to_owned())
        })
        .collect()
}

/// Asserts that, between `before` and now, no ref moved but the counters and the ones in
/// `moved`, and that the refs which appeared are exactly `appeared`, in name order.
#[track_caller]
fn assert_only(repo: &Repo, before: &BTreeMap<String, String>, moved: &[&str], appeared: &[&str]) {
    let after = ref_map(repo);
    for (name, target) in before {
        if name.contains("/counters/") || moved.iter().any(|m| name.ends_with(m)) {
            continue;
        }
        assert_eq!(after.get(name), Some(target), "{name} moved");
    }
    let new: Vec<String> = after
        .keys()
        .filter(|name| !before.contains_key(*name) && !name.contains("/counters/"))
        .map(|name| name.rsplit('/').next().unwrap().to_owned())
        .collect();
    assert_eq!(new, appeared, "new refs");
}

/// A mission done through the store, as a human and a reviewer would leave it.
fn done_mission(repo: &Repo, title: &str) -> MissionId {
    let store = repo.store();
    let (id, milestones) = mission(&store, title, 1);
    to_review(&store, id, &milestones);
    declare(&store, id, vec![Declaration::Valid]);
    id
}

// Milestone 1: `rules check`.

#[test]
fn without_the_file_rules_check_says_none_and_exits_0() {
    let repo = Repo::new();
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "rules none\nnote no .minifactory/rules.toml: this repository has no rules\n"
    );
    let json = repo.run(&["rules", "check", "--json"]);
    assert_eq!(json.code, 0, "{}", json.stderr);
    assert_eq!(json.json()["rules"], json!([]));
}

#[test]
fn a_file_the_model_refuses_exits_1_on_one_line_naming_the_file_and_the_cause() {
    let repo = repo();
    for (text, cause) in [
        ("[[rule]]\nname = \"a\"\nbogus = 1\n", "bogus"),
        (
            "[[rule]]\nname = \"a\"\ntypes = [\"debt\"]\nstatus = [\"open\"]\nat_least = 1\n[rule.alert]\ntitle = \"t\"\nlevel = \"warning\"\n[[rule]]\nname = \"a\"\ntypes = [\"debt\"]\nstatus = [\"open\"]\nat_least = 1\n[rule.alert]\ntitle = \"t\"\nlevel = \"warning\"\n",
            "used twice",
        ),
    ] {
        set_rules(&repo, text);
        let before = state_of(&repo.path);
        let run = repo.run(&["rules", "check"]);
        let line = run.assert_one_line_error();
        assert!(
            line.contains("cannot use the rules in .minifactory/rules.toml"),
            "{line}"
        );
        assert!(line.contains(cause), "{line}");
        assert!(line.contains("fix:"), "{line}");
        assert_eq!(run.stdout, "");
        assert_eq!(state_of(&repo.path), before);
    }
}

#[test]
fn in_a_bare_repository_rules_check_exits_1() {
    let pair = Pair::new();
    let run = run(&pair.authority, &["rules", "check"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("bare repository"), "{line}");
}

#[test]
fn a_file_of_comments_lists_no_rule() {
    let repo = repo();
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!run.stdout.contains("rule "), "{}", run.stdout);
}

#[test]
fn a_rule_over_five_small_debts_on_one_file_lists_the_mission_it_would_propose() {
    let repo = repo();
    set_rules(&repo, MISSION_RULE);
    let mut ids = Vec::new();
    for _ in 0..4 {
        ids.push(id_of(&debt(&repo, "src/a.rs")));
    }
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.stdout, "rule small-debts none\n");
    ids.push(id_of(&{
        // Written before the rules file exists, so nothing is proposed by the write.
        std::fs::remove_file(repo.path.join(FILE)).unwrap();
        let run = debt(&repo, "src/a.rs");
        set_rules(&repo, MISSION_RULE);
        run
    }));
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!("rule small-debts mission {} file src/a.rs\n", ids.join(" "))
    );
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert_eq!(
        json,
        json!({ "rules": [ {
            "name": "small-debts",
            "action": "mission",
            "proposals": [ {
                "notes": ids,
                "title": "Harden a file",
                "file": "src/a.rs",
            } ],
        } ] })
    );
    assert_eq!(state_of(&repo.path), before, "rules check wrote");
}

#[test]
fn a_critical_defect_lists_the_alert_it_would_raise() {
    let repo = repo();
    set_rules(&repo, ALERT_RULE);
    let id = id_of(&go(&repo.path, &defect_args("high", "project")));
    assert_eq!(
        repo.run(&["rules", "check"]).stdout,
        "rule critical-defect none\n"
    );
    std::fs::remove_file(repo.path.join(FILE)).unwrap();
    let critical = id_of(&go(&repo.path, &defect_args("critical", "project")));
    set_rules(&repo, ALERT_RULE);
    assert_ne!(id, critical);
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(
        run.stdout,
        format!("rule critical-defect alert {critical}\n")
    );
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert_eq!(
        json,
        json!({ "rules": [ {
            "name": "critical-defect",
            "action": "alert",
            "proposals": [ {
                "notes": [critical],
                "title": "A critical defect is open",
                "file": null,
            } ],
        } ] })
    );
    assert_eq!(state_of(&repo.path), before, "rules check wrote");
}

#[test]
fn a_question_that_two_missions_outlived_lists_the_inbox_entry_and_one_done_is_not_enough() {
    let repo = repo();
    step(
        &repo.path,
        &["question", "ask", "Which one?", "--scope", "project"],
    );
    next_second();
    // One done and one running.
    done_mission(&repo, "Done");
    let store = repo.store();
    let (running, milestones) = mission(&store, "Running", 1);
    declare(&store, running, vec![Declaration::Validate]);
    declare(
        &store,
        running,
        steps(milestones[0]).into_iter().take(1).collect(),
    );
    set_rules(&repo, INBOX_RULE);
    let before = state_of(&repo.path);
    assert_eq!(
        repo.run(&["rules", "check"]).stdout,
        "rule question-left-open none\n"
    );
    assert_eq!(state_of(&repo.path), before);
    // The running one becomes done.
    declare(
        &store,
        running,
        steps(milestones[0]).into_iter().skip(1).collect(),
    );
    declare(&store, running, vec![Declaration::Valid]);
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.stdout, "rule question-left-open inbox QST-0001\n");
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert_eq!(json["rules"][0]["action"], "inbox");
    assert_eq!(
        json["rules"][0]["proposals"][0]["notes"],
        json!(["QST-0001"])
    );
    assert_eq!(json["rules"][0]["proposals"][0]["file"], Value::Null);
    assert_eq!(state_of(&repo.path), before, "rules check wrote");
}

#[test]
fn every_rule_is_listed_in_file_order() {
    let repo = repo();
    set_rules(&repo, &format!("{ALERT_RULE}{MISSION_RULE}{INBOX_RULE}"));
    let run = repo.run(&["rules", "check"]);
    assert_eq!(
        run.stdout,
        "rule critical-defect none\nrule small-debts none\nrule question-left-open none\n"
    );
}

#[test]
fn rules_check_is_a_read_that_a_malformed_marker_does_not_stop() {
    let repo = repo();
    let plain = repo.run(&["rules", "check"]);
    for marker in ["", "human", "Coder", "coder "] {
        let run = run_as(&repo.path, marker, &["rules", "check"]);
        assert_eq!(run.code, 0, "{marker:?}: {}", run.stderr);
        assert_eq!(run.stdout, plain.stdout);
    }
}

#[test]
fn rules_check_is_listed_among_the_reads_and_nowhere_else() {
    let repo = repo();
    let help = repo.run(&["--help"]).stdout;
    let section = |heading: &str| -> Vec<String> {
        help.lines()
            .skip_while(|line| *line != format!("{heading}:"))
            .skip(1)
            .take_while(|line| line.starts_with("  "))
            .map(|line| line.split_whitespace().next().unwrap().to_owned())
            .collect()
    };
    assert!(section("Read").contains(&"rules".to_owned()), "{help}");
    assert!(!section("Work").contains(&"rules".to_owned()), "{help}");
    let line = help
        .lines()
        .find(|line| line.trim_start().starts_with("rules"))
        .unwrap();
    assert!(line.contains("writes nothing"), "{line}");
}

// Milestone 2: the rules write after `note write` and `question ask`.

/// MIS-0001 with a coder session on it.
fn coder_session(repo: &Repo) -> SessionId {
    let store = repo.store();
    let (mission, _) = mission(&store, "First", 1);
    session(&store, mission, Role::Coder, &[])
}

#[test]
fn a_critical_defect_by_the_human_writes_one_raised_project_alert_that_links_it() {
    let repo = repo();
    set_rules(&repo, ALERT_RULE);
    let before = ref_map(&repo);
    let run = go(&repo.path, &defect_args("critical", "project"));
    assert_eq!(
        lines(&run),
        [
            "defect DEF-0001 open project It breaks",
            "rule critical-defect alert ALR-0001 1 notes"
        ]
    );
    let alert = repo
        .store()
        .read::<Alert>(AlertId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(alert.status.as_str(), "raised");
    assert_eq!(alert.base.scope, NoteScope::Project);
    assert_eq!(alert.rule.as_ref().unwrap().as_str(), "critical-defect");
    assert_eq!(
        alert.base.links,
        [NoteLink::Entity("DEF-0001".parse::<EntityId>().unwrap())]
    );
    assert_eq!(
        alert.base.author.role,
        Role::Human(minifactory_model::HumanForm::Terminal)
    );
    assert_eq!(alert.base.author.session, None);
    assert_only(&repo, &before, &[], &["ALR-0001", "DEF-0001"]);
}

#[test]
fn a_critical_defect_by_a_coder_writes_an_alert_whose_author_is_the_coder_and_its_session() {
    let repo = repo();
    set_rules(&repo, ALERT_RULE);
    let session = coder_session(&repo);
    let run = as_agent(
        &repo.path,
        "coder",
        session,
        &defect_args("critical", "MIS-0001"),
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(
        lines(&run),
        [
            "defect DEF-0001 open MIS-0001 It breaks",
            "rule critical-defect alert ALR-0001 1 notes"
        ]
    );
    let alert = repo
        .store()
        .read::<Alert>(AlertId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(alert.status.as_str(), "raised");
    assert_eq!(alert.base.scope, NoteScope::Project);
    assert_eq!(alert.base.author.role, Role::Coder);
    assert_eq!(alert.base.author.session, Some(session));
    assert_eq!(alert.rule.as_ref().unwrap().as_str(), "critical-defect");
}

#[test]
fn the_json_of_a_write_gains_the_entities_the_rules_wrote() {
    let repo = repo();
    set_rules(&repo, ALERT_RULE);
    let json = go(
        &repo.path,
        &[&defect_args("critical", "project")[..], &["--json"]].concat(),
    )
    .json();
    assert_eq!(json["id"], "DEF-0001");
    assert_eq!(
        json["rules"],
        json!([{ "rule": "critical-defect", "action": "alert", "id": "ALR-0001", "notes": ["DEF-0001"] }])
    );
    assert!(json.get("rules_error").is_none(), "{json}");
}

#[test]
fn a_second_note_after_the_alert_proposes_nothing_more() {
    let repo = repo();
    set_rules(&repo, ALERT_RULE);
    go(&repo.path, &defect_args("critical", "project"));
    let before = ref_map(&repo);
    let run = go(
        &repo.path,
        &[
            "note",
            "write",
            "note",
            "--title",
            "Unrelated",
            "--scope",
            "project",
        ],
    );
    assert_eq!(lines(&run), ["note NTE-0001 open project Unrelated"]);
    // A defect that is not critical, and the critical one again, change nothing either.
    let low = go(&repo.path, &defect_args("low", "project"));
    assert_eq!(lines(&low).len(), 1, "{}", low.stdout);
    assert_only(&repo, &before, &[], &["DEF-0002", "NTE-0001"]);
    assert_eq!(
        repo.run(&["rules", "check"]).stdout,
        "rule critical-defect none\n"
    );
}

#[test]
fn the_fifth_small_debt_on_one_file_writes_one_draft_mission_that_links_the_five() {
    let repo = repo();
    set_rules(&repo, MISSION_RULE);
    for n in 1..=4 {
        let run = debt(&repo, "src/a.rs");
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_eq!(run.stdout.lines().count(), 1, "debt {n}: {}", run.stdout);
    }
    let before = ref_map(&repo);
    let run = debt(&repo, "src/a.rs");
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        lines(&run),
        [
            "debt DBT-0005 open project Tidy src/a.rs",
            "rule small-debts mission MIS-0001 5 notes"
        ]
    );
    let snapshot = repo
        .store()
        .read::<MissionSnapshot>(MissionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(snapshot.state, MissionState::Draft);
    let mission = &snapshot.mission;
    assert_eq!(mission.title, "Harden a file");
    assert_eq!(mission.touches, ["src/a.rs"]);
    assert_eq!(mission.rule.as_ref().unwrap().as_str(), "small-debts");
    let expected: Vec<EntityId> = (1..=5)
        .map(|n| format!("DBT-000{n}").parse().unwrap())
        .collect();
    assert_eq!(mission.links, expected);
    assert_eq!(mission.milestones.len(), 1);
    assert!(mission.drive.is_some());
    assert_only(
        &repo,
        &before,
        &[],
        &["DBT-0005", "DRV-0002", "MIL-0001", "MIS-0001"],
    );
    // `status` lists it as waiting for `ready`.
    let status = repo.run(&["status"]);
    assert!(
        status.stdout.contains("MIS-0001") && status.stdout.contains("Harden a file"),
        "{}",
        status.stdout
    );
    // A sixth debt on that file proposes nothing.
    let sixth = debt(&repo, "src/a.rs");
    assert_eq!(sixth.stdout.lines().count(), 1, "{}", sixth.stdout);
    assert_eq!(
        repo.run(&["rules", "check"]).stdout,
        "rule small-debts none\n"
    );
}

#[test]
fn show_of_a_rules_mission_prints_its_rule_and_a_link_for_each_note() {
    let repo = repo();
    set_rules(&repo, MISSION_RULE);
    for _ in 0..5 {
        debt(&repo, "src/a.rs");
    }
    let show = repo.run(&["show", "MIS-0001"]);
    assert_eq!(show.code, 0, "{}", show.stderr);
    assert!(
        show.stdout.lines().any(|line| line == "rule small-debts"),
        "{}",
        show.stdout
    );
    let links: Vec<&str> = show
        .stdout
        .lines()
        .filter(|line| line.starts_with("link debt "))
        .collect();
    assert_eq!(
        links,
        [
            "link debt DBT-0001 open Tidy src/a.rs",
            "link debt DBT-0002 open Tidy src/a.rs",
            "link debt DBT-0003 open Tidy src/a.rs",
            "link debt DBT-0004 open Tidy src/a.rs",
            "link debt DBT-0005 open Tidy src/a.rs",
        ]
    );
    // After its other links.
    let all: Vec<&str> = show.stdout.lines().collect();
    let last_other = all
        .iter()
        .rposition(|line| line.starts_with("link ") && !line.starts_with("link debt "))
        .unwrap();
    let first_debt = all
        .iter()
        .position(|line| line.starts_with("link debt "))
        .unwrap();
    assert!(last_other < first_debt, "{}", show.stdout);
    let json = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert!(json.to_string().contains("small-debts"), "{json}");
}

#[test]
fn a_mission_a_person_wrote_shows_no_rule_line() {
    let repo = repo();
    ready_mission(&repo.path);
    let show = repo.run(&["show", "MIS-0001"]);
    assert!(
        !show.stdout.lines().any(|line| line.starts_with("rule ")),
        "{}",
        show.stdout
    );
}

#[test]
fn a_question_after_the_threshold_writes_one_open_non_blocking_inbox_question() {
    let repo = repo();
    set_rules(&repo, INBOX_RULE);
    step(
        &repo.path,
        &["question", "ask", "Which one?", "--scope", "project"],
    );
    next_second();
    done_mission(&repo, "One");
    done_mission(&repo, "Two");
    let before = ref_map(&repo);
    let run = go(
        &repo.path,
        &["question", "ask", "And this one?", "--scope", "project"],
    );
    assert_eq!(
        lines(&run),
        [
            "question QST-0002 asked project - And this one?",
            "rule question-left-open inbox QST-0003 1 notes"
        ]
    );
    let question = repo
        .store()
        .read::<Question>(QuestionId::new(3))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(question.state().as_str(), "open");
    assert!(!question.blocking);
    assert!(question.options.is_empty());
    assert_eq!(question.scope(), NoteScope::Project);
    assert_eq!(
        question.rule.as_ref().unwrap().as_str(),
        "question-left-open"
    );
    assert_eq!(
        question.links,
        [NoteLink::Entity("QST-0001".parse::<EntityId>().unwrap())]
    );
    assert_only(&repo, &before, &[], &["QST-0002", "QST-0003"]);
    // Listed by `status` among the questions that block nothing.
    let status = repo.run(&["status"]);
    assert!(status.stdout.contains("QST-0003"), "{}", status.stdout);
    // A second question afterwards proposes nothing for the same one.
    let again = step(
        &repo.path,
        &["question", "ask", "Another?", "--scope", "project"],
    );
    assert_eq!(again.stdout.lines().count(), 1, "{}", again.stdout);
}

/// NB-0258: the inbox entry a rule writes is a question too, and no rule counts it.
#[test]
fn an_inbox_rule_does_not_select_the_questions_it_wrote() {
    let repo = repo();
    set_rules(
        &repo,
        r#"
[[rule]]
name = "inbox-all"
types = ["question"]
status = ["open"]
blocking = false
missions_since = 1
at_least = 1

[rule.inbox]
title = "A question waited a mission"
"#,
    );
    step(
        &repo.path,
        &["question", "ask", "Which one?", "--scope", "project"],
    );
    let store = repo.store();
    for title in ["One", "Two", "Three"] {
        next_second();
        let (id, milestones) = mission(&store, title, 1);
        to_review(&store, id, &milestones);
        let reviewer = session(&store, id, Role::Reviewer, &[]);
        let run = as_agent(
            &repo.path,
            "reviewer",
            reviewer,
            &["review", "valid", &id.to_string()],
        );
        assert_eq!(run.code, 0, "{title}: {}", run.stderr);
    }
    let questions: Vec<String> = ref_map(&repo)
        .into_keys()
        .filter(|name| name.contains("/questions/QST-"))
        .collect();
    assert_eq!(questions.len(), 2, "{questions:?}");
    let written = store
        .read::<Question>(QuestionId::new(2))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(written.rule.as_ref().unwrap().as_str(), "inbox-all");
    assert_eq!(
        written.links,
        [NoteLink::Entity("QST-0001".parse::<EntityId>().unwrap())]
    );
    assert_eq!(
        repo.run(&["rules", "check"]).stdout,
        "rule inbox-all none\n"
    );
}

#[test]
fn a_rule_table_that_is_no_list_is_refused_naming_the_list_form() {
    let repo = repo();
    set_rules(&repo, "[rule]\nname = \"a\"\n");
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    let line = run.assert_one_line_with_code(1);
    assert!(line.contains("[[rule]]"), "{line}");
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn an_agent_question_writes_the_inbox_entry_authored_by_the_agent() {
    let repo = repo();
    set_rules(&repo, INBOX_RULE);
    let session = coder_session(&repo);
    let first = as_agent(
        &repo.path,
        "coder",
        session,
        &["question", "ask", "Which one?", "--blocking", "false"],
    );
    assert_eq!(first.code, 0, "{}", first.stderr);
    next_second();
    done_mission(&repo, "One");
    done_mission(&repo, "Two");
    let run = as_agent(
        &repo.path,
        "coder",
        session,
        &["question", "ask", "Again?", "--blocking", "false"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        lines(&run)[1],
        "rule question-left-open inbox QST-0003 1 notes",
        "{}",
        run.stdout
    );
    let question = repo
        .store()
        .read::<Question>(QuestionId::new(3))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(question.role, Role::Coder);
    assert_eq!(question.session, Some(session));
}

#[test]
fn no_rule_decides_the_entities_it_writes_wait_on_a_human_and_nothing_else_moves() {
    let repo = repo();
    set_rules(&repo, &format!("{ALERT_RULE}{MISSION_RULE}"));
    let first = debt(&repo, "src/a.rs");
    assert_eq!(first.code, 0, "{}", first.stderr);
    for _ in 0..3 {
        debt(&repo, "src/a.rs");
    }
    go(&repo.path, &defect_args("critical", "project"));
    let before = ref_map(&repo);
    debt(&repo, "src/a.rs");
    // Every ref but the counters and the new ones is what it was; the debts are open.
    assert_only(
        &repo,
        &before,
        &[],
        &["DBT-0005", "DRV-0002", "MIL-0001", "MIS-0001"],
    );
    let store = repo.store();
    for n in 1..=5 {
        let debt = store
            .read::<Debt>(DebtId::new(n))
            .unwrap()
            .unwrap()
            .snapshot;
        assert_eq!(debt.status.as_str(), "open");
    }
    let alert = store
        .read::<Alert>(AlertId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(alert.status.as_str(), "raised");
    let mission = store
        .read::<MissionSnapshot>(MissionId::new(1))
        .unwrap()
        .unwrap();
    assert_eq!(mission.snapshot.state, MissionState::Draft);
}

#[test]
fn a_refused_file_after_note_write_leaves_the_note_and_says_the_rules_did_not_run() {
    let repo = repo();
    set_rules(&repo, "[[rule]]\nname = \"a\"\nbogus = 1\n");
    let before = ref_map(&repo);
    let run = run(
        &repo.path,
        &[
            "note", "write", "note", "--title", "Kept", "--scope", "project",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = lines(&run);
    assert_eq!(out[0], "note NTE-0001 open project Kept");
    assert_eq!(out.len(), 2, "{}", run.stdout);
    assert!(out[1].starts_with("note rules not run: "), "{}", run.stdout);
    assert!(out[1].contains("bogus"), "{}", run.stdout);
    assert_only(&repo, &before, &[], &["NTE-0001"]);
    let json = run_json(
        &repo,
        &[
            "note", "write", "note", "--title", "Again", "--scope", "project", "--json",
        ],
    );
    assert_eq!(json["id"], "NTE-0002");
    assert!(json["rules_error"].to_string().contains("bogus"), "{json}");
}

fn run_json(repo: &Repo, args: &[&str]) -> Value {
    let run = repo.run(args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    run.json()
}

#[test]
fn a_proposal_that_cannot_be_written_is_named_and_the_command_still_succeeds() {
    let repo = repo();
    set_rules(&repo, ALERT_RULE);
    // A stale lock on the alert's ref makes its creation fail.
    let lock = repo.path.join(".git/refs/minifactory/alerts");
    std::fs::create_dir_all(&lock).unwrap();
    std::fs::write(lock.join("ALR-0001.lock"), "").unwrap();
    let run = run(&repo.path, &defect_args("critical", "project"));
    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = lines(&run);
    assert_eq!(out[0], "defect DEF-0001 open project It breaks");
    assert_eq!(out.len(), 2, "{}", run.stdout);
    assert!(
        out[1].starts_with("note rule critical-defect failed: "),
        "{}",
        run.stdout
    );
}

#[test]
fn without_the_file_the_four_commands_print_what_they_always_printed() {
    let repo = Repo::new();
    code_commit(&repo);
    let write = repo.run(&[
        "note", "write", "note", "--title", "T", "--scope", "project",
    ]);
    assert_eq!(write.stdout, "note NTE-0001 open project T\n");
    let write = repo.run(&[
        "note", "write", "note", "--title", "U", "--scope", "project", "--json",
    ]);
    assert_eq!(
        write.json(),
        json!({
            "id": "NTE-0002", "type": "note", "status": "open", "scope": "project",
            "author": "human", "session": null,
        })
    );
    let ask = repo.run(&["question", "ask", "Which?", "--scope", "project"]);
    assert_eq!(ask.stdout, "question QST-0001 asked project - Which?\n");
    let ask = repo.run(&["question", "ask", "Which?", "--scope", "project", "--json"]);
    let json = ask.json();
    assert!(
        json.get("rules").is_none() && json.get("rules_error").is_none(),
        "{json}"
    );
    in_review(&repo.path);
    let valid = run_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(valid.stdout, "review MIS-0001 valid done\n");
    let repo = Repo::new();
    in_review(&repo.path);
    let not_valid = run_as(
        &repo.path,
        "reviewer",
        &["review", "not-valid", "MIS-0001", "--finding", "One"],
    );
    assert_eq!(
        not_valid.stdout,
        "review MIS-0001 not-valid round 1 fixes FIX-0001\n"
    );
}

#[test]
fn a_file_with_no_rule_leaves_the_output_unchanged_too() {
    let repo = repo();
    let write = repo.run(&[
        "note", "write", "note", "--title", "T", "--scope", "project", "--json",
    ]);
    let json = write.json();
    assert!(
        json.get("rules").is_none() && json.get("rules_error").is_none(),
        "{json}"
    );
    assert_eq!(write.stderr, "");
}

#[test]
fn a_plan_file_cannot_set_the_rule_or_the_links() {
    let repo = repo();
    for extra in ["rule = \"small-debts\"\n", "links = [\"DBT-0001\"]\n"] {
        let text = plan_text("Planned", &[]).replacen(
            "difficulty = \"medium\"\n",
            &format!("difficulty = \"medium\"\n{extra}"),
            1,
        );
        let plan = plan_file(&repo.outside(), "plan", &text);
        let before = state_of(&repo.path);
        let run = repo.run(&["mission", "new", "--from", &plan]);
        let line = run.assert_one_line_error();
        assert!(line.contains("cannot read the plan"), "{line}");
        assert_eq!(state_of(&repo.path), before);
    }
}

// Milestone 3: the rules run after a verdict, and a valid rule mission fixes its notes.

/// MIS-0001, a mission of a person, in review, with a reviewer session on it.
fn reviewing() -> (Repo, SessionId) {
    let repo = repo();
    in_review(&repo.path);
    let store = repo.store();
    let session = session(&store, MissionId::new(1), Role::Reviewer, &[]);
    (repo, session)
}

#[test]
fn review_not_valid_runs_the_rules_after_the_verdict() {
    let (repo, session) = reviewing();
    // A critical defect written during the review, when no rules file was there.
    std::fs::remove_file(repo.path.join(FILE)).unwrap();
    go(&repo.path, &defect_args("critical", "project"));
    set_rules(&repo, ALERT_RULE);
    let run = as_agent(
        &repo.path,
        "reviewer",
        session,
        &["review", "not-valid", "MIS-0001", "--finding", "One"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        lines(&run),
        [
            "review MIS-0001 not-valid round 1 fixes FIX-0001",
            "rule critical-defect alert ALR-0001 1 notes"
        ]
    );
    let alert = repo
        .store()
        .read::<Alert>(AlertId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(alert.base.author.role, Role::Reviewer);
    assert_eq!(alert.base.author.session, Some(session));
    assert_eq!(alert.status.as_str(), "raised");
}

#[test]
fn review_valid_runs_the_rules_after_the_verdict() {
    let (repo, session) = reviewing();
    std::fs::remove_file(repo.path.join(FILE)).unwrap();
    go(&repo.path, &defect_args("critical", "project"));
    set_rules(&repo, ALERT_RULE);
    let run = as_agent(
        &repo.path,
        "reviewer",
        session,
        &["review", "valid", "MIS-0001", "--json"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["verdict"], "valid");
    assert_eq!(
        json["rules"],
        json!([{ "rule": "critical-defect", "action": "alert", "id": "ALR-0001", "notes": ["DEF-0001"] }])
    );
    assert!(json.get("fixed").is_none(), "{json}");
}

#[test]
fn a_reviewer_without_a_session_gets_a_note_when_a_rule_has_something_to_write() {
    let (repo, _) = reviewing();
    std::fs::remove_file(repo.path.join(FILE)).unwrap();
    go(&repo.path, &defect_args("critical", "project"));
    set_rules(&repo, ALERT_RULE);
    let run = run_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = lines(&run);
    assert_eq!(out[0], "review MIS-0001 valid done");
    assert!(out[1].starts_with("note rules not run: "), "{}", run.stdout);
    assert!(out[1].contains("MINIFACTORY_SESSION"), "{}", run.stdout);
}

/// Three debts and two defects under the mixed rule: the fifth write proposes MIS-0001
/// over all five.
fn rule_mission() -> Repo {
    let repo = repo();
    set_rules(&repo, MIXED_RULE);
    for _ in 0..3 {
        assert_eq!(debt(&repo, "src/a.rs").code, 0);
    }
    for _ in 0..2 {
        go(&repo.path, &defect_args("low", "project"));
    }
    repo
}

#[test]
fn a_valid_rules_mission_sets_its_open_debts_and_defects_fixed_and_leaves_the_rest() {
    let repo = rule_mission();
    assert_eq!(
        repo.store()
            .read::<MissionSnapshot>(MissionId::new(1))
            .unwrap()
            .unwrap()
            .snapshot
            .mission
            .links
            .len(),
        5
    );
    // DBT-0003 is fixed and DEF-0001 obsolete before the verdict; the others stay open.
    step(&repo.path, &["note", "fix", "DBT-0003"]);
    step(&repo.path, &["note", "obsolete", "DEF-0001", "gone"]);
    // An open debt no rule mission links: one note is below the rule's threshold.
    let unlinked = id_of(&debt(&repo, "src/b.rs"));
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&repo.path, "MIL-0001", "tests");
    let before = ref_map(&repo);
    let run = run_as(
        &repo.path,
        "reviewer",
        &["review", "valid", "MIS-0001", "--json"],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["fixed"], json!(["DBT-0001", "DBT-0002", "DEF-0002"]));
    let status_of = |id: &str| -> String {
        let shown = repo.run(&["show", id, "--json"]).json();
        shown["state"].as_str().unwrap().to_owned()
    };
    for id in ["DBT-0001", "DBT-0002", "DBT-0003", "DEF-0002"] {
        assert_eq!(status_of(id), "fixed", "{id}");
    }
    assert_eq!(status_of("DEF-0001"), "obsolete");
    assert_eq!(status_of(&unlinked), "open");
    for id in ["DBT-0001", "DBT-0002", "DEF-0002"] {
        assert_eq!(
            actors(&repo.path, id).last().unwrap(),
            "agent:reviewer",
            "{id}"
        );
    }
    // DBT-0003 and DEF-0001 kept their histories: created, then one move.
    assert_eq!(actors(&repo.path, "DBT-0003").len(), 2);
    assert_eq!(actors(&repo.path, "DEF-0001").len(), 2);
    // No ref appeared, and the only ones that moved are the three notes and the mission.
    let after = ref_map(&repo);
    assert_eq!(after.len(), before.len(), "a ref appeared");
    for (name, target) in &before {
        let short = name.rsplit('/').next().unwrap();
        if after.get(name) != Some(target) {
            assert!(
                ["DBT-0001", "DBT-0002", "DEF-0002"].contains(&short)
                    || short == "MIS-0001"
                    || short == "MIL-0001"
                    || short.starts_with("DRV")
                    || name.contains("/counters/"),
                "{name} moved"
            );
        }
    }
    // After it the rule counts none of those notes.
    assert_eq!(
        repo.run(&["rules", "check"]).stdout,
        "rule five-notes none\n"
    );
}

#[test]
fn review_valid_of_a_rules_mission_prints_a_line_for_each_note_it_set_fixed() {
    let repo = rule_mission();
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&repo.path, "MIL-0001", "tests");
    let run = run_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        lines(&run),
        [
            "review MIS-0001 valid done",
            "fixed DBT-0001",
            "fixed DBT-0002",
            "fixed DBT-0003",
            "fixed DEF-0001",
            "fixed DEF-0002"
        ]
    );
}

#[test]
fn review_valid_of_a_mission_with_no_links_changes_no_note_and_prints_no_fixed_line() {
    let repo = repo();
    let note = id_of(&debt(&repo, "src/a.rs"));
    in_review(&repo.path);
    let before = ref_map(&repo);
    let run = run_as(
        &repo.path,
        "reviewer",
        &["review", "valid", "MIS-0001", "--json"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert!(json.get("fixed").is_none(), "{json}");
    assert_eq!(repo.run(&["show", &note, "--json"]).json()["state"], "open");
    assert_eq!(
        ref_map(&repo).get("refs/minifactory/debts/DBT-0001"),
        before.get("refs/minifactory/debts/DBT-0001")
    );
    let text = Repo::new();
    in_review(&text.path);
    let run = run_as(&text.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(run.stdout, "review MIS-0001 valid done\n");
}

#[test]
fn a_note_that_cannot_be_set_fixed_is_named_and_the_verdict_stands() {
    let repo = rule_mission();
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&repo.path, "MIL-0001", "tests");
    let lock = repo.path.join(".git/refs/minifactory/debts");
    std::fs::write(lock.join("DBT-0002.lock"), "").unwrap();
    let run = run_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = lines(&run);
    assert_eq!(out[0], "review MIS-0001 valid done");
    assert!(out.contains(&"fixed DBT-0001"), "{}", run.stdout);
    assert!(
        out.iter()
            .any(|line| line.starts_with("note DBT-0002 not fixed: ")),
        "{}",
        run.stdout
    );
}

#[test]
fn a_valid_verdict_recorded_by_the_human_sets_the_open_debt_fixed_by_the_human() {
    let repo = rule_mission();
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&repo.path, "MIL-0001", "tests");
    let run = repo.run(&["review", "valid", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(
        run.json()["fixed"],
        json!(["DBT-0001", "DBT-0002", "DBT-0003", "DEF-0001", "DEF-0002"])
    );
    let shown = repo.run(&["show", "DBT-0001", "--json"]).json();
    assert_eq!(shown["state"], "fixed");
    let log = repo.run(&["log", "DBT-0001"]);
    assert_eq!(log.code, 0, "{}", log.stderr);
    let last = log.stdout.lines().last().unwrap();
    assert!(last.contains("fixed") && last.contains("human"), "{last}");
    assert_eq!(actors(&repo.path, "DBT-0001").last().unwrap(), "human");
}

// MIS-0092: the `steward` line of `rules check`.

const STEWARD_EVERY_2: &str = "[steward]\nevery = 2\n";

/// A steward session that ended at `ended`, in seconds, by the clock of the test.
fn steward_ended(repo: &Repo, ended: u64) -> SessionId {
    let store = repo.store();
    crate::steward::steward_session(
        &store,
        "desk",
        crate::sessions::now() - 60,
        &[SessionEvent::Ended {
            at: at(ended),
            how: Ending::Exited { code: 0 },
        }],
    )
}

#[test]
fn rules_check_says_how_many_missions_are_done_and_whether_a_steward_is_due() {
    let repo = repo();
    set_rules(&repo, STEWARD_EVERY_2);
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout, "rules none\nsteward every 2 done 0 launch no\n");
    assert_eq!(state_of(&repo.path), before);

    done_mission(&repo, "One");
    done_mission(&repo, "Two");
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(
        run.stdout,
        "rules none\nsteward every 2 done 2 launch yes\n"
    );
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert_eq!(
        json["steward"],
        json!({ "every": 2, "done": 2, "launch": true, "running": null })
    );
    assert_eq!(json["rules"], json!([]));
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_steward_session_that_ended_after_the_missions_resets_the_count() {
    let repo = repo();
    done_mission(&repo, "One");
    done_mission(&repo, "Two");
    steward_ended(&repo, crate::sessions::now() + 3600);
    set_rules(&repo, STEWARD_EVERY_2);
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.stdout, "rules none\nsteward every 2 done 0 launch no\n");
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert_eq!(
        json["steward"],
        json!({ "every": 2, "done": 0, "launch": false, "running": null })
    );
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_running_steward_session_blocks_the_launch_and_is_named() {
    let repo = repo();
    done_mission(&repo, "One");
    done_mission(&repo, "Two");
    let store = repo.store();
    let running = crate::steward::steward_session(&store, "desk", crate::sessions::now(), &[]);
    set_rules(&repo, STEWARD_EVERY_2);
    let before = state_of(&repo.path);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(
        run.stdout,
        format!("rules none\nsteward every 2 done 2 launch no running {running}\n")
    );
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert_eq!(
        json["steward"],
        json!({ "every": 2, "done": 2, "launch": false, "running": running.to_string() })
    );
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn the_steward_line_follows_the_rule_lines() {
    let repo = repo();
    set_rules(&repo, &format!("{INBOX_RULE}\n{STEWARD_EVERY_2}"));
    let run = repo.run(&["rules", "check"]);
    assert_eq!(
        run.stdout,
        "rule question-left-open none\nsteward every 2 done 0 launch no\n"
    );
}

#[test]
fn a_refused_steward_table_exits_1_naming_the_file_and_the_key_and_writes_nothing() {
    let repo = repo();
    for (text, cause) in [
        ("[steward]\nevery = 0\n", "steward.every"),
        ("[steward]\n", "steward.every is missing"),
        ("steward = 3\n", "steward is not a table"),
        ("[steward]\nevery = 2\ncolour = 1\n", "steward.colour"),
    ] {
        set_rules(&repo, text);
        let before = state_of(&repo.path);
        let run = repo.run(&["rules", "check"]);
        let line = run.assert_one_line_error();
        assert!(
            line.contains("cannot use the rules in .minifactory/rules.toml"),
            "{line}"
        );
        assert!(line.contains(cause), "{line}");
        assert_eq!(run.stdout, "");
        assert_eq!(state_of(&repo.path), before);
    }
}

#[test]
fn without_a_steward_table_the_text_and_the_json_have_no_steward() {
    let repo = repo();
    done_mission(&repo, "One");
    set_rules(&repo, INBOX_RULE);
    let run = repo.run(&["rules", "check"]);
    assert!(!run.stdout.contains("steward"), "{}", run.stdout);
    let json = repo.run(&["rules", "check", "--json"]).json();
    assert!(json.get("steward").is_none(), "{json}");
    let none = Repo::new();
    assert!(
        none.run(&["rules", "check", "--json"])
            .json()
            .get("steward")
            .is_none()
    );
}

// MIS-0226: checkpoints are files that `rules check` validates.

const CHECKPOINT: &str = "name = \"check time\"\nview = \"per_day\"\nrecommendation = \"Split the slowest check.\"\n[thresholds]\ngreen = 5.0\norange = 10.0\n";

#[test]
fn a_valid_checkpoint_is_listed_by_rules_check() {
    let repo = Repo::new();
    write_file(&repo.path, "rules/inspection/check-time.toml", CHECKPOINT);
    let run = repo.run(&["rules", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("checkpoint check time view per_day ok"),
        "{}",
        run.stdout
    );
}

#[test]
fn a_checkpoint_naming_an_unknown_view_fails_rules_check_naming_the_file_and_the_view() {
    let repo = Repo::new();
    let text = CHECKPOINT.replace("per_day", "no_such_view");
    write_file(&repo.path, "rules/inspection/check-time.toml", &text);
    let run = repo.run(&["rules", "check"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("rules/inspection/check-time.toml"), "{line}");
    assert!(line.contains("no_such_view"), "{line}");
}
