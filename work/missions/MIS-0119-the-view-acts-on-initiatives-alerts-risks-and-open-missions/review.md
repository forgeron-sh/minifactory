# MIS-0119 review 1

**Reviewed head:** 6ba7bb7 (branch mis-0119, base f9adbe3).
**Verdict:** valid.
**Blocking findings:** none.
**Chores:** none required. Two optional notes below.

## Which case of DEC-0063 applied

The head is not the commit `notes/checks.md` names (73b48f0), but the three commits since (aca95d8, 6ba7bb7) change only `mission.md`, `report.md` and `notes/checks.md`: no source, no test (`git diff --stat 73b48f0 HEAD`). The record is complete, so the recorded run stands for the whole suite and I ran the targeted checks only.

The one recorded failure, `common::deadline_tests::a_child_that_never_ends_is_killed_with_its_group_...` (a 1 second deadline of the harness in `tests/cli/common.rs`), is outside the diff (no file of `tests/` changed), and the coder reran it alone: 3 passed. Acceptable evidence: it depends on load, not on the mission. It is a note (trap).

## Commands and results

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test -p minifactory-cli --bin minifactory -- view::act_tests view::ledger_draw_tests view::shell_tests view::ticket_tests --test-threads=2`: 132 passed, 0 failed, 147s. The act tests are the slowest group but no test of the mission was timed over 10 seconds on its own (the 132 run in 147s with two threads and a loaded machine; no single-test report was needed).
- Old-code run (full lane, step 2): a separate worktree at 73b48f0 with the `app.rs` of 840eb29 and its own build directory. 19 tests fail there: the 13 the coder counted plus the edited `ledger_draw_tests` test, `shell_tests`' initiative test and `ticket_tests`' read-only test, all of which expect the new keys. Passing on old code: `a_done_mission_whose_merge_is_to_do_is_held_and_not_abandoned`, `read_only_and_a_project_opened_from_the_selector_bind_none_of_the_new_keys` (guards, as the report says), and the command-level tests, which exercise code that is built in milestone 1.

## The edit of `ledger_draw_tests.rs` (6ba7bb7 widens touches to it)

Judged: not weakened. The first row of Notes is the acknowledged ALR-0003, for which `x` is now bound by the mission's own table, so the old loop asserting "no `[y] run` for `x`" on Notes would be false. The new loop keeps every other key (`avudh`) on Notes and all six on Initiatives and Drives, and `x` on Notes gets a stronger, positive assertion (`minifactory note close ALR-0003  [y] run`), placed last because `x` then `y` writes. The closing `refs == before` assertion still holds, since `x` is not followed by `y`. It fails on the old `app.rs`.

## Checklist

| Line | Test |
| --- | --- |
| Mission keys by state, every place | `a_missions_keys_follow_its_state_and_its_live_session_wherever_it_is_picked`, `a_done_mission_whose_merge_is_to_do_is_held_and_not_abandoned` |
| Stale/ended keeps `x`, live removes it | `x_abandons_a_stale_mission_session_and_is_not_bound_under_a_live_one` |
| Initiative keys | `an_initiatives_keys_follow_its_status_wherever_it_is_picked` |
| Note keys, `x` on raised starts nothing | `a_notes_keys_follow_its_type_and_status_wherever_it_is_picked` |
| Confirmation row, cancel | `each_new_act_asks_first_and_any_key_but_y_cancels_it` |
| `y` carries out, whole panel, drive line | `y_carries_each_new_act_out_and_the_panel_holds_every_line_of_its_output` |
| Authority: `unsent`, `next minifactory sync` | same test, with an authority |
| Record moved before `y` | `a_record_that_moved_before_y_shows_the_commands_own_error_and_nothing_more_is_written` (see note 2) |
| Five agent roles | `an_agent_role_is_refused_by_every_gate_with_its_message`, `each_new_act_is_refused_for_the_five_agent_roles_and_writes_nothing` |
| `h` holds ready/running/review | `h_holds_a_ready_a_running_and_a_review_mission_with_the_state_it_came_from` |
| Initiatives `d` | `on_initiatives_d_finishes_an_active_initiative_and_deletes_a_view_on_any_other_row` |
| Read-only, selector | `read_only_and_a_project_opened_from_the_selector_bind_none_of_the_new_keys`, `read_only_binds_no_act_key_on_any_ticket`, `read_only_binds_no_act_key_on_any_of_the_four_pages_...` |
| Unchanged commands | `tests/cli` initiatives, notes, abandon: not touched by the diff, passed in the recorded run |
| fmt, clippy, workspace tests | above, and `notes/checks.md` |
| Report maps each line | present |

## Human gates attacked

- Wrong state: each act on a record in another state is refused by the command's own function (read: `activate_of`, `gate_of`, `abandon_of`, `moved_in` share the command's body; the keys never offer it, and `Act::run` still refuses). Covered by the nine moved cases. Result: held.
- Moved between confirmation and `y`: the act carries only the id and runs the command's function on a fresh read under the store lock; the nine cases show the command's one-line error and refs equal to what the other command left. A live session started in between is caught by `live_session` at the command's `now`, as the mission accepts. Result: held.
- Agent roles: the gate is the first step of every `_in` (`gated`, `checked`), before the store is touched; five roles by seven acts, nothing written. Held.
- Read-only: `begin` returns none when `read_only`, `keys` is empty, and `Live::carry` refuses on a project opened from the selector (second lock). The new tests press `v d x h` on every row and ticket. Held.
- `x` on a raised alert: `App::bound` has no `x` for `RaisedAlert`; the test presses it and nothing starts. Held.
- Bypass (full lane, step 4): `Act` is a closed enum; `bound` filters keys before `begin` builds an act, and `y` re-runs the command's checks, so no second path reaches the data without the gate.

## Notes

1. Milestone 3 has no code of its own, so its tests pass on the milestone 2 code; the mission asked each test to fail before the code, which holds against the tests commit of milestone 2 and was shown (19 failures above). The report says so. No finding.
2. The checklist line "the screen shows the record's new state at once ... shown by `event_loop` tests" is proved for a question by the existing `an_act_on_an_item_that_moved_shows_the_commands_error_then_the_new_state`; the new moved-record test checks the panel and the refs, not the row. The loop's reread is the same code for every act (`World::read` after `carry`), so I could not make it fail. A note, not a block.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0119 review 1, note 1"
file = "tests/cli/common.rs"
commit = "6ba7bb7"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`common::deadline_tests::a_child_that_never_ends_is_killed_with_its_group_and_its_output_is_in_the_panic` uses a 1 second deadline and failed once in the coder's full run (`no end within 1s`) while other agents built; it passes alone (3 passed). Not reproduced by the reviewer.

A later mission would widen the deadline or scale it to load; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0119 review 1, note 2"
file = "crates/minifactory-cli/src/view/act_tests.rs"
commit = "6ba7bb7"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_record_that_moved_before_y_shows_the_commands_own_error_and_nothing_more_is_written` checks the panel and the refs but not that the record's row shows its new state, which the checklist line asks. The existing question test covers the shared reread.

A later mission could add one row assertion to this test; trivial.
```

## Notebook upkeep

The notes on files this mission touched (NB-0142, NB-0209, NB-0247, NB-0248) are already `fixed`; no other note names them. Nothing proposed.
