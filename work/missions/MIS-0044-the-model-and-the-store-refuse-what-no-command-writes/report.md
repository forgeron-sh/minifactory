# MIS-0044 report

Blocked: `cargo test --workspace` fails on `crates/minifactory-cli/tests/cli/run.rs::run_takes_only_an_agent_role`, a file outside `touches`; question: may that test loop over `["human"]` only, with a separate assertion that `human via mcp` is refused as an unknown role by the command line?

All other checklist lines are covered. Format and clippy (`-D warnings`, all targets, workspace) pass on `3647cab`. Tests on `3647cab`: model 270, store 216 + 1 doctest, CLI unit 270, CLI binary 374 passed and 1 failed (the test above), 1 ignored as before.

## The blocked line

The mission says the literal `"human via mcp"` in `tests/cli/run.rs` stays because it tests a refusal that still holds. The refusal holds, but the message changed. `run` takes its role argument through clap, which parses it with `Role::from_str`; `human via mcp` is now unknown there, so clap refuses it with `invalid value 'human via mcp' ... unknown role` before `run`'s own check, which says `author, coder, reviewer, fixer`. The test expects the second message for both `human` and `human via mcp`. Fixing it means editing `tests/cli/run.rs`, which is outside `touches` (stop condition), so I left it failing. The needed change is one line in that test: drop `"human via mcp"` from the loop and assert the clap refusal for it on one line.

## What was built

1. `HumanForm::Mcp` is gone and `Role::ALL` has five roles. `minifactory_model::Hold` is re-exported. `every_human_gate_is_refused_to_every_agent_role` now lists `mission hold` (MIS-0003, ready) and `mission release` (MIS-0004, held) and the human passes both.
2. `ContentIssue::Clash { path, other }`, found by `Drive::content_issues` (same path twice, equal after `to_lowercase`, or one the folder of the other; once per pair; the first listed entry is `path`). `exceeded_caps` skips it. `no_library_source_names_the_notebook` reads `crates/minifactory-model/src` at test time.
3. `SnapshotIssue::{ControlCharacter, DriveZeroCap, HoldMismatch}`, `SessionError::ControlInHost`, `Refusal::SessionRunning`. Titles of decisions, missions, milestones and fix items, and a session's host, are checked by `validate` through one helper (`progress::one_line`); `Session::start` checks the host; `decision propose` checks the title before allocating. `Lost` is refused while `Session::state(at)` is `Running`, after the `SessionOver` and `SessionBackwards` checks.
4. `Store::append` and `Writer::append` refuse `DriveEvent::Cleaned` and a drive created cleaned (`WrongRecord`, the first naming `clean_drive`); `clean_drive` writes through the crate-private `append_unchecked`. `create_mission_with_drive` refuses any drive other than `Drive::for_mission(drive.id, mission.id)`. A save commit carries `Saved-by: <role>` in its last paragraph, read back by `drive_history` into `DriveSave::role`.
5. `read_folder` uses `symlink_metadata` and refuses a folder that is a link (`DriveFolder`, "it is a symbolic link"), for `save_drive` and `drive_changes`. `content_hash` refuses (`Unhashable`, "it goes through a symbolic link") a path with a link among the folders between the working tree root and its last component.

## Checklist

| Line | Tests | Evidence |
| --- | --- | --- |
| `human via mcp` is no role; drive JSON refused | `role/tests.rs::human_via_mcp_is_no_role`, `drive/tests.rs::a_drive_naming_human_via_mcp_does_not_deserialize` | both failed on `642c4d7`, pass now |
| no `HumanForm::Mcp` in `crates/` | `grep -rn "HumanForm::Mcp" crates` | prints nothing |
| `minifactory_model::Hold` | `flow/tests.rs::hold_is_named_at_the_crate_root` and the hold tests | compiles on `779c9be` only; added with the code commit, since a tests commit must compile alone |
| hold and release refused to four roles, passed by the human | `cli/roles.rs::every_human_gate_is_refused_to_every_agent_role` | passes before and after: it guards behaviour already true, no failing run |
| `Clash` for the three shapes, none for `a/b` + `ab` | `drive/content/tests.rs`: `the_same_path_twice_clashes`, `two_paths_that_differ_only_by_case_clash`, `a_file_and_a_folder_of_the_same_name_clash`, `each_clashing_pair_is_reported_once`, `names_that_only_look_alike_do_not_clash` | 4 failed on `79ecd19`, the fifth guards preserved behaviour |
| save of `Notes.md` + `notes.md`; crafted blob and tree `a`; `verify_contents` | `store/drives.rs::a_save_of_two_paths_that_differ_only_by_case_is_refused_naming_both`, `a_tree_holding_a_blob_and_a_tree_of_one_name_is_refused_by_restore_and_verify` | both failed on `79ecd19`. Ran on Linux (case-sensitive) |
| notebook scan reads the directory | `drive/tests.rs::no_library_source_names_the_notebook` | passes; with the `drive/caps.rs` exclusion disabled it fails: `panicked ... drive/caps.rs` |
| control characters in titles and host | `entity/tests.rs`, `progress/tests.rs`, `flow/tests.rs`, `session/tests.rs` (tab, LF, CR, U+0085 refused; spaces accepted) | failed on `2208fa1` |
| zero cap | `drive/tests.rs::a_drive_with_a_zero_cap_fails_validate` (zero bytes, zero files, both 1 accepted) | failed on `2208fa1` |
| `HoldMismatch` | `flow/tests.rs::a_hold_that_does_not_match_the_state_fails_validate`, `a_mission_held_by_its_event_from_running_passes_validate` | first failed on `2208fa1`, second guards preserved behaviour |
| `Lost` around the stale boundary | `session/tests.rs::lost_is_refused_while_the_session_is_running_and_accepted_when_it_turns_stale` (`+3×interval−1` refused, `+3×interval` accepted, after a heartbeat too); `store/sessions.rs::a_lost_end_on_a_running_session_is_refused_and_nothing_is_written` | failed on `2208fa1` |
| crafted refs read as `Invalid`; session host refused by `append` | `store/objects.rs::crafted_control_characters_zero_caps_and_holds_read_as_invalid`, `a_crafted_mission_with_a_hold_that_does_not_match_its_state_reads_as_invalid`; `store/sessions.rs::a_session_created_with_a_line_break_in_its_host_is_refused_and_nothing_is_written` | failed on `2208fa1` |
| `decision propose $'Two\nlines'` | `cli/agents.rs::a_title_with_a_line_break_is_refused_before_an_identifier_is_allocated` (LF, CR, tab, U+0085; refs and objects unchanged; `agents` writes the same bytes) | failed on `2208fa1` (exit 0) |
| `append` refuses `Cleaned` (both appends, permanent and running-mission drive); `clean_drive` and `CapsChanged` work | `store/clean.rs::append_refuses_cleaned_on_a_permanent_drive_and_on_the_drive_of_a_running_mission`, `clean_drive_still_writes_cleaned_and_caps_changed_still_goes_through_append` | first failed on `6ac5fce`, second guards preserved behaviour |
| creation with `cleaned` refused | `store/clean.rs::a_drive_created_already_cleaned_is_refused_by_append`; `drives.rs::a_mission_is_created_only_with_the_drive_it_names` | failed on `6ac5fce` |
| free drive refused by `create_mission_with_drive`; `for_mission` still written | `store/drives.rs::a_mission_is_created_only_with_the_drive_it_names` | failed on `6ac5fce` |
| `DriveSave::role`, forged `Saved-by` | `store/drives.rs::a_save_records_its_role_and_a_message_cannot_forge_it`, `a_save_written_without_a_role_reads_as_none` | failed on `6ac5fce` |
| cleaned-drive tests without `append` | `clean.rs::a_drive_cleaned_by_its_event_alone_is_refused_too`, the two of `cli/worktree.rs` | pass with assertions unchanged; helper `clean_by_hand` copied into `worktree.rs` |
| symbolic-link drive folder | `store/drives.rs::a_drive_folder_that_is_a_symbolic_link_is_refused_by_save_and_changes` | failed on `316585c` |
| `content_hash` through a link; preserved cases | `store/hash.rs::a_path_through_a_link_to_a_directory_is_refused_inside_or_outside_the_tree`, `a_link_given_directly_or_met_in_a_walk_is_hashed_as_the_path_it_holds`, `a_working_tree_reached_through_a_link_to_it_hashes_as_before` | first failed on `316585c`; the other two pass before and after |
| fmt, clippy, tests | see the status line | tests blocked by the one failure above |

## Tests changed in existing commits

Setup only, no assertion weakened: the tests that looped over both human forms (`question/tests.rs`, `session/tests.rs`, `drive/content/tests.rs`, `run/tests.rs`, `store/diffs.rs`) keep one assertion per remaining form; `session/tests.rs` applies `Lost` at `START + 3 × INTERVAL` where it applied it at `START + 10`, and `cli/questions.rs` writes its `Lost` at a stale time; the cleaned-drive tests use a history written by git.

## Rulings

- `Stored` gained `refused_by_append`, a `#[doc(hidden)]` method with a default, on a trait callers cannot implement. The mission says the public API grows only by `DriveSave::role`; `Store::append` is generic, so it needs a hook to know a Drive record is refused. If wrong: move the check behind a private sealed trait.
- Clash pairs list the earlier entry as `path`. Entries are files only, so the "folder" case is a file `a` and a file `a/b`.
- The tree reached through a link is found by walking the path's folders from the root down, not by canonicalizing the parent as before; a path that reaches the tree only through an inner link is now refused as outside it.
- No separate `contract.md`: the table above is the contract.

## Notebook candidates

None.

## Orchestrator note

The author widened `touches` to `crates/minifactory-cli/tests/cli/run.rs`. The coder session could not apply the edit (its permission check refused a change of scope received by message), so the orchestrator applied the fix it proposed while merging the branch: `run_takes_only_an_agent_role` keeps the `human` refusal with its message and asserts only a one-line refusal for `human via mcp`, which the role parser now refuses first. The merge also joined the tests MIS-0045 added to `tests/store/clean.rs`. At the merge, clippy and the workspace tests pass (1147 passed, 0 failed).
