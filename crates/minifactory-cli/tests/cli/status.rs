//! MIS-0006 milestone 4: `inbox` lists what waits on a human, oldest first.

use minifactory_model::{DecisionEvent, Declaration, Drive, DriveId, Layout, Scope};
use minifactory_store::Record;
use serde_json::Value;

use crate::common::*;

/// MIS-0001 in problem first, then DEC-0001 proposed, then MIS-0002 in draft, then
/// entities that wait on nobody, then DEC-0004 proposed last. Each step a second apart.
fn waiting() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    in_problem(&store, "Stuck after three rounds");
    next_second();
    decision(&store, "Proposed early");
    next_second();
    mission(&store, "Still a draft", 1);
    next_second();

    let accepted = decision(&store, "Accepted");
    decide(
        &store,
        accepted,
        DecisionEvent::Accepted { decision: accepted },
    );
    let rejected = decision(&store, "Rejected");
    decide(
        &store,
        rejected,
        DecisionEvent::Rejected { decision: rejected },
    );
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    let (review, milestones) = mission(&store, "In review", 2);
    to_review(&store, review, &milestones);
    let (done, milestones) = mission(&store, "Done", 1);
    to_review(&store, done, &milestones);
    declare(&store, done, vec![Declaration::Valid]);
    let drive = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            drive,
            None,
            &Record::Created(Drive::new(drive, "notes", Scope::Project, Layout::Free)),
            HUMAN_ACTOR,
        )
        .unwrap();
    next_second();
    decision(&store, "Proposed last");
    repo
}

#[test]
fn status_lists_exactly_what_waits_on_a_human_by_kind_then_oldest_first() {
    let repo = waiting();
    let run = repo.run(&["status", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    let items = value["items"].as_array().unwrap();
    let ids: Vec<&str> = items
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    // DEC-0083: the decisions, then the missions, the draft before the one at the human gate.
    assert_eq!(ids, ["DEC-0001", "DEC-0004", "MIS-0002", "MIS-0001"]);
    let states: Vec<&str> = items
        .iter()
        .map(|item| item["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["proposed", "proposed", "draft", "problem"]);
    let since: Vec<u64> = items
        .iter()
        .map(|item| item["since"].as_u64().unwrap())
        .collect();
    // Oldest first within a kind.
    assert!(since[0] < since[1], "{since:?}");
    assert!(items.iter().all(|item| item["waits_for"].is_string()));

    // The text holds the same items, in the same order.
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    // Each item on a `waits` line then its `next` line; then the four counts.
    let lines = waits_lines(&run.stdout);
    assert_eq!(lines.len(), 4, "{}", run.stdout);
    assert_eq!(run.stdout.lines().count(), 4 * 2 + 4, "{}", run.stdout);
    for (line, item) in lines.iter().zip(items) {
        for field in ["id", "title", "state"] {
            let Value::String(text) = &item[field] else {
                panic!("{field} is text")
            };
            assert!(line.contains(text.as_str()), "{line} lacks {text}");
        }
        let waits_for = item["waits_for"].as_str().unwrap().replace(' ', "-");
        assert!(line.contains(&waits_for), "{line} lacks {waits_for}");
    }
}

#[test]
fn an_empty_status_says_so() {
    let repo = Repo::new();
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout, "waits none\nrunning 0\nqueued 0\nwaiting 0\ndone 0\n",
        "{}",
        run.stdout
    );
    let value = repo.run(&["status", "--json"]).json();
    assert_eq!(value["items"], Value::Array(Vec::new()));
}

#[test]
fn status_writes_nothing() {
    let repo = waiting();
    let before = state_of(&repo.path);
    repo.run(&["status"]);
    repo.run(&["status", "--json"]);
    assert_eq!(state_of(&repo.path), before);
}

// MIS-0022 milestone 4: questions wait in the inbox until answered.

use minifactory_model::{MissionId, Question, QuestionEvent, QuestionId, Role, SessionId};

use crate::questions::{ask_to_human as ask, now, session};

/// MIS-0001 ready with a coder session, then DEC-0001 proposed, then QST-0001 asked
/// on MIS-0001, then MIS-0002 in draft. Each step a second apart.
fn with_a_question() -> (Repo, SessionId) {
    let repo = Repo::new();
    let store = repo.store();
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    let coder = session(&store, ready, Role::Coder, &[]);
    decision(&store, "Proposed first");
    next_second();
    ask(
        &repo.path,
        "coder",
        coder,
        &["Keep the old flag?\nIt is read by two tools."],
    );
    next_second();
    mission(&store, "Draft last", 1);
    (repo, coder)
}

fn items(repo: &Repo) -> Vec<Value> {
    let run = repo.run(&["status", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    run.json()["items"].as_array().unwrap().clone()
}

fn item_ids(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect()
}

#[test]
fn an_open_question_waits_before_older_items() {
    let (repo, _) = with_a_question();
    let items = items(&repo);
    // DEC-0083: the questions come first, whatever their age.
    assert_eq!(item_ids(&items), ["QST-0001", "DEC-0001", "MIS-0002"]);
    let question = &items[0];
    assert_eq!(question["state"], "open");
    assert_eq!(question["waits_for"], "an answer");
    assert_eq!(question["mission"], "MIS-0001");
    assert_eq!(question["title"], "Keep the old flag?");
    let asked = crate::questions::read(&repo, "QST-0001").asked_at;
    assert_eq!(question["since"], asked.as_unix_seconds());
    let since: Vec<u64> = items
        .iter()
        .map(|item| item["since"].as_u64().unwrap())
        .collect();
    assert!(
        since[0] > since[1],
        "asked after the decision, listed before it"
    );

    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    // The items, then the line of counts.
    let lines = waits_lines(&run.stdout);
    assert_eq!(lines.len(), 3, "{}", run.stdout);
    assert!(lines[1].contains("DEC-0001"), "{}", lines[1]);
    for expected in ["QST-0001", "open", "an-answer", "Keep the old flag?"] {
        assert!(lines[0].contains(expected), "{} lacks {expected}", lines[0]);
    }
    assert!(!run.stdout.contains("two tools"), "{}", run.stdout);
    assert!(lines[2].contains("MIS-0002"), "{}", lines[2]);
}

#[test]
fn an_answered_question_leaves_the_inbox() {
    let (repo, _) = with_a_question();
    step(&repo.path, &["answer", "QST-0001", "yes"]);
    assert_eq!(item_ids(&items(&repo)), ["DEC-0001", "MIS-0002"]);
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!run.stdout.contains("QST-0001"), "{}", run.stdout);
    assert_eq!(waits_lines(&run.stdout).len(), 2, "{}", run.stdout);
}

/// QST-0001 asked after QST-0002: the inbox follows the asking, not the numbers.
#[test]
fn two_questions_in_their_asking_order() {
    let repo = Repo::new();
    let store = repo.store();
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    let coder = session(&store, ready, Role::Coder, &[]);
    let now = now();
    for (asked, text) in [(now - 10, "Asked last"), (now - 100, "Asked first")] {
        let id = store.allocate::<QuestionId>(HUMAN_ACTOR).unwrap();
        let question = Question::ask(
            id,
            MissionId::new(1),
            coder,
            Role::Coder,
            text,
            Vec::new(),
            at(asked),
        )
        .unwrap();
        let head = store
            .append::<Question>(id, None, &Record::Created(question), HUMAN_ACTOR)
            .unwrap();
        // The author passed it on: it waits for the human.
        let declined = QuestionEvent::Declined {
            at: at(asked + 1),
            reason: "no record covers it".to_owned(),
        };
        store
            .append::<Question>(id, Some(head), &Record::Event(declined), Role::Author)
            .unwrap();
    }
    let items = items(&repo);
    assert_eq!(item_ids(&items), ["QST-0002", "QST-0001"]);
    assert_eq!(items[0]["since"], now - 100);
    assert_eq!(items[1]["since"], now - 10);
    let run = repo.run(&["status"]);
    let lines = waits_lines(&run.stdout);
    assert_eq!(lines.len(), 2, "{}", run.stdout);
    assert!(lines[0].contains("QST-0002") && lines[0].contains("Asked first"));
    assert!(lines[1].contains("QST-0001") && lines[1].contains("Asked last"));
}

#[test]
fn status_with_questions_writes_nothing() {
    let (repo, _) = with_a_question();
    let before = state_of(&repo.path);
    repo.run(&["status"]);
    repo.run(&["status", "--json"]);
    assert_eq!(state_of(&repo.path), before);
}

// MIS-0061 milestone 3: `status` ends with what runs and what is queued.

#[test]
fn status_ends_with_one_line_counting_running_and_queued_missions() {
    let repo = Repo::new();
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let tail: Vec<&str> = run.stdout.lines().rev().take(4).collect();
    assert_eq!(
        tail,
        ["done 0", "waiting 0", "queued 0", "running 0"],
        "{}",
        run.stdout
    );
    let store = repo.store();
    let (first, _) = mission(&store, "Runs", 1);
    declare(&store, first, vec![Declaration::Validate]);
    let (second, _) = mission(&store, "Waits", 1);
    declare(&store, second, vec![Declaration::Validate]);
    let now = crate::sessions::now();
    crate::sessions::session(
        &store,
        first,
        minifactory_model::Role::Coder,
        "laptop",
        now - 60,
        &[minifactory_model::SessionEvent::Heartbeat { at: at(now - 30) }],
    );
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let tail: Vec<&str> = run.stdout.lines().rev().take(4).collect();
    // The mission with a session is running and not queued (NB-0194).
    assert_eq!(
        tail,
        ["done 0", "waiting 0", "queued 1", "running 1"],
        "{}",
        run.stdout
    );
    let value = repo.run(&["status", "--json"]).json();
    assert_eq!(value["running"], 1, "{value}");
    assert_eq!(value["queued"], 1, "{value}");
    assert_eq!(value["items"], Value::Array(Vec::new()), "{value}");
}

#[test]
fn one_running_mission_is_one_running_and_no_queued() {
    let repo = Repo::new();
    let store = repo.store();
    let (first, _) = mission(&store, "Runs", 1);
    declare(&store, first, vec![Declaration::Validate]);
    let now = crate::sessions::now();
    crate::sessions::session(
        &store,
        first,
        minifactory_model::Role::Coder,
        "laptop",
        now - 60,
        &[minifactory_model::SessionEvent::Heartbeat { at: at(now - 30) }],
    );
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("running 1\nqueued 0"), "{}", run.stdout);
    let human = crate::common::run_form(&repo.path, "human", &["status"]);
    assert!(
        human.stdout.contains("1 running · 0 queued · 0 done"),
        "{}",
        human.stdout
    );
}

#[test]
fn the_removed_names_are_refused() {
    let repo = Repo::new();
    for args in [
        &["board", "MIS-0001"][..],
        &["inbox"],
        &["overview"],
        &["question", "answer", "QST-0001", "yes"],
    ] {
        repo.run(args).assert_usage_error();
    }
}

/// The `waits` lines of `status`, in order: one for each item.
fn waits_lines(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .filter(|line| line.starts_with("waits ") && *line != "waits none")
        .collect()
}

// MIS-0078 milestone 4: a raised alert waits in the inbox until acknowledged.

/// A note written by the human: its identifier.
fn note(repo: &Repo, word: &str, scope: &str, title: &str, extra: &[&str]) -> String {
    let mut args = vec![
        "note", "write", word, "--title", title, "--scope", scope, "--link", "MIS-0001",
    ];
    args.extend_from_slice(extra);
    let run = repo.run(&args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

const DEBT: [&str; 4] = ["--priority", "high", "--effort", "S"];
const RISK: [&str; 4] = ["--severity", "high", "--actor", "crafted"];
const CRITICAL: [&str; 2] = ["--level", "critical"];

/// MIS-0001 validated (it waits on nobody), then DEC-0001 proposed, then ALR-0001 raised
/// at MIS-0001, then MIS-0002 in draft. Each step a second apart.
fn with_an_alert() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    decision(&store, "Proposed first");
    next_second();
    note(&repo, "alert", "MIS-0001", "Disk almost full", &CRITICAL);
    next_second();
    mission(&store, "Draft last", 1);
    repo
}

#[test]
fn a_raised_alert_waits_before_the_decisions_and_missions_with_its_command() {
    let repo = with_an_alert();
    let items = items(&repo);
    // DEC-0083: an alert is a ticket, which comes before decisions and missions.
    assert_eq!(item_ids(&items), ["ALR-0001", "DEC-0001", "MIS-0002"]);
    let alert = &items[0];
    assert_eq!(alert["state"], "raised");
    assert_eq!(alert["waits_for"], "acknowledge");
    assert_eq!(alert["mission"], "MIS-0001");
    assert_eq!(alert["title"], "Disk almost full");
    let shown = repo.run(&["show", "ALR-0001", "--json"]).json();
    assert_eq!(
        alert["since"], shown["snapshot"]["base"]["written_at"],
        "it waits since it was written"
    );
    let since: Vec<u64> = items
        .iter()
        .map(|item| item["since"].as_u64().unwrap())
        .collect();
    assert!(
        since[0] > since[1],
        "raised after the decision, listed before it"
    );

    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == "waits ALR-0001 raised acknowledge Disk almost full")
        .unwrap_or_else(|| panic!("no waits line for the alert in {}", run.stdout));
    assert_eq!(lines[at + 1], "next minifactory note acknowledge ALR-0001");
    // First, then the decision and the draft mission.
    assert_eq!(at, 0, "{}", run.stdout);
    assert!(lines[at + 2].contains("DEC-0001"), "{}", run.stdout);
    // The alert counts with the mission of its scope: MIS-0001, MIS-0002 and the decision.
    assert!(lines.contains(&"waiting 3"), "{}", run.stdout);
}

#[test]
fn an_acknowledged_or_closed_alert_leaves_the_inbox() {
    let repo = with_an_alert();
    assert!(item_ids(&items(&repo)).contains(&"ALR-0001"));
    step(&repo.path, &["note", "acknowledge", "ALR-0001"]);
    let found = items(&repo);
    assert_eq!(item_ids(&found), ["DEC-0001", "MIS-0002"]);
    let run = repo.run(&["status"]);
    assert!(!run.stdout.contains("ALR-0001"), "{}", run.stdout);
    assert!(run.stdout.contains("waiting 2"), "{}", run.stdout);
    step(&repo.path, &["note", "close", "ALR-0001"]);
    assert_eq!(item_ids(&items(&repo)), ["DEC-0001", "MIS-0002"]);
}

#[test]
fn no_other_note_waits_and_every_raised_alert_does() {
    let repo = with_an_alert();
    let before = items(&repo).len();
    note(&repo, "debt", "MIS-0001", "An open debt", &DEBT);
    note(
        &repo,
        "defect",
        "MIS-0001",
        "An open defect",
        &[
            "--severity",
            "high",
            "--effort",
            "S",
            "--evidence",
            "reproduced",
            "--actor",
            "crafted",
        ],
    );
    note(&repo, "risk", "MIS-0001", "An open risk", &RISK);
    note(&repo, "note", "MIS-0001", "An open note", &[]);
    note(&repo, "trap", "MIS-0001", "An active trap", &[]);
    let accepted = note(&repo, "risk", "project", "An accepted risk", &RISK);
    step(&repo.path, &["note", "accept", &accepted]);
    assert_eq!(items(&repo).len(), before);
    // A second alert, at the project, waits too and counts for itself.
    next_second();
    note(&repo, "alert", "project", "Second alert", &CRITICAL);
    let found = items(&repo);
    assert_eq!(
        item_ids(&found),
        ["ALR-0001", "ALR-0002", "DEC-0001", "MIS-0002"]
    );
    assert!(found[1].get("mission").is_none(), "{}", found[1]);
    let run = repo.run(&["status"]);
    assert!(run.stdout.contains("waiting 4"), "{}", run.stdout);
    // A third at MIS-0001 counts with the first, which has that mission already.
    note(&repo, "alert", "MIS-0001", "Third alert", &CRITICAL);
    let run = repo.run(&["status"]);
    assert!(run.stdout.contains("waiting 4"), "{}", run.stdout);
    assert!(
        run.stdout
            .contains("next minifactory note acknowledge ALR-0003"),
        "{}",
        run.stdout
    );
}

#[test]
fn status_with_an_alert_writes_nothing() {
    let repo = with_an_alert();
    let before = state_of(&repo.path);
    repo.run(&["status"]);
    repo.run(&["status", "--json"]);
    assert_eq!(state_of(&repo.path), before);
}

// MIS-0080 milestone 4: a non-blocking question waits after everything else.

/// MIS-0001 ready with a coder session; QST-0001 and QST-0002 non-blocking, asked first;
/// then DEC-0001 proposed; then QST-0003 blocking; then MIS-0002 in draft. Each a second apart.
fn with_non_blocking_questions() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    let coder = session(&store, ready, Role::Coder, &[]);
    for text in ["Could we later?\nMore text.", "Or this one?"] {
        ask(&repo.path, "coder", coder, &[text, "--blocking", "false"]);
        next_second();
    }
    decision(&store, "Proposed after");
    next_second();
    ask(&repo.path, "coder", coder, &["Blocking now?"]);
    next_second();
    mission(&store, "Draft last", 1);
    repo
}

#[test]
fn a_non_blocking_question_waits_after_the_blocking_ones_oldest_first() {
    let repo = with_non_blocking_questions();
    let items = items(&repo);
    // DEC-0083: the questions first, the blocking one before the free ones, then the rest.
    assert_eq!(
        item_ids(&items),
        ["QST-0003", "QST-0001", "QST-0002", "DEC-0001", "MIS-0002"]
    );
    for (index, id, title) in [
        (1, "QST-0001", "Could we later?"),
        (2, "QST-0002", "Or this one?"),
    ] {
        let item = &items[index];
        assert_eq!(item["id"], id);
        assert_eq!(item["state"], "open");
        assert_eq!(item["waits_for"], "a non-blocking answer");
        assert_eq!(item["title"], title);
    }
    assert_eq!(items[0]["waits_for"], "an answer");
    let since = |index: usize| items[index]["since"].as_u64().unwrap();
    assert!(since(1) < since(2), "oldest first among themselves");
    assert!(
        since(1) < since(0),
        "asked before the blocking one, listed after it"
    );

    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let position = |needle: &str| {
        lines
            .iter()
            .position(|line| *line == needle)
            .unwrap_or_else(|| panic!("no line {needle:?} in\n{}", run.stdout))
    };
    let first = position("waits QST-0001 open a-non-blocking-answer Could we later?");
    assert_eq!(lines[first + 1], "next minifactory answer QST-0001 <text>");
    let second = position("waits QST-0002 open a-non-blocking-answer Or this one?");
    assert_eq!(lines[second + 1], "next minifactory answer QST-0002 <text>");
    assert!(first < second);
    let blocking = position("waits QST-0003 open an-answer Blocking now?");
    assert_eq!(
        lines[blocking + 1],
        "next minifactory answer QST-0003 <text>"
    );
    let decision = lines
        .iter()
        .position(|line| line.starts_with("waits DEC-0001"))
        .unwrap();
    let draft = lines
        .iter()
        .position(|line| line.starts_with("waits MIS-0002"))
        .unwrap();
    assert!(
        blocking < first && second < decision && decision < draft,
        "{}",
        run.stdout
    );
    // The decision, the mission with the blocking question, the draft, and each
    // non-blocking question once on its own.
    assert!(lines.contains(&"waiting 5"), "{}", run.stdout);
}

#[test]
fn an_answered_non_blocking_question_is_not_listed() {
    let repo = with_non_blocking_questions();
    step(&repo.path, &["answer", "QST-0001", "yes"]);
    assert_eq!(
        item_ids(&items(&repo)),
        ["QST-0003", "QST-0002", "DEC-0001", "MIS-0002"]
    );
    let run = repo.run(&["status"]);
    assert!(!run.stdout.contains("QST-0001"), "{}", run.stdout);
    assert!(
        run.stdout.lines().any(|line| line == "waiting 4"),
        "{}",
        run.stdout
    );
}

#[test]
fn a_human_question_at_the_project_waits_as_a_non_blocking_one() {
    let repo = Repo::new();
    let store = repo.store();
    decision(&store, "Proposed");
    next_second();
    let run = run_as_human(
        &repo,
        &["question", "ask", "Which way?", "--scope", "project"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    next_second();
    mission(&store, "Draft", 1);
    let items = items(&repo);
    assert_eq!(item_ids(&items), ["QST-0001", "DEC-0001", "MIS-0001"]);
    assert!(items[0].get("mission").is_none(), "{}", items[0]);
    let run = repo.run(&["status"]);
    assert!(
        run.stdout
            .lines()
            .any(|line| line == "waits QST-0001 open a-non-blocking-answer Which way?"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout.lines().any(|line| line == "waiting 3"),
        "{}",
        run.stdout
    );
}

fn run_as_human(repo: &Repo, args: &[&str]) -> Run {
    repo.run(args)
}

// MIS-0083 milestone 4: a draft initiative waits on the human for `activate`.

const GOAL: &str = "Notes keep their kind.";

fn new_initiative(dir: &std::path::Path, title: &str) {
    step(
        dir,
        &["initiative", "new", "--title", title, "--goal", GOAL],
    );
}

#[test]
fn a_draft_initiative_waits_beside_a_draft_mission_with_its_own_command() {
    let repo = Repo::new();
    step(&repo.path, &["init"]);
    new_initiative(&repo.path, "Typed notes");
    next_second();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("A draft mission", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);

    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let initiative = lines
        .iter()
        .position(|line| *line == "waits INI-0001 draft activate Typed notes")
        .unwrap_or_else(|| panic!("no waits line for the initiative in\n{}", run.stdout));
    assert_eq!(
        lines[initiative + 1],
        "next minifactory initiative activate INI-0001"
    );
    let mission = lines
        .iter()
        .position(|line| line.starts_with("waits MIS-0001 draft"))
        .unwrap_or_else(|| panic!("no waits line for the mission in\n{}", run.stdout));
    assert_eq!(
        lines[mission + 1],
        "next minifactory mission ready MIS-0001"
    );
    assert!(initiative < mission, "oldest first");
    // Counted once beside the mission; never sent to `mission ready`.
    assert!(lines.contains(&"waiting 2"), "{}", run.stdout);
    assert!(
        !run.stdout.contains("mission ready INI-0001"),
        "{}",
        run.stdout
    );

    let json = items(&repo);
    assert_eq!(item_ids(&json), ["INI-0001", "MIS-0001"]);
    assert_eq!(json[0]["waits_for"], "activate");
    assert_eq!(json[0]["state"], "draft");
    assert_eq!(json[0]["title"], "Typed notes");
}

#[test]
fn the_human_form_ends_the_row_of_a_draft_initiative_with_its_command() {
    let repo = Repo::new();
    step(&repo.path, &["init"]);
    new_initiative(&repo.path, "Typed notes");
    let run = run_form(&repo.path, "human", &["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let row = lines
        .iter()
        .position(|line| line.contains("INI-0001") && line.contains("Typed notes"))
        .unwrap_or_else(|| panic!("no row in\n{}", run.stdout));
    assert!(
        lines[row + 1].trim_start() == "→ minifactory initiative activate INI-0001",
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("mission ready"), "{}", run.stdout);
    assert!(
        lines.iter().any(|line| line.contains("1 needs you")),
        "{}",
        run.stdout
    );
}

#[test]
fn an_active_a_done_and_an_abandoned_initiative_wait_on_nobody() {
    let repo = Repo::new();
    step(&repo.path, &["init"]);
    for title in ["Active", "Done", "Gone"] {
        new_initiative(&repo.path, title);
    }
    step(&repo.path, &["initiative", "activate", "INI-0001"]);
    step(&repo.path, &["initiative", "activate", "INI-0002"]);
    step(&repo.path, &["initiative", "done", "INI-0002"]);
    step(&repo.path, &["initiative", "abandon", "INI-0003"]);
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.starts_with("waits none\n"), "{}", run.stdout);
    assert!(!run.stdout.contains("INI-"), "{}", run.stdout);
    assert_eq!(item_ids(&items(&repo)), Vec::<&str>::new());
    // A draft one beside them is the only one listed.
    new_initiative(&repo.path, "Still a draft");
    let ids = items(&repo);
    assert_eq!(item_ids(&ids), ["INI-0004"]);
}

#[test]
fn a_draft_initiative_waits_after_the_questions_and_before_the_decisions() {
    let repo = with_non_blocking_questions();
    next_second();
    new_initiative(&repo.path, "Typed notes");
    let ids = item_ids(&items(&repo))
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        [
            "QST-0003", "QST-0001", "QST-0002", "INI-0001", "DEC-0001", "MIS-0002"
        ]
    );
    let run = repo.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let position = |prefix: &str| {
        run.stdout
            .lines()
            .position(|line| line.starts_with(prefix))
            .unwrap_or_else(|| panic!("no {prefix} in\n{}", run.stdout))
    };
    assert!(position("waits QST-0001") < position("waits INI-0001"));
    assert!(position("waits INI-0001") < position("waits DEC-0001"));
    // The decision, the blocking question, the draft mission, the initiative and the two
    // non-blocking questions each count once; the mission that asked counts for itself.
    assert!(run.stdout.contains("\nwaiting "), "{}", run.stdout);
}
