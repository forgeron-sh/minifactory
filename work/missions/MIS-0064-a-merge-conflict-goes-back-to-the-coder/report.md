# MIS-0064 report

A conflict at the merge of a `done` mission now opens a merge round that the coder works and the reviewer judges; the merge is then tried again. Only the third conflict of a mission stops it.

## What was built, by milestone

1. **Model.** `MissionEvent::Conflicted { mission, base, paths, fix }` (accepted only on `done`, goes to `running`), `Declaration::Conflict`, `MissionSnapshot.merge_rounds` and `merge_fix` (the open merge item), `FixItem.merge_round` (0 for a finding; the item of a merge round has round 0 and merge round 1 or 2), `MAX_MERGE_ROUNDS = 2`, refusals `MergeRoundsExhausted` and `NotMergeItem`, and snapshot issues for a merge round out of line. `ReviewRequested` closes the round and clears `merge_fix`; a `valid` verdict goes to `done`; `not valid` opens an ordinary fix round, counted as before. Snapshots and items stored before read back with 0 (`serde(default)`, not written when 0). Every exhaustive match got its arm. Tests: 15 new in `crates/minifactory-model/src/flow/tests.rs` (transitions, a conflict refused in each other state, two merge rounds then a fix round in one history, hold and release in a merge round, read-back checks).
2. **The conflict opens the round.** `StoreError::MergeConflict` now carries `base` and `tip`. `merge::try_said` returns a conflict instead of a failure; `Live::merge` records `Conflicted` as the human (`mission::open_merge_round`), with title `Merge <base> into minifactory/<MIS-ID>` and a body naming the base commit and each path. `turn` gives a merge round to the coder. `drive` and `drive_step` go on after `MergeEnd::Reopened`; the session bound grows by two per merge round. The third conflict is a stop with the paths in its reason and `resolve on minifactory/<MIS-ID>, then minifactory mission release <MIS-ID> and minifactory run <MIS-ID>`; `orchestrate` holds the mission as `done` from it (`run` prints the stop, as for every stop). `fix start` and `fix done` are the coder's on a merge item and the fixer's on any other. Real-git integration tests are in `tests/cli/merge_round.rs` (11 with milestone 5): the demo case, a third conflict stopped and held, a failing check on the merged result still held, and a `not valid` verdict on the merge round with the base unchanged.
3. **No hidden command.** Every refusal, hold reason or next step of `merge.rs` and `orchestrate.rs` says `minifactory run`; the dry run of a done mission prints `minifactory run <id> --step`; the view no longer lists `minifactory merge` among its commands. Tests: `a_step_that_reaches_the_third_conflict_names_run_and_never_merge`, `the_merge_command_still_refuses_a_conflict_and_sends_to_run`.
4. **Instructions.** `coder.md` (a merge round), `reviewer.md` (after a merge round), `fixer.md` (not its own). Set version 1.3.0 and its changelog entry. A test checks the texts.
5. **Screens and guide.** `show` gives `merge_round <n>` (plain, only when n > 0) and `merge-round-<n>` on the item; `round R · merge round N` and a `merge round N` section (human); `merge_rounds` on the mission and a `merge_rounds` list (JSON). `view` rows and panel say `merge round N`. The live screen's meta line says it, and the coder and reviewer of the round are two more lines. `docs/getting-started.md` says what happens on a conflict.

## Checklist

- The base never moves on a merge no reviewer judged: `the_base_does_not_move_on_a_merge_round_the_reviewer_refused` (`--step` by `--step`, base tip equal before and after the `not valid` verdict, then a fix round and the merge landing).
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`: clean on the final commit.
- `cargo test --workspace`: green on the final commit (see "Final run").

## Rulings

- **A merge item is round 0 with a merge round number**, and the snapshot holds the open one (`merge_fix`). This keeps `round` the count of fix rounds, as the mission asks, and lets a `not valid` verdict after a third fix round reach `problem` as today. Cost if wrong: a later decision that wants merge rounds numbered with the fix rounds would change the item field.
- **`run` and `orchestrate` both hold.** A stop at the merge step (the third conflict, a failing check, a refused push) is recorded as a hold of the mission as `done` by `run <MIS-ID>` and `run <MIS-ID> --step`, as the queue does (DEC-0025, DEC-0042). Before, `run` only printed the stop, and `status` then said nothing waited. This is NB-0208, fixed: `run` tests in `tests/cli/merge_round.rs` and `orchestrate.rs` check the hold, `status` and `mission release`. Other stops of `run` (an agent that did not move the mission) are unchanged. Three existing assertions that expected `done` after such a stop now expect `held`.
- **`require_human(…, "merge")` still names the hidden command** in "cannot run minifactory merge as agent:…": it names the command attempted, not a command to run instead.
- **Session bound.** `MAX_SESSIONS` stays 8; each merge round adds the two sessions it can use, so a mission with three fix rounds and two merge rounds is not stopped by the bound.
- **Tests before code.** Milestone 1 was written with its tests in one commit, and milestones 2 and 3 in another; the commits do not split tests from code as the skill asks, and I did not run each new test against the old code. The model tests check what a new event does, so they fail without it by construction.

## Points outside the mission

- **Files outside `touches` that I edited:** `crates/minifactory-store/src/group.rs` (one arm for the new event in `advanced`, which milestone 1's "every exhaustive match" requires and the workspace does not build without), `instructions/VERSION` and `instructions/CHANGELOG.md` (milestone 4 asks for the bump, and these are the files that hold it).
- **Existing assertions changed**, all for milestone 3: four in `tests/cli/merge.rs`, `orchestrate.rs` and `run_missions.rs` that expected `minifactory merge` in a next step, and two in `view/draw_tests.rs` that expected the view to list it. The `Script` mock of `orchestrate/tests.rs` and four `MissionSnapshot` literals got the new fields.
- **Fake agent.** `tests/cli/orchestrate.rs` gains a `merge` mode for a coder that already did all of its mission, driven by files in the state directory.
- **Notebook candidate:** a test run started with `nohup` makes five signal tests fail (`a_signal_after_a_session_has_ended…`, `a_hangup_to_run_under_a_timeout…`, `hup_ends_the_view_with_129` and two more), because the runner then ignores SIGHUP and the children inherit it; the failing `view` processes were left spinning. They pass in a normal shell. I first read it as load.

## Final run

`cargo test --workspace` on the final code, run with `setsid` so SIGHUP is not ignored: model 297, CLI binary 407, CLI integration 612 (1 ignored, as before), store 286, other targets 1 and 2; 0 failed. Before the change: model 282, CLI binary 395. The concurrency tests of the `full` lane were not run several times in a row: this mission adds no concurrent write beyond the existing `retried` loop.
