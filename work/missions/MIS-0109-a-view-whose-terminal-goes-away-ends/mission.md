+++
id = "MIS-0109"
title = "View: a view whose terminal goes away ends at once instead of spinning (NB-0302)"
status = "draft"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0027", "DEC-0060", "DEC-0067"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0027-the-terminal-view.md",
  "work/notebook/NB-0302-view-without-sighup-when-its-terminal-goes-away.md",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
]
drives = []
+++

## Objective

When the terminal of `minifactory view` (or `view --all`) goes away without the process receiving SIGHUP, for example by `tmux kill-session`, the view keeps running: its key loop (`Keys` in `view.rs`) reads zero bytes from the terminal in a loop. On 2026-12-02 four such views ran for two hours at about 75 % of a CPU each and ignored SIGTERM; ten of them, earlier, raised the load average to 14. After this mission, a view whose terminal reads end-of-file, or reports a hang-up, exits within one second with code 129, as it does today on SIGHUP, and leaves no process behind. SIGTERM and SIGHUP on a live terminal already end the view (`term_ends_the_view_with_143`, `hup_ends_the_view_with_129` in `view.rs`'s signal tests, exist); this mission makes SIGTERM end a view whose terminal is gone too, which the four views of 2026-12-02 did not.

## Scope

**Out of scope.** The redraw cadence and the spinner (MIS-0105). The detail of what a view prints on a live terminal when it quits normally: unchanged.

**Accepted risks.** On a platform where the end of the terminal cannot be told from an idle terminal, the view keeps today's behaviour: accepted, Linux and macOS are the platforms of the tests.

**Review focus.** `view` and `view --all` both end: milestone 2. A live terminal with no key pressed for a minute does not end the view: milestone 1.

## Milestones

1. **The key loop tells a dead terminal from an idle one, tests first.** A read of end-of-file, or a hang-up reported by the terminal, ends the loop with a hang-up result; a poll that times out with no input keeps the loop running as today.
2. **The view ends with code 129 when its terminal goes away.** End-to-end tests on a pseudo-terminal: closing the controller side ends `view` and `view --all` within one second with code 129; a pseudo-terminal left open with no input keeps the view running for at least 3 s. The coder first reproduces the SIGTERM case of Objective (a TERM to a view whose controller side is closed) and says in the report why TERM was not acted on; once the view ends by itself on a closed terminal, that case is covered by the first test.

## Checklist

- [ ] Closing the controller side of the pseudo-terminal of a running `minifactory view` ends it within 1 s with exit code 129, shown by an end-to-end test in `tests/cli/view.rs`.
- [ ] The same for `minifactory view --all`, shown by an end-to-end test.
- [ ] Preserved behaviour: the signal tests of `view.rs` (`term_ends_the_view_with_143`, `hup_ends_the_view_with_129` and the others of that module) pass with their assertions unchanged.
- [ ] A running `minifactory view` whose pseudo-terminal stays open with no input is still running after 3 s, shown by an end-to-end test.
- [ ] Preserved behaviour: the existing tests of `tests/cli/view.rs` (Ctrl-C asks before quitting, `q` quits) pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- `tests/cli/view.rs` already opens a pseudo-terminal with `rustix::pty` (exists, reuse its `pty` module).
- NB-0302's observation: `read(0, "", 1024) = 0` in a loop. Whether crossterm reports it as an error, an event or nothing is for you to establish first; say what you found in the report.
- Every new test stops its child with `kill -9` in its cleanup if the child is still running, so a failing test leaves no process.
