# MIS-0077 report

Started from 8a729f0 (MIS-0076 as at dc70ebc, valid at review 1, no fix round). Final checks ran on the commit before this report: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 476 (cli unit), 685 (cli e2e, 1 ignored), 494 (model), 349 (store) tests, 0 failures. `race::` ran three times in a row, 5 passed each time.

## What was done

- Milestone 1: six `Stored` impls in `stored.rs` (`create` resets the status, claims and records), the sealed list and doc, `identity` in `read.rs`, and the six `mismatch` arms in `transport.rs`. `tests/store/notes.rs` runs seven tests per type through one trait.
- Milestones 2 to 4: `note.rs` (new) with the ten subcommands, `NoteCommand` and `NoteWrite` in `cli.rs`, the dispatch in `main.rs`, `note` in the Work circle of `help.rs`. The session checks of `question.rs` are now `session_of_env` and `live_session` taking a `FromSession` (what, subject, verb); `question ask` passes its own words and prints and refuses as before (`tests/cli/questions.rs` is unchanged and passes).

## Tests seen failing

- Commit 6e61db7: `create` was a stub returning the definition and the transport arms returned no finding. 12 of 42 store tests failed: `a_creation_is_in_its_first_status` and `a_fetch_flags_a_state_changed_by_hand`, for each of the six types. The other 30 passed at once (they guard behaviour the impls give by construction). The tampering arm in that commit is the one of dc70ebc.
- Commit 400bb66: the ten subcommands parsed and exited 1 with "not built yet". 20 tests failed (19 in `tests/cli/notes.rs`, `race::every_write_command_waits_for_the_store_lock`). `marker.rs` and the `help.rs` list passed on the stub, since the marker check and the circle list come before the command runs; they are rows and counts, not behaviour of `note`.
- Not shown failing: the conflict case at CLI level (store tests cover the stale head for each type, and the held lock covers every subcommand). I wrote no end-to-end test that moves a ref under a running `note` command.

## Rulings

- Writing validates with a placeholder identifier before the counter moves, then builds again with the allocated one. The only check the identifier changes is a link to the note itself; such a link names an identifier no clone holds, and the existence check refuses it first, so a refused write moves no counter. If the second build ever failed, the counter would have moved; I judged it unreachable.
- Order of refusals at writing: usage (exit 2: property, link form, scope form), role marker and session variable, session checks, model checks (exit 3 for `NotItsMission` and `ProjectScope`, 1 otherwise), existence of the scope mission and of entity and drive links (exit 1).
- A scope that is none of `project`, `initiative` or a mission identifier is exit 2; `initiative` itself reaches the model and exits 1 naming DEC-0048.
- `claim`: a link of none of the three forms is exit 2; the model's refusal (drive link, `DEC-`) is exit 1; an entity link naming nothing is exit 1, checked after the model accepts the event so a role refusal stays exit 3.
- A move its type does not have is refused after the note is read (a missing note stays "does not exist") and before the model, whatever the role. The message names the identifier and the subcommands the type takes.
- Per the model, `claim` is for a coder or a fixer only: the human, author and reviewer get exit 3.
- Cost if wrong for the last three: a reviewer may hold a different exit code for one of those corners.

## Surprises

- `tests/cli/common.rs`'s `assert_one_line` skips lines starting with `note `, and `note write note` and every note of type `note` print `note NTE-... `. I did not change the helper (shared by other tests); three steps in `tests/cli/notes.rs` run the command and assert the exit code instead of `step_as`.

## Checklist, line by line (all met)

1. Allocate, create, every event, read = replay, verify, history: `tests/store/notes.rs` `allocate_create_and_every_event`, `lives_at_its_ref_and_counter`, per type (`notes::<type>::...`).
2. First status on creation; refused event and stale head leave the head: `a_creation_is_in_its_first_status`, `a_refused_event_and_a_stale_head_change_nothing`, `notes_are_listed_with_their_strays`, per type.
3. Push and fetch; tampered state flagged: `a_note_reaches_a_second_clone`, `a_fetch_flags_a_state_changed_by_hand`, per type; failed at 6e61db7.
4. `note write` by the human, project and mission scope, three link forms, JSON, next identifier: `the_human_writes_each_type_at_the_project_and_at_a_mission`, `json_holds_the_six_fields_and_the_next_write_gets_the_next_identifier`.
5. `note write` by an agent: `an_agent_writes_from_its_session_at_its_mission`, `an_agent_is_refused_another_mission_and_the_project_unless_a_reviewer`, `an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is`.
6. Exit 2: `a_command_line_that_makes_no_sense_is_a_usage_error` (types, each missing property, each foreign property, unknown values incl. `--priority huge` and `--evidence read-only`, bad links and scope).
7. Exit 1 with `state_of` equal: `a_write_the_model_or_the_clone_refuses_fails_and_moves_no_counter`.
8. Move by type table and non-notes: `each_move_is_accepted_on_each_type_that_has_it_and_follows_the_roles`, `a_move_a_type_does_not_have_is_refused_naming_what_it_takes`, `a_move_refuses_what_is_not_a_note`.
9. Roles per move, claim links: the same first test over the five actors, and `claim_refuses_a_link_the_model_refuses`.
10. Moves past their status: `a_move_on_a_note_already_past_it_is_refused`, `a_blank_reason_is_refused_and_writes_nothing`.
11. Gates: `a_gate_is_refused_to_each_agent_role_before_the_store_is_read` (also outside a repository), `the_human_passes_each_gate`, `a_gate_with_an_authority_ends_with_what_sends_it`, `a_close_dated_before_the_acknowledgment_is_refused`.
12. Marker and lock: ten rows in `tests/cli/marker.rs` (32 to 42) and in `race::every_write_command_waits_for_the_store_lock`.
13. Help: `the_help_lists_work_then_read_in_their_order` (note between answer and sync) and the unit test `every_command_is_in_one_circle_or_in_the_repair_list_and_no_other_is`.
14. Preserved behaviour: only the Work list in `help.rs` and the rows and counts of `marker.rs` and `race.rs` changed in existing tests. `git diff --stat 8a729f0` lists files of `touches` and this report only.
15. fmt, clippy, tests: first line.

## Notebook candidates

- `assert_one_line` in `tests/cli/common.rs` treats any line starting with `note ` as a hint line; it now collides with the output of a note of type `note`.
- `Kind` in `tests/store/notes.rs` and `Kind` in `note.rs` are the shape the later hardening mission can factor.
