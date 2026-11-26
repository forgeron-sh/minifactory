+++
id = "MIS-0032"
title = "orchestrate: one mission is carried from ready to merged, one session at a time, through run"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0010", "DEC-0016", "DEC-0017", "DEC-0021", "DEC-0022", "DEC-0023", "DEC-0024"]
context = ["CLAUDE.md", "work/decisions/DEC-0021-orchestrator-defaults.md", "work/FLOW.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/worktree.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/tests/cli/run_questions.rs", "crates/minifactory-cli/tests/cli/merge.rs"]
touches = ["crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/orchestrate/tests.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

DEC-0021 asks for an orchestrator that runs the flow of a repository on its own, one session at a time, in the foreground on the human's machine. Its parts now exist:
- `run` launches one session of one role (MIS-0010 and later);
- `turn` in `run.rs` says whose turn a mission's state gives;
- `minifactory worktree` gives a mission its branch and worktree (MIS-0030);
- `minifactory merge` merges a done mission after its checks (MIS-0031).

Today a human chains these by hand.

After this mission, `minifactory orchestrate <MIS-ID>`, run by the human, carries one mission to its end:
- It makes the mission's worktree.
- It launches the session whose turn it is, through `run` in that worktree: the coder, the reviewer, a fixer for each fix round.
- It reads the mission's state after each session.
- It merges the mission when it is done.
- It stops, saying why, at the first point where only a human can go on.

Several missions in a queue come in a later mission.

## Scope

**Out of scope.**
- A queue of several missions and their order (DEC-0021, "in the order the human queued them"): the next mission, on top of this one.
- The terminal view (DEC-0019): later.
- Pushing the base or the mission branch to the authority: later, with the queue.
- Resuming a coder's agent session with its context (FLOW, "a coder session stays open"): `run` launches a fresh process. A fix round is a `fixer` session, as `turn` says today.
- Writing a mission (the `author` turn on a draft): the orchestrator only carries validated missions.
- Changing `turn`, `run` or `merge`: they are reused as they are.

**Accepted risks.**
- An agent that ends without moving the mission's state (it crashed, or its work is half done) stops the orchestrator; it is not relaunched. The human looks, then runs `orchestrate` again. Accepted, because relaunching blind could loop.

**Review focus.**
- A loop that launches sessions forever, through a state that never moves, a session refused by `run`, or a fix round without end (milestone 1).
- A session launched outside the mission's worktree, or two sessions at once (milestone 2).
- An interrupt (Ctrl-C) that stops the session but lets the orchestrator launch the next one (milestone 2).
- A merge made on any state but `done` (milestone 2).
- A stop that does not say what the human must do next (milestones 1 and 2).

## Milestones

1. **The next step, as a pure rule, tests first.** A new module `crates/minifactory-cli/src/orchestrate.rs`, declared in `main.rs` (exists), gives a function. From the mission's snapshot and the last step taken, it returns the next step.

   The steps are:
   - launch a role;
   - merge;
   - stop, with a reason and the command the human runs next.

   It reuses `turn` in `run.rs` (exists, reuse) for whose turn it is:
   - `Agent(Coder)`, `Agent(Reviewer)` and `Agent(Fixer)` launch that role.
   - `Closed` on a `done` mission merges.
   - `Closed` on an `abandoned` mission stops: "abandoned".
   - `Human` stops: "a human decides", with `minifactory mission resolve`.
   - `Agent(Author)` stops: "a draft is written and validated by the human first".
   - `Milestones` stops: "the coder ended with milestones under way", with `minifactory board`.

   When the last step launched a role, and the mission's state and fix round are the same as before that session, the rule stops with "the <role> ended without moving the mission", with `minifactory board <MIS-ID>`, instead of launching it again.

   Unit tests in `orchestrate/tests.rs`, written first, cover:
   - each state above, with the round where it matters;
   - the unmoved-state stop for each agent role;
   - a `done` mission after a reviewer's session, which merges.

   The rule does no I/O. Wiring is milestone 2.

2. **`minifactory orchestrate`, end to end, tests first.** A new command `orchestrate <MIS-ID>`, in `cli.rs` and `main.rs` (exist), with `--timeout <SECONDS>` passed to each `run` and with `--json`. It is a human gate through `require_human` (exists, reuse). It is refused for a mission that does not exist.

   It then loops, at most 8 steps, and the ninth is a stop: "more than 8 sessions".
   1. It reads the mission.
   2. It asks milestone 1's rule for the next step.
   3. For a launch, it makes the worktree with the add of `worktree.rs` (exists, reuse). It runs the binary itself (`std::env::current_exe`) as `minifactory run <MIS-ID> <role>`, with that worktree as working directory and stdio inherited, and waits for it. One session runs at a time.
   4. After the session, it reads the role's latest session on the mission:
      - ended `interrupted`: the orchestrator stops ("interrupted"), and launches nothing more;
      - ended `waiting`: it stops, naming the open question and `minifactory question answer` (DEC-0017);
      - no new session (the launch was refused): it stops with `run`'s failure.
   5. For a merge, it calls the merge of `merge.rs` (exists, reuse) from the directory `orchestrate` was started in. A refused merge stops with the merge's failure.

   It prints one line per step: the role launched and how its session ended, the merge and its commit, or the stop with its reason and next command. The exit code is 0 for a merged mission and 1 for every stop.

   End-to-end tests in `tests/cli/orchestrate.rs`, written first, under `#[cfg(unix)]`, use a fake agent. It is a shell script in `agent.toml`, as `run_questions.rs` does. It acts by its role (`MINIFACTORY_ROLE`) and a scenario file:
   - the coder does each milestone with the `milestone` commands and commits a file;
   - the reviewer records `review valid` or `review not-valid`;
   - the fixer completes the fix round.

   A `checks.toml` with one passing check sits in the base. The tests cover:
   - a ready mission carried to merged: coder, reviewer valid, merge, base advanced, exit 0;
   - a not-valid review, then a fixer, then a valid review, then the merge;
   - a reviewer that refuses three rounds: the mission is `problem`, and the stop says "a human decides";
   - a coder that ends without doing its milestones: the unmoved-state stop, no second launch;
   - a coder that asks a question: the stop names it;
   - an INT sent to `orchestrate` during the coder: the session ends `interrupted`, no reviewer is launched, exit 1;
   - a failing check at the merge: the stop with the check, base unchanged;
   - a draft mission and an agent role are refused;
   - each session's working directory is the mission's worktree (the fake agent writes `pwd`).

## Checklist

- [ ] The next-step rule launches the coder on `ready`, the reviewer on `review`, the fixer on a running fix round, merges on `done`, and stops on `problem`, `abandoned`, `draft` and a running mission at round 0, each with its reason and next command, shown by unit tests that fail before the code.
- [ ] After a session that left the mission's state and round unchanged, the rule stops with "the <role> ended without moving the mission" instead of launching again, for the coder, the reviewer and the fixer, shown by unit tests.
- [ ] `orchestrate` carries a ready mission through coder, valid review and merge, with the base advanced and exit 0, shown by an end-to-end test that fails before the change.
- [ ] A not-valid review leads to a fixer session, then a review, then the merge, shown by an end-to-end test.
- [ ] Three not-valid reviews leave the mission in `problem` and stop with "a human decides" and `minifactory mission resolve`, shown by an end-to-end test.
- [ ] A coder that ends without moving the mission, and a coder that asks a question, each stop the orchestrator with no further session, naming the cause, shown by end-to-end tests.
- [ ] An INT sent to `orchestrate` during a session ends that session `interrupted` and launches nothing more, exit 1, shown by an end-to-end test.
- [ ] A failing check at the merge stops with the check named and the base unchanged, shown by an end-to-end test.
- [ ] Every session runs in the mission's worktree, one at a time, shown by an end-to-end test that records each session's working directory and start and end times.
- [ ] No run of `orchestrate` launches more than 8 sessions, shown by a unit test of the loop bound.
- [ ] `orchestrate` is refused for a draft mission (as a stop, before any session), a mission that does not exist, and an agent role, shown by end-to-end tests.
- [ ] Preserved behaviour: the existing tests of `run`, `worktree`, `merge` and `checks` pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `orchestrate` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0021 is the behaviour: one session at a time, merge only on a valid verdict, an interrupt stops everything, and a question leaves the mission waiting.
- `FLOW.md` gives the rounds.
- `run.rs` holds `turn`, the sessions' records and their endings.
- `worktree.rs` and `merge.rs` are the steps to reuse.
- `run_questions.rs` and `merge.rs`'s tests show the fake agents and the repositories to start from.

**Choices made by the author.**
- `run` as a child process, not called in the same process: it keeps `run`'s signal handling, its human gate and its records exactly as they are, and a session's working directory is simply the child's.
- The state is read from the store after each session, never inferred from `run`'s exit code: the store is the authority on the mission.
- Eight sessions at most: coder, three reviews and three fixers is seven. One more is room for a session refused for a reason the rule did not foresee.
- Stop rather than retry on every surprise: a human looks at a mission that did not move.

**Stop conditions.**
- If `turn` or the session records cannot be read from `orchestrate.rs` without changing `run.rs`, stop and say so in the report.
- If `merge.rs` or `worktree.rs` cannot be called from another module without a change, stop and say so: they are outside `touches`.
- If a change is needed outside `touches`, stop and say so.

**Existing entry points, at the base commit.** `worktree::run(input, remove)` and `merge::run(input)` in `minifactory-cli` (exist) are the commands themselves. They open the store from the current directory and return an `Output`. Call them from the directory `orchestrate` was started in, or call the store functions they wrap: `Store::add_mission_worktree` and `Store::mission_worktree` in `minifactory-store/src/worktree.rs`, and the steps in `minifactory-store/src/merge.rs`. Take the worktree's path from the store, never by rebuilding it.

This mission depends on MIS-0031 (`merge.rs`), merged at its base commit.
