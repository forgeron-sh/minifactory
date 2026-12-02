+++
id = "MIS-0109"
title = "View: a view whose terminal goes away ends at once with code 129 instead of spinning (NB-0302)"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0026", "DEC-0027", "DEC-0060"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0027-the-terminal-view.md",
  "work/notebook/NB-0302-view-without-sighup-when-its-terminal-goes-away.md",
  "work/spikes/2026-12-02/SPK-MIS-0109.md",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
]
touches = [
  "crates/minifactory-cli/Cargo.toml",
  "Cargo.lock",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/screen.rs",
  "crates/minifactory-cli/src/overview/screen_tests.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
]
drives = []
+++

## Objective

When the terminal of `minifactory view` or `view --all` goes away without the process receiving SIGHUP (a view started under a shell that outlives it, then `tmux kill-session`), the view spins: crossterm 0.29 loops inside `event::poll`/`event::read` on a read that returns end-of-file, reporting no error, event or timeout, so `Keys` never regains control and never reads the signal flag. The spike of 2026-12-02 measured such a view at 97 to 99 % of a CPU, alive after SIGTERM and SIGHUP; the CLI test suite itself left two views spinning after one run. After this mission, before calling crossterm, `Keys` polls the terminal with `poll(2)` and treats `POLLHUP`, `POLLERR` or `POLLNVAL` as a hang-up; the view then exits with code 129 without writing to the dead terminal. The spike's prototype ended both views 7 to 11 ms after the terminal went away, at no CPU.

## Scope

**Out of scope.** The redraw cadence and the spinner (MIS-0105). What a view prints on a live terminal when it quits normally: unchanged. macOS: the poll flags are the same, but the spike did not run there.

**Accepted risks.** A terminal that reports neither end-of-file nor a hang-up flag keeps today's behaviour: accepted, none was seen.

**Review focus.** `view` and `view --all` both end (they have separate loops: `view.rs` and `overview.rs`): milestone 2. A live terminal with no key pressed for 30 s keeps the view running: milestone 1. The exit is exactly 129, with no panic from the terminal's drop and no failed restore: milestone 2.

## Milestones

1. **The key loop tells a dead terminal from an idle one, tests first.** When standard input is a terminal, `Keys` polls it with `rustix::event::poll` before crossterm; `POLLHUP`, `POLLERR` or `POLLNVAL` gives a new hang-up result (`Next::Hangup`); a poll with no input keeps the loop running as today. `rustix` gains its `event` feature in `crates/minifactory-cli/Cargo.toml` (no new crate). Every exhaustive match on `Next`, in `view.rs`, `overview.rs`, `overview/screen.rs` and `overview/screen_tests.rs`, gives the hang-up its answer.
2. **Both views end with code 129 on a dead terminal.** On a hang-up the view and the overview end with exit code 129 without restoring or writing to the terminal and without the panic of the terminal's drop on a dead stream; a real SIGHUP keeps its own path and its tests. End-to-end tests on a pseudo-terminal: the pty harness of `tests/cli/view.rs` gains a way to close the controller side while keeping the child's side open (its drain thread must stop, since it holds a copy of the controller); closing it ends `view` and `view --all` within 1 s with code 129; a pty left open with no input keeps the view running for 3 s.

## Checklist

- [ ] Closing the controller side of the pseudo-terminal of a running `minifactory view`, the child's side kept open, ends it within 1 s with exit code 129, shown by an end-to-end test in `tests/cli/view.rs` that fails at the base commit.
- [ ] The same for `minifactory view --all`, shown by an end-to-end test that fails at the base commit.
- [ ] A running `minifactory view` whose pseudo-terminal stays open with no input is still running after 3 s, shown by an end-to-end test.
- [ ] By hand, as the spike did: a `minifactory view` started in tmux under `bash -c "<view>; sleep 60"` is gone within 1 s of `tmux kill-session`, for `view` and `view --all`, shown by `ps` before and after in the report.
- [ ] Preserved behaviour: the signal tests of `view.rs` (`term_ends_the_view_with_143`, `hup_ends_the_view_with_129` and the others of that module) and the existing tests of `tests/cli/view.rs` pass with their assertions unchanged.
- [ ] After a full run of the `cli` test binary, `ps` shows no `minifactory view` process left, shown in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The spike's prototype is commit `86ef9ff` on local branch `spike-0109-local`, described in `work/spikes/2026-12-02/SPK-MIS-0109.md`: a new `Next::Hangup` and `Exit::Hangup` (reusing the signal exit 129 broke the real-HUP test), and an ending that does not touch the dead terminal. Read it; the decisions of shape are yours.
- Without a special ending the spike saw exit 1 (failed result write and restore) or 101 (a panic in ratatui's `Terminal::drop`).
- Every new test kills its child with `kill -9` in its cleanup if the child still runs, so a failing test leaves no process.
- Launch long runs in the foreground or with `setsid`, never `nohup`.
