//! MIS-0184: `minifactory ticket` lists, shows, writes and triages tickets (DEC-0065), and
//! `mission new --closes` writes a mission that closes one: the ticket follows the mission
//! from planned to done, never by hand.

use minifactory_model::note::Priority;
use minifactory_model::{Advice, EntityId, MissionId, Role, Ticket};

use crate::common::*;
use crate::questions::{session, with};

const BUG: [&str; 8] = [
    "--severity",
    "high",
    "--effort",
    "S",
    "--evidence",
    "reproduced",
    "--actor",
    "crafted",
];

fn written(repo: &Repo, role: Option<&str>, session: Option<&str>, title: &str) -> Run {
    let mut args = vec![
        "ticket", "new", "bug", "--title", title, "--scope", "project",
    ];
    args.extend_from_slice(&BUG);
    with(&repo.path, role, session, &args)
}

/// An id of the line a write printed: `<word> <ID> <status> ...`.
fn id_of(run: &Run) -> String {
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

fn status_of(repo: &Repo, id: &str) -> String {
    let EntityId::Ticket(id) = id.parse::<EntityId>().unwrap() else {
        panic!("{id} is no ticket");
    };
    repo.store()
        .read::<Ticket>(id)
        .unwrap()
        .unwrap()
        .snapshot
        .status
        .to_string()
}

/// A bug the reviewer's session of MIS-0001 wrote, waiting in triage.
fn in_triage(repo: &Repo) -> String {
    let store = repo.store();
    let reviewer = session(&store, MissionId::new(1), Role::Reviewer, &[]);
    id_of(&written(
        repo,
        Some("reviewer"),
        Some(&reviewer.to_string()),
        "A defect",
    ))
}

fn with_a_mission() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "First", 1);
    repo
}

#[test]
fn ticket_new_writes_in_the_backlog_for_the_human_and_in_triage_for_an_agent() {
    let repo = with_a_mission();
    let human = written(&repo, None, None, "By hand");
    assert!(
        human.stdout.contains("DEF-0001 backlog"),
        "{}",
        human.stdout
    );
    let id = in_triage(&repo);
    assert_eq!(id, "DEF-0002");
    assert_eq!(status_of(&repo, &id), "triage");
    assert_eq!(status_of(&repo, "DEF-0001"), "backlog");
}

#[test]
fn ticket_new_takes_the_six_types_by_their_names_and_refuses_a_note() {
    let repo = with_a_mission();
    for (kind, props, prefix) in [
        ("bug", &BUG[..], "DEF"),
        (
            "incident",
            &["--level", "warning", "--link", "MIS-0001"][..],
            "ALR",
        ),
        (
            "risk",
            &["--severity", "low", "--actor", "crafted"][..],
            "RSK",
        ),
        ("debt", &["--effort", "M"][..], "DBT"),
        ("task", &["--effort", "XS"][..], "TSK"),
        ("request", &[][..], "REQ"),
    ] {
        let mut args = vec![
            "ticket", "new", kind, "--title", "One", "--scope", "project",
        ];
        args.extend_from_slice(props);
        let run = run(&repo.path, &args);
        assert!(id_of(&run).starts_with(prefix), "{kind}: {}", run.stdout);
    }
    let run = run(
        &repo.path,
        &[
            "ticket", "new", "note", "--title", "One", "--scope", "project",
        ],
    );
    run.assert_usage_error();
}

#[test]
fn accept_moves_a_ticket_out_of_triage_for_the_human_only() {
    let repo = with_a_mission();
    let id = in_triage(&repo);
    for role in ["author", "coder", "reviewer", "fixer"] {
        let run = with(&repo.path, Some(role), None, &["ticket", "accept", &id]);
        run.assert_one_line_refusal();
        assert_eq!(status_of(&repo, &id), "triage", "{role}");
    }
    let run = repo.run(&["ticket", "accept", &id]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains(&format!("{id} backlog")),
        "{}",
        run.stdout
    );
    assert_eq!(status_of(&repo, &id), "backlog");
    let again = repo.run(&["ticket", "accept", &id]);
    again.assert_one_line_error();
}

#[test]
fn the_triage_accepts_only_under_a_policy_that_lets_it() {
    let repo = with_a_mission();
    let id = in_triage(&repo);
    let refused = with(&repo.path, Some("triage"), None, &["ticket", "accept", &id]);
    assert_eq!(refused.code, 1, "{}{}", refused.stdout, refused.stderr);
    assert!(
        refused.stderr.contains("triage-ticket"),
        "{}",
        refused.stderr
    );
    assert_eq!(status_of(&repo, &id), "triage");

    step(
        &repo.path,
        &["settings", "set", "gate.triage-ticket", "auto"],
    );
    let run = with(&repo.path, Some("triage"), None, &["ticket", "accept", &id]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(status_of(&repo, &id), "backlog");

    // The coder is no triage, whatever the policy says.
    let other = in_triage(&repo);
    with(
        &repo.path,
        Some("coder"),
        None,
        &["ticket", "accept", &other],
    )
    .assert_one_line_refusal();
    assert_eq!(status_of(&repo, &other), "triage");
}

#[test]
fn wontdo_keeps_its_reason_and_is_the_humans_gate() {
    let repo = with_a_mission();
    let id = in_triage(&repo);
    with(
        &repo.path,
        Some("coder"),
        None,
        &["ticket", "wontdo", &id, "duplicate"],
    )
    .assert_one_line_refusal();
    let blank = repo.run(&["ticket", "wontdo", &id, "  "]);
    blank.assert_one_line_error();
    let run = repo.run(&["ticket", "wontdo", &id, "duplicate of DEF-0009"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(status_of(&repo, &id), "wont_do");
    let shown = repo.run(&["ticket", "show", &id, "--json"]).json();
    assert_eq!(
        shown["snapshot"]["dismissal"]["reason"],
        "duplicate of DEF-0009"
    );
}

#[test]
fn list_shows_tickets_only_and_filters_by_status_and_type() {
    let repo = with_a_mission();
    written(&repo, None, None, "A ready bug");
    let waiting = in_triage(&repo);
    step(
        &repo.path,
        &[
            "ticket", "new", "debt", "--title", "A debt", "--scope", "project", "--effort", "M",
        ],
    );
    step(
        &repo.path,
        &[
            "note", "write", "trap", "--title", "A trap", "--scope", "project",
        ],
    );
    let all = repo.run(&["ticket", "list"]);
    assert_eq!(all.code, 0, "{}", all.stderr);
    assert!(all.stdout.contains("DEF-0001") && all.stdout.contains("DBT-0001"));
    assert!(all.stdout.contains(&waiting));
    assert!(!all.stdout.contains("TRP-"), "{}", all.stdout);
    let triage = repo.run(&["ticket", "list", "--status", "triage"]);
    let lines: Vec<&str> = triage.stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{}", triage.stdout);
    assert!(lines[0].contains(&waiting));
    let debts = repo.run(&["ticket", "list", "--type", "debt"]);
    assert_eq!(debts.stdout.lines().count(), 1, "{}", debts.stdout);
    let shown = repo.run(&["ticket", "show", "DBT-0001"]);
    assert_eq!(shown.stdout, repo.run(&["show", "DBT-0001"]).stdout);
    let note = repo.run(&["ticket", "show", "TRP-0001"]);
    note.assert_one_line_error();
}

fn plan_closing(repo: &Repo, ids: &[&str]) -> String {
    let closes: Vec<String> = ids.iter().map(|id| format!("{id:?}")).collect();
    let text = plan_text("Fix it", &[]);
    let (head, tail) = text.split_once("\n[[milestones]]").unwrap();
    let text = format!(
        "{head}closes = [{}]\n\n[[milestones]]{tail}",
        closes.join(", ")
    );
    plan_file(repo.path.parent().unwrap(), "closing", &text)
}

#[test]
fn a_mission_that_closes_a_ticket_moves_it_and_a_given_up_one_gives_it_back() {
    let repo = Repo::new();
    written(&repo, None, None, "By hand");
    let created = repo.run(&[
        "mission",
        "new",
        "--from",
        &plan_file(
            repo.path.parent().unwrap(),
            "plain",
            &plan_text("Fix it", &[]),
        ),
        "--closes",
        "DEF-0001",
    ]);
    assert_eq!(created.code, 0, "{}{}", created.stdout, created.stderr);
    assert_eq!(status_of(&repo, "DEF-0001"), "planned");
    let mission = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(mission["snapshot"]["mission"]["closes"][0], "DEF-0001");
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    assert_eq!(status_of(&repo, "DEF-0001"), "planned");
    step(&repo.path, &["mission", "abandon", "MIS-0001"]);
    assert_eq!(status_of(&repo, "DEF-0001"), "backlog");
}

#[test]
fn the_plan_file_may_name_the_tickets_it_closes_too() {
    let repo = Repo::new();
    written(&repo, None, None, "By hand");
    let plan = plan_closing(&repo, &["DEF-0001"]);
    step(&repo.path, &["mission", "new", "--from", &plan]);
    assert_eq!(status_of(&repo, "DEF-0001"), "planned");
}

#[test]
fn a_mission_cannot_close_what_does_not_exist_or_is_not_a_ticket() {
    let repo = with_a_mission();
    let plan = plan_file(
        repo.path.parent().unwrap(),
        "plain",
        &plan_text("Fix it", &[]),
    );
    for closes in ["DEF-0042", "MIS-0001", "TKT-0001", "nonsense"] {
        let before = state_of(&repo.path);
        let run = repo.run(&["mission", "new", "--from", &plan, "--closes", closes]);
        assert_ne!(run.code, 0, "{closes}: {}", run.stdout);
        assert_eq!(state_of(&repo.path), before, "{closes} wrote something");
    }
}

#[test]
fn a_ticket_a_mission_plans_cannot_be_dismissed_by_hand() {
    let repo = Repo::new();
    written(&repo, None, None, "By hand");
    let plan = plan_file(
        repo.path.parent().unwrap(),
        "plain",
        &plan_text("Fix it", &[]),
    );
    step(
        &repo.path,
        &["mission", "new", "--from", &plan, "--closes", "DEF-0001"],
    );
    step(&repo.path, &["mission", "ready", "MIS-0001"]);
    let run = repo.run(&["ticket", "wontdo", "DEF-0001", "later"]);
    run.assert_one_line_error();
}

#[test]
fn recommend_is_the_triage_agents_alone_and_writes_the_advice_on_the_ticket() {
    let repo = with_a_mission();
    let id = in_triage(&repo);
    let ticket = |repo: &Repo| {
        let EntityId::Ticket(tid) = id.parse::<EntityId>().unwrap() else {
            panic!("no ticket");
        };
        repo.store().read::<Ticket>(tid).unwrap().unwrap().snapshot
    };
    for role in ["coder", "author", "reviewer", "fixer"] {
        let run = with(
            &repo.path,
            Some(role),
            None,
            &["ticket", "recommend", &id, "accept", "--priority", "high"],
        );
        run.assert_one_line_refusal();
        assert!(ticket(&repo).recommendation.is_none(), "{role}");
    }
    let run = with(
        &repo.path,
        Some("triage"),
        None,
        &["ticket", "recommend", &id, "accept", "--priority", "high"],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(run.stdout.contains(&id), "{}", run.stdout);
    let recommendation = ticket(&repo).recommendation.expect("a recommendation");
    assert_eq!(recommendation.by, Role::Triage);
    assert_eq!(
        recommendation.advice,
        Advice::Accept {
            priority: Priority::High
        }
    );
    // It moves nothing: the gate does, once the policy lets it.
    assert_eq!(status_of(&repo, &id), "triage");

    let run = with(
        &repo.path,
        Some("triage"),
        None,
        &[
            "ticket",
            "recommend",
            &id,
            "wontdo",
            "--reason",
            "settled by DEC-0065",
        ],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(
        ticket(&repo).recommendation.unwrap().advice,
        Advice::WontDo {
            reason: "settled by DEC-0065".to_owned()
        }
    );
}

#[test]
fn recommend_duplicate_names_another_ticket_and_refuses_the_ticket_itself() {
    let repo = with_a_mission();
    let first = in_triage(&repo);
    let second = in_triage(&repo);
    let own = with(
        &repo.path,
        Some("triage"),
        None,
        &["ticket", "recommend", &first, "duplicate", &first],
    );
    own.assert_one_line_error();
    let run = with(
        &repo.path,
        Some("triage"),
        None,
        &["ticket", "recommend", &second, "duplicate", &first],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let bad = with(
        &repo.path,
        Some("triage"),
        None,
        &[
            "ticket",
            "recommend",
            &second,
            "accept",
            "--priority",
            "soon",
        ],
    );
    bad.assert_one_line_error();
}

/// A ticket in triage the triage agent recommended `accept --priority high` on.
fn recommended(repo: &Repo) -> String {
    let id = in_triage(repo);
    let run = with(
        &repo.path,
        Some("triage"),
        None,
        &["ticket", "recommend", &id, "accept", "--priority", "high"],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    id
}

fn snapshot_of(repo: &Repo, id: &str) -> minifactory_model::Ticket {
    let EntityId::Ticket(tid) = id.parse::<EntityId>().unwrap() else {
        panic!("{id} is no ticket");
    };
    repo.store().read::<Ticket>(tid).unwrap().unwrap().snapshot
}

#[test]
fn refuse_is_the_humans_and_clears_the_recommendation_for_good() {
    let repo = with_a_mission();
    let id = recommended(&repo);
    for role in ["triage", "coder", "author"] {
        with(&repo.path, Some(role), None, &["ticket", "refuse", &id]).assert_one_line_refusal();
        assert!(snapshot_of(&repo, &id).recommendation.is_some(), "{role}");
    }
    let run = repo.run(&["ticket", "refuse", &id]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let ticket = snapshot_of(&repo, &id);
    assert!(ticket.recommendation.is_none());
    assert_eq!(status_of(&repo, &id), "triage");
    assert_eq!(
        ticket.refused,
        [Advice::Accept {
            priority: Priority::High
        }]
    );
    // The same advice is not made again; another is.
    let again = with(
        &repo.path,
        Some("triage"),
        None,
        &["ticket", "recommend", &id, "accept", "--priority", "high"],
    );
    again.assert_one_line_error();
    let other = with(
        &repo.path,
        Some("triage"),
        None,
        &[
            "ticket",
            "recommend",
            &id,
            "wontdo",
            "--reason",
            "out of scope",
        ],
    );
    assert_eq!(other.code, 0, "{}{}", other.stdout, other.stderr);
    // Nothing to refuse where there is no recommendation.
    let bare = in_triage(&repo);
    repo.run(&["ticket", "refuse", &bare])
        .assert_one_line_error();
}

#[test]
fn duplicate_is_the_humans_gate_and_links_the_other_ticket() {
    let repo = with_a_mission();
    let first = in_triage(&repo);
    let second = in_triage(&repo);
    with(
        &repo.path,
        Some("coder"),
        None,
        &["ticket", "duplicate", &second, &first],
    )
    .assert_one_line_refusal();
    let run = repo.run(&["ticket", "duplicate", &second, &first]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(status_of(&repo, &second), "won't do");
    assert_eq!(
        snapshot_of(&repo, &second)
            .duplicate_of
            .map(|id| id.to_string()),
        Some(first)
    );
}
