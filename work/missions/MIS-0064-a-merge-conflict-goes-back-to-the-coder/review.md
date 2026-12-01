# Review, MIS-0064

- Reviewed head: `b68fd26` (base `c35a664`, six commits: milestone 1 in two, milestones 2 and 3, milestone 4, milestone 5 with the report, then NB-0208).
- Verdict: **valid**.
- Blocking findings: none. Chores: none.
- NB-0208: fixed by this work (`b68fd26`): `run <MIS-ID>` and `run <MIS-ID> --step` record the same hold as `orchestrate` when the merge step stops.

## Commands (at `b68fd26`)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: CLI binary 407 passed; CLI integration 612 passed, 1 ignored; model 297 passed; store 286 passed; the other targets 1 and 2 passed. The same counts as the report.
- Runner output: the full log of `cargo test --workspace` holds only test lines and summaries (1804 lines, 130 kB, with compile lines). `--nocapture` on `merge_round`, on the model crate and on the CLI unit tests filtered on `merge` prints nothing of its own: no test writes large output to the runner's stdout or stderr.
- Full lane, old code: in a worktree at `c35a664` with its own target directory, with the three changed integration test files of the head copied in, 6 tests fail, exactly the changed assertions (`merge::a_merge_run_in_the_mission_worktree_names_the_main_root_as_its_fix`, the three `merge::an_interrupt_*`, `orchestrate::a_failing_check_stops_the_merge_and_leaves_the_base`, `run_missions::dry_run_of_a_done_mission_prints_the_merge`); 63 others pass. The new model tests and `tests/cli/merge_round.rs` use `MissionEvent::Conflicted` and `merge_rounds`, which do not exist on the old code: they cannot pass there.
- Full lane, concurrency: `tests/cli/race.rs` (5) and `tests/store/allocate.rs` (9), five times in a row: all pass, 24.4 s (first, with build), then 10.9, 10.9, 11.2, 11.2 s.

## Checklist and milestones

| Line | Covering test | Result |
|---|---|---|
| M1 the event, done to running, a round with one item, a count apart from `round` | `flow/tests.rs`: `a_conflict_moves_a_done_mission_to_running_and_opens_a_merge_round`, `two_merge_rounds_then_a_fix_round_in_one_history_are_counted_apart` | holds |
| M1 refused in every other state | `a_conflict_is_refused_on_a_mission_in_any_other_state` | holds; the match in `flow.rs` lists every state, no `_` |
| M1 valid to done, not valid to an ordinary fix round | `a_merge_round_goes_to_review_when_its_item_is_done_and_a_valid_verdict_makes_it_done`, `a_not_valid_verdict_on_a_merge_round_opens_an_ordinary_fix_round`, `a_not_valid_verdict_on_a_merge_round_after_the_last_fix_round_sends_it_to_problem` | holds |
| M1 old snapshots read back with 0 | `a_snapshot_stored_before_merge_rounds_reads_back_with_none` | holds |
| M2 the conflict opens the round, coder then reviewer then merge | `merge_round.rs`: `the_second_mission_of_two_that_changed_the_same_files_merges_after_a_merge_round`; `orchestrate/tests.rs`: `a_conflict_sends_the_mission_to_its_coder_and_its_reviewer_then_merges_again` | holds; replayed by hand, below |
| M2 never the fixer | `the_item_of_a_merge_round_is_the_coders_to_start_and_finish_and_not_the_fixers`, `a_merge_round_is_the_coders_turn_at_every_round_and_never_the_fixers` | holds |
| M2 third conflict holds as done, paths and next command | `the_third_conflict_stops_the_run_with_its_paths_and_the_next_command`, `orchestrate_holds_a_mission_at_its_third_conflict_as_done` | holds |
| M2 a failing check on the merged result still holds | `a_check_that_fails_on_the_merged_result_still_holds_and_the_base_stays` | holds |
| M3 no refusal names `minifactory merge` | `a_step_that_reaches_the_third_conflict_names_run_and_never_merge`, `the_merge_command_still_refuses_a_conflict_and_sends_to_run` | holds (one note on the guide) |
| M4 instructions, version, changelog | the text test in `src/instructions.rs`; read | holds |
| M5 three forms, `merge_round <n>` only when n > 0, live screen, guide | `show_gives_the_merge_round_in_the_plain_form`, `_in_the_human_form`, `_in_json`; `live.rs` `the_screen_shows_the_merge_round_and_its_coder_and_reviewer`; `view/model.rs` tests | holds |
| The base never moves on a merge no reviewer judged | `the_base_does_not_move_on_a_merge_round_the_reviewer_refused` | holds; replayed by hand |
| fmt, clippy, tests | commands above | pass |
| `report.md` | present | ok |

## What I tried to break

All on scratch repositories under the scratchpad, with the built binary and a fake agent of my own (a shell script that works milestones, reads the open merge item from `show --json`, merges the base, keeps both sides of each conflict, and gives the verdicts of a file). The demo case: two missions with one milestone each, both changing the same line of `src/lib.rs` and of `src/main.rs`; MIS-0001 done on the old base, MIS-0002 run and merged, then MIS-0001 run. The check fails if a conflict marker is left.

1. **The demo case.** `run MIS-0001`: `conflict MIS-0001 merge round 1 src/lib.rs src/main.rs`, coder, reviewer, `merged MIS-0001 into main`; exit 0. The base holds both missions' lines; the branch holds `Merge branch 'main' into minifactory/MIS-0001` under the merged commit. The item's title and body name `main`, the base commit and both paths. Holds.
2. **No path from a conflict to done without a verdict; the base stays on a refused merge round.** Same case, `--step` by step with `notvalid`: after the merge round's review the mission is `running`, `round 1`, `merge_rounds 1`, base tip unchanged. Then three more `notvalid`: fix rounds 2 and 3, then `problem` (`round 3`, `merge_rounds 1`), base tip still unchanged, `status` shows it waiting. So a third fix round after a merge round reaches `problem` as before. In the model, `Running` reaches `Done` only through `ReviewRequested` then a `Valid` verdict, or through `Problem` and a human's `resolve done`; `Held` returns to where it was. Holds.
3. **A coder that closes the merge item without merging** (plausible misuse), reviewer valid: merge round 2 opens, then the third conflict stops `run` with the paths and `resolve on minifactory/MIS-0001, then minifactory mission release MIS-0001 and minifactory run MIS-0001`; the mission is held as done, `status` shows `waits MIS-0001 held release` (NB-0208), the base never moved. `release` then `run` without resolving: held again, same reason. Resolving by hand in the mission worktree, then `release` and `run`: merged. Holds, as DEC-0042 says.
4. **Bypass through the API.** `Declaration::Conflict` is reached only from `mission::open_merge_round`, called only from `Live::conflicted` after the store returned a conflict; `minifactory merge` on a conflict opens no round (tested). `fix start`/`fix done` pick the role from the item's `merge_round`, and an unreadable item falls back to the fixer, the old rule. Nothing found.

## Process checks

- **Files outside `touches`**: `crates/minifactory-store/src/group.rs` (one arm for `Conflicted`; the workspace does not build without it, and milestone 1 says "Every exhaustive match on events and on what an event does gets its arm"), `instructions/VERSION` and `instructions/CHANGELOG.md` (milestone 4 says "Bump the set's version and `CHANGELOG.md` the way the set's README says", and the README puts both there). Each edit is the smallest one a milestone line of the mission requires; the gap is in the mission's `touches`, not in the work. Not blocking; a note for the author.
- **Changed assertions**: every one that changed is a `minifactory merge` that became `minifactory run` (milestone 3), the view no longer listing `minifactory merge` (milestone 3, with a new negative check), or `done` that became `held` after a merge stop (NB-0208). None was loosened; each fails on the old code (above). The report says three assertions went from `done` to `held`; I find one (`a_failing_check_stops_the_merge_and_leaves_the_base`), the others being new tests. A slip in the report, no effect.
- **Tests committed with code**: the coder says so. Milestone 1 is in `45dfb32` with its tests, and the workspace builds only from `a76380e`, which adds the literals and the `group.rs` arm; milestones 2 and 3 are one commit. The skill asks for tests first. Mitigated here: every changed assertion fails on the old code, and the new tests cannot compile there. A note.
- **Dependencies**: no `Cargo.toml` or lockfile change.
- **Rules**: no `unwrap`, `panic` or `let _ =` on a fallible result outside tests in the diff; no `#[allow]`; the new `match` on `MissionState` and `MissionEvent` are exhaustive. The `matches!(end, Ok(MergeEnd::Stopped(_)))` in `Live::merge` tests one variant whose answer (record that the merge stopped) is false for every other, as the rule allows.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0064 review 1, note 1"
file = "work/missions/MIS-0064-a-merge-conflict-goes-back-to-the-coder/mission.md"
commit = "c35a664"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The `touches` of MIS-0064 omit three files its own milestones require: `crates/minifactory-store/src/group.rs` (an exhaustive match on mission events, milestone 1) and `instructions/VERSION`, `instructions/CHANGELOG.md` (the version bump, milestone 4). The coder edited them minimally and said so. A coder that follows CLAUDE.md to the letter stops on them.

A mission author's check: grep every exhaustive match on the enum a mission extends, and add `instructions/VERSION` and `instructions/CHANGELOG.md` whenever a mission bumps the set. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0064 review 1, note 2"
file = "docs/getting-started.md"
commit = "b68fd26"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Step 6 of the guide still presents `minifactory merge MIS-0001` as the merge gate, a command DEC-0040 hides, just above the new paragraph on merge rounds. Milestone 3 covers refusals, holds and next steps, not the guide, so this is not a line of the mission.

Rewrite step 6 around `minifactory run`, which does the merge. A few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0064 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "b68fd26"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

DEC-0042 and milestone 2 say the coder of a merge round is "resumed when its session can be, fresh otherwise". The CLI has no way to resume an agent session (the same is true of fix rounds, DEC-0029), so the coder is always launched fresh, with the item's body and its drive notes as context. Correct by the "fresh otherwise" branch; the human may want to know the first branch never happens.

A later decision on resuming agent sessions, if wanted.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0064 review 1, note 4"
file = "crates/minifactory-model/src/flow.rs"
commit = "45dfb32"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The commit of milestone 1 (`45dfb32`) should not build the workspace alone (read from the diff, not built): the CLI's `MissionSnapshot` literals and the store's match in `group.rs` get the new fields and arm only in `a76380e`. Tests and code are also in one commit for milestones 2 and 3. A bisect over these commits stops on a build error, and tests-first cannot be checked from the history.

Nothing to do on this mission; a reminder for the coder skill that each commit builds the workspace.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0064 report, points outside the mission"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "b68fd26"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

From the coder's report: a test run started under `nohup` ignores SIGHUP, the children inherit it, and five signal tests fail (`hup_ends_the_view_with_129`, `a_hangup_to_run_under_a_timeout…` and others), leaving `view` processes spinning. They pass in a normal shell, and passed in my full run. Close to NB-0146, which read similar failures as load.

Either the signal tests reset SIGHUP to its default in the child before the test, or a line in the contributor notes. Small.
```

## Notebook upkeep

- NB-0208 (`crates/minifactory-cli/src/run.rs`, on `claude/charming-keller-nq6s5p`): proposed `fixed` by `b68fd26`; replayed: after `run MIS-0001` stopped at the third conflict, `status` shows `waits MIS-0001 held release` and `mission release MIS-0001` is accepted.
- NB-0209 (release refusal wording, `mission.rs`): unchanged by this mission; stays open.
