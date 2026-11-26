//! MIS-0038 milestone 2: `view` needs a terminal and refuses without one.

use crate::common::*;

/// The test's stdout is a pipe, as it is for any script: the view cannot take the screen.
#[test]
fn view_without_a_terminal_refuses_in_one_line_naming_the_commands_that_work() {
    let repo = Repo::new();
    for args in [&["view"][..], &["--json", "view"][..]] {
        let run = repo.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains("minifactory inbox"), "{line}");
        assert!(line.contains("minifactory list missions"), "{line}");
        assert!(
            !run.stdout.contains("\x1b["),
            "no escape sequence reaches a pipe: {:?}",
            run.stdout
        );
    }
}

#[test]
fn view_refuses_before_it_reads_the_store() {
    // Outside any repository the refusal is still the terminal's, not the store's.
    let repo = Repo::new();
    let run = run(&repo.outside(), &["view"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("minifactory inbox"), "{line}");
}
