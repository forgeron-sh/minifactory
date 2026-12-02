# MIS-0109 report

Done. Commits: 93e9e8e (tests), 98c423b (code), then notes and this report.

## What changed

`Keys::next` (`view.rs`) now polls standard input with `rustix::event::poll` before every crossterm call when stdin is a terminal. `POLLHUP`, `POLLERR` or `POLLNVAL` gives the new `Next::Hangup`; both loops (`event_loop`, `overview_loop`, and the project opened from the overview) return the new `Exit::Hangup`. `end_if_gone` then forgets the terminal and exits 129, so nothing is written to the dead terminal and ratatui's drop never runs. `rustix` gained the `event` feature (no new crate). A real SIGHUP keeps `Exit::Signal(129)`: the signal check comes first in the loops.

Rulings. `Exit::Hangup` exists beside `Exit::Signal(129)` because reusing the signal exit broke the real-HUP test (spike). `end_if_gone` calls `process::exit` from inside the screen scope, because the scope's restore of a dead terminal would turn the exit into 1; this is the spike's shape, measured. Without a terminal on stdin crossterm reads /dev/tty, so stdin says nothing and that path keeps `event::poll(slice)`. If wrong: a terminal that is a tty on stdin but whose answer differs from /dev/tty would not be seen, which is the accepted risk of the mission.

## Checklist, with proof

1. `view`, controller closed, slave kept: `closing_the_controller_ends_the_view_with_129_within_1s` in `tests/cli/view.rs`. At 93e9e8e it fails (`left: None, right: Some(129)`: the view had to be killed after 5 s); at 98c423b it passes.
2. Same for `view --all`: `closing_the_controller_ends_view_all_with_129_within_1s`, same failure before, pass after.
3. Idle open terminal: `an_open_idle_terminal_keeps_the_view_running` (3 s, still running). It passes at the base too: it guards preserved behaviour, not a fix.
4. By hand in tmux (private socket), `bash -c "<view>; sleep 60"`, then `tmux kill-session`: `view` pid 8826 and `view --all` pid 10328 were running (0.0 % CPU) before; the `ps` listing for `minifactory view` was empty 1 s after the kill, for both.
5. Preserved: the signal tests (`view::signal_tests`) and the existing tests of `tests/cli/view.rs` pass unchanged; the cli `view::` module passed 30 of 30 and the bin `view::` and `overview::` filters 242 of 242. I changed no existing assertion; the only edits to existing tests are an added match arm in `clone_key` (`screen_tests.rs`) and the new pty tests.
6. After a full run of the cli binary, `ps` shows 0 `minifactory view` processes; 0 before it too. The mission says the base suite left two: I did not see that, because I never ran the base suite whole.
7. `cargo fmt`, clippy with `-D warnings`, and `cargo test --workspace --no-fail-fast` all passed on 98c423b: see `notes/checks.md`.

New unit tests: `a_hangup_ends_the_loop_with_its_own_exit_and_reads_no_more_keys`, `the_poll_flags_that_mean_a_dead_terminal` (`view/signal_tests.rs`), `a_hangup_ends_the_overview_and_a_project_opened_from_it` (`overview/screen_tests.rs`). The tests commit declared `Next::Hangup`, `Exit::Hangup` and an empty `is_gone` so it compiles alone; the three failed there for the reason their requirement gives.

## Notes for the reviewer

- The pty harness's drain thread now polls with a stop flag, so closing the controller can join it before the master is dropped.
- The narrow bin filters are slow under the machine's load (about 200 s); no test hangs.
- `Cargo.lock` is unchanged (rustix already in the tree).

## Notebook candidates

None.
