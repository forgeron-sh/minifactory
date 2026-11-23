# MIS-0007 review

Reviewed head: `c91776c2f7c3c2e9575c6c7bd268c721b793bd77` on `claude/mis-0007-cli-write` (base `f7f6f50`). The head did not move while I reviewed. Full lane.

## Verdict: valid

No blocking finding. Every checklist line has a test that reads true and fails before its code. One finding deserves attention before the next mission that writes: a fix item whose ref is deleted, rather than unreadable, still lets the board read as complete (finding 1). It sits outside the letter of NB-0023 and of the checklist, so it does not block.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | passes |
| `cargo clippy --workspace --all-targets -- -D warnings` | passes |
| `cargo test --workspace` | passes: 153 model, 84 store, 72 CLI end-to-end, 9 CLI unit, 3 doc tests; 0 failed |

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| Every command exists, prints one line or one JSON value, takes only identifiers the model parses | every write in the CLI tests goes through `step`/`step_as` (`common.rs`), which assert exit 0, one stdout line and a parsing `--json` value; malformed and wrong-kind identifiers in `coder.rs` `a_step_out_of_order_is_refused_naming_the_expected_step_and_writes_nothing` (`MIS-0001` to `milestone start`), `create.rs` `a_decision_step_the_model_refuses_writes_nothing_and_names_the_status`, `review.rs` `a_review_or_fix_step_the_model_refuses_names_the_expected_step_and_writes_nothing` | yes |
| `mission new --from` creates milestones and mission; gap or duplicate refused naming it; no `milestone add` | `create.rs`: `mission_new_creates_the_milestones_then_the_mission_as_a_draft`, `mission_new_refuses_a_plan_with_a_gap_or_a_duplicate_naming_the_issue` (refs, counters included, unchanged), `there_is_no_command_that_adds_a_milestone_to_a_mission`, `a_creation_that_stopped_half_way_is_listed_and_a_retry_finishes_it` | yes |
| Every human gate refused to every agent role, every role-owned command refused to the other roles, with `MINIFACTORY_ROLE` | `roles.rs`: `every_human_gate_is_refused_to_every_agent_role` (six gates including both `mission resolve`, four roles, text and `--json`, refs compared), `the_coders_commands_are_refused_to_the_other_roles`, `the_reviewers_and_the_fixers_commands_are_refused_to_the_other_roles`, `the_human_can_take_every_step`; `flow.rs` `every_gate_is_refused_to_every_role_and_sync_carries_the_whole_history` | yes |
| `mission ready` refuses a decision not accepted, and a plan with issues, naming them | `create.rs`: `mission_ready_refuses_a_decision_that_is_not_accepted_naming_it` (proposed and rejected both named, accepted not), `mission_ready_refuses_a_plan_with_issues_naming_them` | yes |
| Hashes computed from files; changing a test file between two runs changes the recorded hash | store `hash.rs` (four tests, value checked against `git hash-object`); `coder.rs` `the_recorded_test_hash_is_read_from_the_files_and_changes_with_them`; `flow.rs` `a_whole_mission_reaches_done_through_the_binary` (`assert_ne!(first, second)`) | yes |
| A refused command writes nothing (refs compared) and names the expected step | `coder.rs` `a_step_out_of_order_...` (e.g. a second `start` names `tests written`), `review.rs` `a_review_or_fix_step_...`, `create.rs` decision and plan refusals | yes |
| Last `done` and the move to review in one group, one atomic transaction | `coder.rs` `the_last_done_requests_the_review_in_the_same_group`, `the_last_done_and_the_review_request_move_together_or_not_at_all` (a lock on the mission's ref stops the milestone's ref too) | yes |
| End-to-end flow reaches `done`, three rounds reach `problem`, binary only | `flow.rs` `a_whole_mission_reaches_done_through_the_binary`, `three_refusals_end_in_problem_through_the_binary` | yes |
| A second clone fetches the whole history through `sync`, same `board` | `flow.rs` `every_gate_is_refused_to_every_role_and_sync_carries_the_whole_history` (same refs, same `board`, `list`, `log`, `inbox` in text and JSON) | yes |
| Two writers racing through the binary: one takes the step, the other reports the refusal or the conflict, never a corrupted ref | `race.rs` `two_writers_racing_on_one_step_never_both_take_it` (ref verified against its replay), `two_humans_racing_on_one_gate_never_both_pass_it`, `concurrent_proposals_each_get_their_own_identifier`, `a_sync_never_pushes_part_of_a_mission_creation`, `every_write_command_waits_for_the_store_lock`; retries in `write.rs` unit tests | yes |
| anyhow / thiserror, no unwrap, panic, unchecked index, `let _ =`, exhaustive matches, clippy | clippy above; a grep of the added non-test lines finds no `unwrap`, `expect`, `panic!`, `let _ =`, `#[allow]`, `_ =>` or literal index | yes |
| A new dependency has its reason, no copyleft | `toml` was already a workspace dependency; the CLI's `Cargo.toml` gives its reason. It brings `indexmap`, `serde_spanned`, `toml_datetime`, `toml_parser`, `toml_writer`, `winnow`: MIT or Apache-2.0. The hash adds none | yes |

## Tests first, scope, changed tests

- Each milestone has a tests commit then a code commit. Every touched file is inside `touches`. `Cargo.toml` at the root is unchanged.
- **Each tests commit compiles alone**, and I ran its suite in its own worktree with its own `CARGO_TARGET_DIR`:
  - `3944104`: all 10 `create.rs` tests, the 3 new model tests and the 2 `writer.rs` tests fail.
  - `baba881`: the 6 `coder.rs` tests and the 4 `hash.rs` tests fail (plus `there_is_no_command_...`, as the report says).
  - `326deb8`: the 6 `review.rs` tests, 3 of 4 new model tests and 3 of 4 `unreadable.rs` tests fail. Passing: `only_a_mission_in_problem_is_resolved` (the stub refuses every resolution, so its refusals pass vacuously) and `steps_that_do_not_advance_the_mission_are_not_blocked` (explained in the report).
  - `69ede8d`: `require_role_...`, `the_coders_commands_...`, `the_reviewers_and_the_fixers_commands_...` fail. Passing: `every_human_gate_is_refused_to_every_agent_role`, `the_human_can_take_every_step`, `anything_but_an_agent_role_marker_is_the_human`, `proposing_and_planning_are_open_to_every_role`, because the `require_human` calls on the gates were already written in milestone 1's code commit (see notebook).
  - `b3fdcca`: the two retry unit tests, the two NB-0028 tests and the `push.negotiate`, `push.gpgSign` and hook tests fail. Passing: the three `flow.rs` tests and the five `race.rs` tests (the lock and the commands existed since milestones 1 to 4), `any_other_fault_is_not_tried_again`, the gc/maintenance and URL rewrite tests.
- **On `main` (`f7f6f50`)** with the branch's whole `tests/cli`: 41 of the new tests fail; the only new ones that pass are `a_users_automatic_gc_and_maintenance_are_overridden` and `a_users_url_rewrite_is_kept`, as the report says.
- **Changed existing tests**: `append.rs` (2 places), `merges.rs` (1) and the model's `entity/tests.rs` add `by:` to `DecisionEvent::Superseded`; `hash.rs` only changed `&[x.clone()]` to `slice::from_ref(&x)`. Setup only; no assertion was removed or weakened.

## Concurrency tests, five runs in a row

| Run | CLI `race::` (5 tests) | Store `writer::`, `lock::`, `sync::two_clones...` (7 tests) |
| --- | --- | --- |
| 1 | ok, 10.29 s | ok, 52.10 s |
| 2 | ok, 10.24 s | ok, 47.83 s |
| 3 | ok, 10.20 s | ok, 46.01 s |
| 4 | ok, 10.22 s | ok, 45.33 s |
| 5 | ok, 10.25 s | ok, 46.84 s |

## What I tried to break

A scratch crate outside the repository, depending on `minifactory-model` and `minifactory-store` by path, with real threads, separate `Store` handles, real clones of a bare authority and the compiled binary.

1. **Stale reads under the writer.** Two threads, each with its own `Store`, read the board *before* taking `Store::writer`, meet at a barrier, then write the same `milestone start` group. 30 rounds: exactly one won every time, the other got `StoreError::Conflict`, and `verify` found the milestone's ref equal to its replay. Holds.
2. **A sync racing the last `done`.** A thread runs `minifactory sync` in a loop while `minifactory milestone done` (the last) runs, and after each sync reads the authority's board: milestones all done must coincide with the mission in review. 15 rounds, 41 boards read on the authority, no half group. Holds.
3. **Two clones taking the same step, then syncing.** 5 rounds: never did both syncs succeed; the authority's board always read. Holds.
4. **NB-0023, five ways of breaking `FIX-0002`** while `FIX-0001` is the last open item, then `fix done FIX-0001`: ref at a blob, at the mission's commit, at `FIX-0001`'s commit, a symbolic ref to `FIX-0001`: each refused on one line, nothing written. **Ref deleted** (`git update-ref -d`): accepted, the mission goes to `review` with `FIX-0002` never done. See finding 1.
5. **Hash and links.** `--files ext/secret`, where `ext` is a link in the working tree to a directory outside it, hashes the outside file's content (and changes with it), while the same file by its own path is refused as outside the tree. `.git` and `/etc/hostname` are refused. Notebook.
6. **Holding a `Writer` and calling `Store::write_group`** on the same store waits the full 10 s, then fails saying the lock "was left by one that crashed". Notebook.
7. **Odd inputs.** `review not-valid` without `--finding` is refused by the model ("a round needs at least one item"). `MINIFACTORY_ROLE` set to `REVIEWER`, `reviewer ` or `agent:coder` is the human and passes the human gates, as `anything_else_is_the_human` intends (DEC-0010, MIS-0006).

## Findings

1. **A deleted fix ref lets a board read as complete.** `crates/minifactory-store/src/read.rs:488` (`unreadable_items`) looks only at strays, and a mission's `Verdict` event does not record which items its round opened, so nothing knows `FIX-0002` is missing. Attack 4 takes a mission to `review` past an item never done. NB-0023 names an item "whose latest commit cannot be read", so this is outside its letter and outside the checklist: **does not block**. Recording the round's item identifiers in the verdict would let the model refuse it; that is a model change for a decision.
2. **The human's decision after `problem` is model behaviour no decision describes.** `mission resolve <MIS> done|abandoned`, `MissionEvent::Resolved` and `MissionState::Abandoned` (`crates/minifactory-model/src/flow.rs`). DEC-0002 says only "a human decides". The coder flags it in the report and it is the smallest set; the mission required the gate. **Does not block**, but a human should settle it with a decision before anything builds on `abandoned`.

## Notebook candidates

- The human-gate checks on `decision accept|reject|supersede`, `mission ready` and `mission resolve` were written in code commits before any test refused them to an agent; their test only came in milestone 4, and passed at its own tests commit.
- `Store::write_group` called while the same process holds a `Writer` waits 10 s and then blames a crashed writer (`crates/minifactory-store/src/lock.rs:45`). A doc line on `Writer`, or a clearer error, would save the next caller the wait.
- `content_hash` follows a link in the working tree to a directory outside it (`crates/minifactory-store/src/hash.rs:111`): the recorded hash then covers a file outside the tree, which `--files` refuses when given directly.
- The "decided decisions all accepted" rule of `mission ready` lives in the CLI (`crates/minifactory-cli/src/mission.rs:279`), not in `Board::decide(Validate)`; any other caller of the store validates a mission with a proposed decision. Same for `superseded_by`: the fold checks only `by != decision`, so `Store::append` records a supersede by a decision that does not exist.
- Findings of the last refusal are dropped and the actor is not in the log; both are in the report's "not done".
- Two clones that resume the same half creation of a plan each create the mission they reuse, so their mission refs diverge; rare, and `sync` reports it.
