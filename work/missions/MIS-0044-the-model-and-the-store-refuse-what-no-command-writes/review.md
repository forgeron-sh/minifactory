# Review of MIS-0044

Reviewed head: `4d91fd015e6380ada9aa180c0d6e025969208e37` (coder head `0a43c7e`, base `a25080c`, plus MIS-0045 and the orchestrator's `run.rs` fix).

**Verdict: valid.** No blocking finding. No chore.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --check` | no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | no output |
| `cargo test --workspace` | CLI unit 270, CLI binary 378 (1 ignored), model 270, store 226 + 1 doctest, others 2; 0 failed |
| `grep -rn "HumanForm::Mcp" crates` | prints nothing |
| files changed by the coder outside `touches` | none (only the mission's `report.md`) |

`decision.rs` and `tests/cli/agents.rs` are in `touches`, and `drive.rs` (cli) too: the `Clash` arm of `exceeded_caps` is the mission's own milestone 2. No dependency or `Cargo.toml` change.

## Checklist, covering test

| Line | Test |
| --- | --- |
| `human via mcp` is no role, drive JSON refused | `role/tests.rs::human_via_mcp_is_no_role`, `drive/tests.rs::a_drive_naming_human_via_mcp_does_not_deserialize` |
| no `HumanForm::Mcp` | grep above |
| `Hold` re-exported | `flow/tests.rs::hold_is_named_at_the_crate_root` |
| hold and release gates | `cli/roles.rs::every_human_gate_is_refused_to_every_agent_role` (guards existing behaviour; the report says so) |
| `Clash` shapes | `drive/content/tests.rs` (five tests named in the report) |
| save and restore of clashing trees, `verify_contents` | `store/drives.rs::a_save_of_two_paths_that_differ_only_by_case_is_refused_naming_both`, `a_tree_holding_a_blob_and_a_tree_of_one_name_is_refused_by_restore_and_verify` |
| notebook scan reads the directory | `drive/tests.rs::no_library_source_names_the_notebook` |
| control characters | `entity/tests.rs`, `progress/tests.rs`, `flow/tests.rs`, `session/tests.rs` |
| zero cap | `drive/tests.rs::a_drive_with_a_zero_cap_fails_validate` |
| `HoldMismatch` | `flow/tests.rs::a_hold_that_does_not_match_the_state_fails_validate` |
| `Lost` boundary | `session/tests.rs::lost_is_refused_while_the_session_is_running_and_accepted_when_it_turns_stale`, `store/sessions.rs::a_lost_end_on_a_running_session_is_refused_and_nothing_is_written` |
| crafted refs read as `Invalid`; host refused by `append` | `store/objects.rs::crafted_control_characters_zero_caps_and_holds_read_as_invalid`, `a_crafted_mission_with_a_hold_that_does_not_match_its_state_reads_as_invalid`; `store/sessions.rs::a_session_created_with_a_line_break_in_its_host_is_refused_and_nothing_is_written` |
| `decision propose` with a line break | `cli/agents.rs::a_title_with_a_line_break_is_refused_before_an_identifier_is_allocated` |
| `append` refuses `Cleaned`, `clean_drive` works | `store/clean.rs::append_refuses_cleaned_on_a_permanent_drive_and_on_the_drive_of_a_running_mission`, `clean_drive_still_writes_cleaned_and_caps_changed_still_goes_through_append` |
| creation with `cleaned` refused | `store/clean.rs::a_drive_created_already_cleaned_is_refused_by_append`, `store/drives.rs::a_mission_is_created_only_with_the_drive_it_names` |
| free drive refused | `store/drives.rs::a_mission_is_created_only_with_the_drive_it_names` |
| `DriveSave::role`, forged trailer | `store/drives.rs::a_save_records_its_role_and_a_message_cannot_forge_it`, `a_save_written_without_a_role_reads_as_none` |
| cleaned-drive tests without `append` | `clean.rs::a_drive_cleaned_by_its_event_alone_is_refused_too`, two tests of `cli/worktree.rs` (history written with git) |
| symlink drive folder | `store/drives.rs::a_drive_folder_that_is_a_symbolic_link_is_refused_by_save_and_changes` |
| `content_hash` through a link | `store/hash.rs::a_path_through_a_link_to_a_directory_is_refused_inside_or_outside_the_tree` and the two preserved-behaviour tests |

## Full lane

1. **New tests against old code.** In a worktree with its own build directory, at each tests commit: `316585c` fails the link tests of `drives.rs` and `hash.rs` (2); `6ac5fce` fails 5 store tests (`clean` x2, `drives` x3); `2208fa1` fails 8 model tests and 4 store tests (objects x2, sessions x2). All listed in the report as failing before. The hold/release gate test and the preserved-behaviour tests pass before and after, as the report states. Each tests commit compiled alone (`cargo test --no-run` at each of the five, no error).
2. **Changed existing tests.** Removed assertions are the loops over `HumanForm::Mcp` (one assertion kept per remaining form), `a_human_role_never_fits` (same), the `Cleaned`-through-`append` setup (replaced by a history written with git; `apply(Cleaned).unwrap()` still checks the model), the notebook scan (rewritten to read the directory), and `run_takes_only_an_agent_role`. Setup changed, no assertion weakened. `run_takes_only_an_agent_role` keeps the `human` message assertion and asserts a one-line refusal for `human via mcp`: the mission's stated reason (the parser refuses it first) holds, and the widened `touches` covers it.
3. **Bypass search.** `Writer::append` delegates to `Store::append`, so the `Cleaned` and `cleaned: Some` refusals apply to both. `create_mission_with_drive` and `Writer::create_mission_with_drive` both reach `create_mission_with_drive_held`, where the `Drive::for_mission` check sits. `append_unchecked` is `pub(crate)`, called only by `clean_drive`. `Stored::refused_by_append` is `pub` and `#[doc(hidden)]` on a sealed trait; a caller can call it but it only reports a reason (see note 1).
4. **Concurrency.** The mission adds no concurrency behaviour; I ran the workspace once, not five times.

## What I tried to break

- A save message `"x\n\nSaved-by: human"` read back as coder: `saved_by` reads only the last paragraph, which the store writes after the message, so the forged line stays in the message. Covered by the test; held.
- `Lost` at `last_heartbeat + 3 x interval - 1` and `+ 3 x interval`: both covered by the test; held.
- A clash between a file and the folder of another path through a different case (`A` and `a/b`): handled by the case-folded lookup of each ancestor in `clashes`; covered by the folder shape test. Held.
- A link as an inner folder of a hashed path inside the tree (`in/file`): refused by the walk in `content_hash`; a link as the last component still hashes. Held.

## Notebook candidates

1. `Stored::refused_by_append` is a public (hidden) method on a public sealed trait.
   - file `crates/minifactory-store/src/stored.rs`, commit `0a43c7e`, kind `design`, actor `normal use`, evidence `read only`, disposition `none`.
   - The mission says the public API grows only by `DriveSave::role`; the coder's ruling adds a hidden method with a default so `Store::append` can name a refusal without a new type. A caller can name it but not implement it. If wrong, a later mission moves it behind a private sealed trait; small.
2. `Role::as_str` is parsed back by `saved_by` with `str::parse`; a save by a role added later whose `as_str` is not parsed by `FromStr` would read `None`. Question only: the two are tested to round-trip for the existing roles, not for future ones. Kind `question`, evidence `read only`.

## Notebook upkeep

The fifteen notes of the mission's table (NB-0030, 0127, 0003, 0043, 0068, 0078, 0081, 0126, 0080, 0073, 0076, 0045, 0091, 0044, 0037) are all addressed by the code above. Propose `fixed` for each, with the merge commit `4d91fd0` (coder commits `642c4d7` to `3647cab`). The orchestrator decides, since the mission folder holds no `notes/` for them.
