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
         queued 0\n"
    );
}

#[test]
fn status_in_the_plain_form_when_nothing_waits() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "plain", &["status"]);
    assert_eq!(run.stdout, "waits none\nrunning 0\nqueued 0\n");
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
         \n0 running · 0 queued\n"
    );
}

#[test]
fn status_in_the_human_form_when_nothing_waits() {
    let repo = Repo::new();
    let run = run_form(&repo.path, "human", &["status"]);
    assert_eq!(
        run.stdout,
        "✓ nothing waits on you\n\n0 running · 0 queued\n"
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
