# Fix brief 1: MIS-0032

Mission MIS-0032, reviewed commit `35f8734`, round 1 of 3.

Items, in working order: 1.1, then 1.2.

Everything not listed here is a note in the notebook and is not to be touched in this round.
Keep every existing assertion.

### Item 1.1: Stop on an interrupt received at any moment of the run, not only during a session

- **Blocks because:** DEC-0021, listed as decided: "Stopping the orchestrator (interrupt) stops the running session the way `run` does and leaves the queue as it was." Review focus: "An interrupt (Ctrl-C) that stops the session but lets the orchestrator launch the next one". After the first session, `orchestrate` ignores INT, TERM and HUP outside `spawn_and_wait` (signal-hook's `unregister` does not restore the default action), and a signal caught in `spawn_and_wait`'s last poll before `run` exits is lost.
- **Evidence:** at `35f8734`, `orchestrate` in its own process group; the coder agent does its milestones, exits 0, and leaves a helper that sends INT to the group 20, 30 or 40 ms later:
  ```
  delay 0.020: code Some(0) launched ["coder", "reviewer"] state Done :: coder SES-0001 exited 0 | reviewer SES-0002 exited 0 | merged MIS-0001 into master at b6ee564...
  ```
  Same at 30 and 40 ms; at 90, 110 and 140 ms the interrupt landed between the reviewer and the merge, and the mission was merged, exit 0.
- **Actor:** the human presses Ctrl-C at the terminal while `orchestrate` is between two sessions or between the last session and the merge.
- **Expected:** an INT, TERM or HUP that reaches `orchestrate` at any moment after it started (during a session, after an agent ended, while `run` exits, while the worktree is made, before the merge) leads to no further `run` launch and no merge started after it, and to the stop "interrupted" with `minifactory orchestrate <MIS-ID>` as next, exit 1. A signal `orchestrate` was started with ignored stays ignored, as `run` does (`ignored_signals`).
- **Scope:** `crates/minifactory-cli/src/orchestrate.rs`, `crates/minifactory-cli/src/orchestrate/tests.rs`, `crates/minifactory-cli/tests/cli/orchestrate.rs`. Not `session.rs`.
- **Proof of done:** tests written first, failing at `35f8734`:
  - unit, in `orchestrate/tests.rs`: an interrupt observed after a session that moved the mission (ready to review, and review to done) stops the loop with "interrupted", with no further launch and no merge;
  - end to end, in `tests/cli/orchestrate.rs`, `orchestrate` in its own process group: an INT sent to the group once the coder's `run` process has exited (the helper waits for that pid to be gone, then sends at once) ends in the stop "interrupted", exit 1, no merge, base unchanged; the same with TERM and with HUP. It must fail at `35f8734` in most runs; the reviewer runs it five times.
  Commands: `cargo test -p minifactory-cli orchestrate`, then fmt, clippy `-D warnings`, `cargo test --workspace`, and the `orchestrate` e2e tests five times in a row.
- **Non-goals:** restoring the default action in `session.rs` (notebook candidate, note 1 of review 1); a pid-only INT during a session not forwarded to the session (note 4); the misleading reason when `run` is killed before it records a session (note 3), unless the fix removes it.
- **Depends on:** none.
- Suggestion: `orchestrate` can register its own flags (signal-hook allows several actions per signal) for its whole run, skip the ones it was started with ignored, and read them in the loop before each launch and before the merge, and after each session.

### Item 1.2: Give every stop a next command

- **Blocks because:** milestone 2: "It prints one line per step: ... or the stop with its reason and next command." Review focus: "A stop that does not say what the human must do next". `stop_of` falls back to an empty `next` when the failure has no fix.
- **Evidence:** at `35f8734`, an INT during the merge killed `git`:
  ```
  stopped: git worktree refused: Preparing worktree (detached HEAD 15ed454); next:  |
  ```
- **Actor:** any merge that is refused or fails with an error that carries no fix (an interrupted `git`, a locked ref, a full disk), through `orchestrate` on a `done` mission.
- **Expected:** every stop `orchestrate` prints, on stdout, in the one-line error and in `--json`'s `stop.next`, has a non-empty next command; a merge failure without a fix gives `minifactory merge <MIS-ID>`.
- **Scope:** `crates/minifactory-cli/src/orchestrate.rs`, `crates/minifactory-cli/src/orchestrate/tests.rs`.
- **Proof of done:** a unit test, written first and failing at `35f8734`, that a merge failure with no fix becomes a stop whose next is `minifactory merge <MIS-ID>`, and one that a failure with a fix keeps that fix. Commands as in item 1.1.
- **Non-goals:** a refused worktree add or an unreadable store ending as an error rather than a stop (note 2 of review 1).
- **Depends on:** none.
