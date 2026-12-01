# MIS-0073 report

## What changed

- `live.rs`: `history(sessions, merged)` builds the past phase lines of a mission from its recorded sessions: oldest first by session id, one line per session that has an end, `✓` for exit 0 and `✗` with the ending in words otherwise (`waiting`, `timed-out`, `interrupted`, `failed`, `exited N`, `lost`), duration from the recorded start to the recorded end. A session with no end is not past (it is the running line, drawn by `redraw`), so it is never drawn twice. New `PhaseState::Settled` draws `✓ merge` with no time, for a merge done before this call.
- `with_pending` adds nothing after a `✓ merge` from before; `with_ending` replaces that line instead of repeating it.
- `orchestrate.rs`: `Live::read` fills the screen's frame with `history_of` on the first read of the mission, so `run`, `run --step` and `orchestrate` open with it, then this call's phases, then the pending ones. `merged` is true when the mission is `done` and its branch is merged (`Store::branch_merged`).
- `docs/getting-started.md`: one clause in the `run` paragraph.
- The plain and JSON forms are untouched (history only goes to the screen, which exists in the human form on a terminal).

## Rulings

- A session with no end, live or stale, is left out of the history. A stale one (agent gone, no end recorded) therefore does not appear until it is marked lost. Cost if wrong: a dead session is missing from the screen until then.
- The merge "before this call" is detected from the store, not from a merge session: done mission with its branch merged. In practice `run` on such a mission goes straight to the merge step, so the frame that is drawn shows `✓ checks 0s`, `✓ merge` from `with_ending` (the earlier `✓ merge` is replaced).
- Test commits: milestone 1 has its tests commit (`f180cad`, 10 of 11 failed on the stub) before its code. Milestone 2's tests and code are in one commit; the resumed-case test was run against the old `orchestrate.rs` and fails there (first frame has no coder line).

## Evidence

- Unit tests in `live.rs` (`history_tests`, 12): no session; coder done; coder, reviewer, fixer, reviewer given out of order; merge round; live session not past; waiting; every other ending; merge before the call; frame order with pending; reviewer pending after a coder history; merged history gets no pending; ending replaces the earlier merge.
- `tests/cli/run_screen.rs`, on a pseudo-terminal with the fake agent: `run --step` then `run`: the first frame holds the coder's `✓ SES-0001` line, and the last frame has coder, reviewer, checks, merge once each, in order; a run from the start has each once. Output is read into memory, nothing large goes to the runner's stdout or stderr.
- Final checks, on the last commit: `cargo fmt` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace`: cli unit 473, cli integration 654 (1 ignored, as before), model 306, store 307, others pass. Existing plain and JSON tests pass unmodified.
- The cli integration binary was run once more as uid 65534 (copied to /tmp, `setpriv`, `CARGO_BIN_EXE_minifactory` set to the built binary): 654 passed, 1 ignored.

## Notebook candidates

- The screen is drawn only when a session runs or the merge ends: a stop with no session (for example a mission waiting on a human) draws nothing, so the history is not shown there either.
