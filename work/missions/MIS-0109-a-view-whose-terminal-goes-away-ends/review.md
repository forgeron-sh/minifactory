# MIS-0109 review

Reviewed head: `883a1b6` (code `98c423b`, tests `93e9e8e`, base `e9d8bdc`). Lane `light`.

## Verdict

**valid.** No blocking finding. No chore.

## Commands

The full workspace run was reused: `notes/checks.md` records fmt, clippy and `cargo test --workspace --no-fail-fast` passing on `98c423b`, and `883a1b6` adds only the report and that note.

| Command (run by me, `CARGO_TARGET_DIR=.../target-0109`) | Result |
|---|---|
| `cargo fmt --check -p minifactory-cli` | clean |
| `cargo clippy -p minifactory-cli --all-targets -- -D warnings` | clean |
| `cargo test -p minifactory-cli --test cli view::` | 30 passed, 0 failed (includes the pty tests) |
| `cargo test -p minifactory-cli --bin minifactory -- view::signal_tests overview::screen_tests` | 22 passed |
| same, filters `screen_tests hangup` | 25 passed |

I did not rerun the old code: the report records the two end-to-end tests failing at `93e9e8e` (child killed after 5 s), and the tests commit precedes the code commit.

## Checklist

| Line | Covering test or command |
|---|---|
| controller closed ends `view` within 1 s, 129 | `closing_the_controller_ends_the_view_with_129_within_1s` (passes) |
| same for `view --all` | `closing_the_controller_ends_view_all_with_129_within_1s` (passes) |
| idle open terminal keeps running 3 s | `an_open_idle_terminal_keeps_the_view_running` (passes; guards behaviour, cannot fail at base, as the report says) |
| tmux by hand | I ran it, see below |
| signal tests and existing tests unchanged | `view::signal_tests` and cli `view::` pass; the diff of existing tests adds one match arm (`clone_key`) only |
| no `minifactory view` left after the cli run | `ps` empty after my runs |
| fmt, clippy, workspace tests | reused full run |
| report maps lines to proofs | yes |

## Manual tmux check (private socket, `XDG_CONFIG_HOME` in scratch)

`bash -c "<view>; sleep 60"`, then `tmux kill-session`, `ps` 1 s later:

- `view`: pid 12736 at 0.0 % CPU before; no `minifactory view` after.
- `view --all` with a project listed (idle overview): pid 15399 before; none after.
- `view --all`, project opened with Enter (0.3 % CPU, the redraw): pid 15801 before; none after.

## What I tried to break

- Exit inside the screen scope: `end_if_gone` forgets the terminal and calls `process::exit(129)` before the scope restores; the pty tests assert 129, so no panic and no exit 1. Held.
- A real SIGHUP sent to `view --all` with a project open: exit 129 through `Exit::Signal` (the signal check precedes the hang-up check in both loops). SIGTERM: 143. Held.
- Idle live terminal: tmux runs sat 2 to 3 s idle, alive at 0.0 % CPU; the 3 s pty test passes. Held.
- `view --all` with a project opened: `a_hangup_ends_the_overview_and_a_project_opened_from_it`, and the tmux run above. Held.
- Input and hang-up together (`POLLIN|POLLHUP`): `is_gone` is tested with input too; the hang-up wins, right for a gone terminal.

## Notebook candidates

1. kind: `observation`. `crates/minifactory-cli/src/view/signal_tests.rs` was edited (two tests added) but is not in the mission's `touches`; CLAUDE.md says to stay inside them. Not blocking: the mission itself names that module as the signal tests and the author omitted it from `touches`; no harm done.
2. kind: `observation`. `end_if_gone` calls `process::exit` from inside the scope, so the scope's destructors do not run on a hang-up. Intended and commented; any cleanup added to the scope later will be skipped on this path.

## Notebook upkeep

NB-0302 (view without SIGHUP when its terminal goes away): propose `fixed` by `98c423b`.
