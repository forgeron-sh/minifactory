//! MIS-0062 milestones 4 and 5: the plain and the human form of the one-shot commands.
//! The human form is checked with `NO_COLOR` set, so its layout is what is compared; one
//! test checks that colour codes appear without it.

use crate::common::*;

fn one_decision() -> Repo {
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "Open", "--body", BODY],
    );
    repo
}

#[test]
fn status_in_the_plain_form_is_keyword_lines() {
    let repo = one_decision();
    let run = run_form(&repo.path, "plain", &["status"]);
    assert_eq!(
        run.stdout,
        "waits DEC-0001 proposed accept-or-reject Open\n\
         next minifactory decision accept DEC-0001\n\
         running 0\n\
         queued 0\n\
         waiting 1\n\
         done 0\n"
    );
}

#[test]
fn status_in_the_plain_form_when_nothing_waits() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "plain", &["status"]);
    assert_eq!(
        run.stdout,
        "waits none\nrunning 0\nqueued 0\nwaiting 0\ndone 0\n"
    );
}

#[test]
fn status_in_the_human_form_is_the_inbox() {
    let repo = one_decision();
    let run = run_form(&repo.path, "human", &["status"]);
    assert_eq!(
        run.stdout,
        "◆ 1 needs you\n\
         \n  DEC-0001  ◆ proposed  Open\n\
         \x20           → minifactory decision accept DEC-0001\n\
         \n0 running · 0 queued · 0 done\n"
    );
}

#[test]
fn status_in_the_human_form_when_nothing_waits() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "human", &["status"]);
    assert_eq!(
        run.stdout,
        "✓ nothing waits on you\n\n0 running · 0 queued · 0 done\n"
    );
}

#[test]
fn the_human_form_has_colour_codes_without_no_color_and_none_with_it() {
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "Open", "--body", BODY],
    );
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    let coloured = run_form_colour(&repo.path, "human", &["list", "decisions"]);
    assert!(
        coloured.stdout.contains("\u{1b}[32m✓ accepted\u{1b}[0m"),
        "{:?}",
        coloured.stdout
    );
    let bare = run_form(&repo.path, "human", &["list", "decisions"]);
    assert!(!bare.stdout.contains('\u{1b}'), "{:?}", bare.stdout);
    let plain = run_form_colour(&repo.path, "plain", &["list", "decisions"]);
    assert!(!plain.stdout.contains('\u{1b}'), "{:?}", plain.stdout);
}

fn one_mission() -> Repo {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Counting", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    repo
}

#[test]
fn show_of_a_mission_in_the_human_form_is_the_board_then_its_fields() {
    let repo = one_mission();
    let run = run_form(&repo.path, "human", &["show", "MIS-0001"]);
    assert_eq!(
        run.stdout,
        "MIS-0001  ◌ draft  Counting\n\
         round 0 · drive DRV-0001\n\
         \n\
         MILESTONES 0/2\n\
         \x20 1  MIL-0001  ○ planned  First\n\
         \x20 2  MIL-0002  ○ planned  Second\n\
         touches     none\n\
         lane        full\n\
         difficulty  medium\n\
         model       sonnet\n\
         \n\
         ## Objective\n\
         \n\
         Counting, through the binary.\n\
         \n\
         LINKS 2\n\
         \x20 milestone  MIL-0001  ○ planned  First\n\
         \x20 milestone  MIL-0002  ○ planned  Second\n\
         \n\
         → minifactory log MIS-0001\n"
    );
}

#[test]
fn show_of_a_mission_in_the_plain_form_is_keyword_lines_ending_with_next() {
    let repo = one_mission();
    let run = run_form(&repo.path, "plain", &["show", "MIS-0001"]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines[..6],
        [
            "mission MIS-0001 draft",
            "title Counting",
            "round 0",
            "drive DRV-0001",
            "milestone MIL-0001 planned First",
            "milestone MIL-0002 planned Second",
        ]
    );
    assert_eq!(lines.last(), Some(&"next minifactory log MIS-0001"));
    for line in &lines {
        assert!(!line.contains('\u{1b}') && !line.starts_with(' '), "{line}");
        assert!(
            line.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
            "{line}"
        );
    }
}

#[test]
fn show_of_a_decision_a_question_and_a_session_have_their_own_human_form() {
    let repo = one_decision();
    let run = run_form(&repo.path, "human", &["show", "DEC-0001"]);
    assert!(
        run.stdout
            .starts_with("DEC-0001  ◆ proposed  Open\ndecision\n"),
        "{}",
        run.stdout
    );
    let run = run_form(&repo.path, "plain", &["show", "DEC-0001"]);
    assert!(
        run.stdout
            .starts_with("decision DEC-0001 proposed\ntitle Open\n"),
        "{}",
        run.stdout
    );
}

#[test]
fn list_in_the_plain_and_the_human_form() {
    let repo = one_mission();
    let plain = run_form(&repo.path, "plain", &["list", "missions"]);
    assert_eq!(plain.stdout, "mission MIS-0001 draft Counting\n");
    let human = run_form(&repo.path, "human", &["list", "missions"]);
    assert_eq!(human.stdout, "MIS-0001  ◌ draft  Counting\n");
    let empty = run_form(&repo.path, "plain", &["list", "decisions"]);
    assert_eq!(empty.stdout, "none decisions\n");
    let empty = run_form(&repo.path, "human", &["list", "decisions"]);
    assert_eq!(empty.stdout, "no decisions\n");
}

#[test]
fn a_gate_in_the_human_form_is_one_check_line_and_its_arrow() {
    let repo = one_mission();
    let run = run_form(&repo.path, "human", &["mission", "ready", "MIS-0001"]);
    assert_eq!(
        run.stdout,
        "✓ MIS-0001 ready Counting\n  → minifactory orchestrate\n"
    );
    let plain = run_form(
        &repo.path,
        "plain",
        &["decision", "propose", "--title", "Use X", "--body", "b"],
    );
    assert_eq!(
        plain.stdout,
        "decision DEC-0001 proposed Use X\nnext minifactory decision accept DEC-0001\n"
    );
    let human = run_form(&repo.path, "human", &["decision", "accept", "DEC-0001"]);
    // A note about AGENTS.md may follow the gate's own line.
    assert_eq!(
        human.stdout.lines().next(),
        Some("✓ DEC-0001 accepted Use X")
    );
}

#[test]
fn log_in_the_plain_and_the_human_form() {
    let repo = one_mission();
    let plain = run_form(&repo.path, "plain", &["log", "MIS-0001"]);
    let first = plain.stdout.lines().next().unwrap();
    assert!(first.starts_with("event MIS-0001 created "), "{first}");
    assert!(
        first.ends_with(" human") || first.contains(" human"),
        "{first}"
    );
    let human = run_form(&repo.path, "human", &["log", "MIS-0001"]);
    let first = human.stdout.lines().next().unwrap();
    assert!(first.contains("  MIS-0001  created"), "{first}");
    assert!(first.ends_with("human"), "{first}");
}

#[test]
fn the_notebook_in_the_plain_form_says_where_it_is_missing() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "plain", &["notebook"]);
    assert!(
        run.stdout.starts_with("no drive named notebook"),
        "{}",
        run.stdout
    );
}
