+++
id = "MIS-0108"
title = "CLI tests: the test of an interrupt just after a check ends gives the same answer under load (NB-0304)"
status = "draft"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0026", "DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md",
  "work/notebook/NB-0304-a-sigint-timing-test-of-checks-fails-as-another-user.md",
  "crates/minifactory-cli/tests/cli/checks.rs",
]
touches = ["crates/minifactory-cli/tests/cli/checks.rs"]
drives = []
+++

## Objective

`checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` sends SIGINT when the first check has written its end marker, over several rounds, and fails a round where the second check had already started. Under load the INT arrives after the second check started, which DEC-0026 allows: an interrupt starts nothing new, it does not undo what started before it. On 2026-12-02 the test failed in every full run with three agents on the machine and passed alone. After this mission the test tells the two orders apart: a round where the second check started before the INT was sent is not counted, and a round where it started after the INT fails as today. The test fails if fewer than five rounds are counted.

## Scope

**Out of scope.** Any change to `checks` or to the signal handling of the product. Other timing tests.

**Accepted risks.** None.

**Review focus.** The test still fails when the product starts a check after an INT: milestone 1.

## Milestones

1. **Rounds are judged by the order the test observed.** The second check's script writes its start marker; the test records whether that marker existed before it sent the INT. Rounds where it did are skipped and counted apart; the others assert exit 130, `interrupted` on stdout, no second start after the INT and no later check, as today. The test runs enough rounds to count at least five, with a deadline of 20 s for the whole test.

## Checklist

- [ ] The test passes ten times in a row in the whole `cli` binary while `stress` or a parallel `cargo test` of another binary loads every core, shown by the commands and their output in the report.
- [ ] The test fails when the product starts the next check after an INT: the coder breaks the interrupt check of `checks` in a scratch copy (not committed), shows the failure, and writes it in the report.
- [ ] A run where fewer than five rounds are counted fails with a message that says so, shown by the test's code read by the reviewer and by a scratch run with the round count forced low.
- [ ] The test takes under 10 s alone, shown by `--report-time`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The failure seen on 2026-12-02 was always "the second check had already started" (reported by the coder of MIS-0095, 2 failures in 3 runs alone under load).
- If `stress` is not installed, load the cores with a parallel `cargo test -p minifactory-store` in another build folder, and say so.
- The notebook note is closed by the orchestrator, not by you.
