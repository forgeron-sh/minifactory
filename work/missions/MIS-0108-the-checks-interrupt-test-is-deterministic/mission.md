+++
id = "MIS-0108"
title = "CLI tests: the test of an interrupt just after a check ends gives the same answer under load (NB-0304)"
status = "ready"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0026", "DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md",
  "work/notebook/NB-0304-a-sigint-timing-test-of-checks-fails-as-another-user.md",
  "work/spikes/2026-12-02/SPK-MIS-0108.md",
  "crates/minifactory-cli/tests/cli/checks.rs",
]
touches = ["crates/minifactory-cli/tests/cli/checks.rs"]
drives = []
+++

## Objective

`checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` polls for the first check's end marker, then sends SIGINT by spawning `kill(1)`. Under load the fork and exec of `kill` take several milliseconds, enough for `checks` to start the second check first; the round then fails although DEC-0026 allows it (an interrupt starts nothing new, it does not undo what started before it). The spike of 2026-12-02 measured 1 failure in 20 runs alone under load and 1 in 5 runs of the `checks::` module under load. After this mission the test sends SIGINT from its own process, and a round where the second check had started before the signal was sent is skipped and counted apart; the spike's prototype gave 0 failures in 95 runs (idle, 4 and 8 busy loops, module, whole binary).

## Scope

**Out of scope.** Any change to `checks` or to the signal handling of the product. Other timing tests.

**Accepted risks.** None.

**Review focus.** The test still fails when the product starts a check after an INT: milestone 1.

## Milestones

1. **The INT is sent in-process, and rounds are judged by the order the test observed.** The test sends SIGINT with `rustix::process::kill_process` (rustix is already a dev-dependency) in place of spawning `kill`. The second check's script writes its start marker; the test records whether that marker existed before it sent the signal, skips such rounds and counts them apart. The others assert exit 130, `interrupted` on stdout, no second start after the INT and no later check, as today. The test fails if fewer than five rounds are counted, with a message that says how many. Skipped rounds are a safety net: the spike saw none.

## Checklist

- [ ] Under a load of four busy loops (one per core), the test passes 20 runs in a row alone, 5 runs of the `checks::` module and 3 runs of the whole `cli` binary, shown by the commands and their outputs in the report, next to the same series at the base commit with its failure count.
- [ ] The test fails when the product starts the next check after an INT: in a scratch copy not committed, the coder removes both guards of `checks` (the `stop()` check before a check starts and the `break` of `run_all` after an interrupted check), shows the test fail, and writes it in the report. Removing one guard alone is not enough to fail it (spike), and the report says which guards were removed.
- [ ] A run where fewer than five rounds are counted fails with a message naming the count, shown by a scratch run with the start marker forced present (then reverted).
- [ ] The test takes under 10 s alone, shown by its `finished in` time.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Busy loops: `for i in 1 2 3 4; do (while :; do :; done) & done`, killed after the series.
- Launch long runs in the foreground or with `setsid`, never `nohup` (it makes SIGHUP ignored and breaks other signal tests).
- The spike's prototype is commit `0bcea31` described in `work/spikes/2026-12-02/SPK-MIS-0108.md`.
- The notebook note is closed by the orchestrator, not by you.
