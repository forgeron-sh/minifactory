# MIS-0078 review

Reviewed head: 27f7f01 (coder's work f62375d..de3c1c4 plus docs and report at 24cb6ec; MIS-0079 commits 72c1ac3..4f7c3f7 merged in, not reviewed). Lane `light`.

Verdict: **valid**.

Blocking findings: none. Chores: none.

## Commands (at 27f7f01, after the merge)

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 477, cli e2e 708 (1 ignored), model 494, store 349, doc tests 3; 0 failures. Same counts as the report, so the merge changed no count.
- `grep -rn "not kept in the store yet" crates/minifactory-cli/src`: nothing.
- `git diff --stat f62375d de3c1c4` plus `de3c1c4..24cb6ec`: every file is in `touches` (including `common.rs`, `marker.rs`, `help.rs`) or in the mission folder. No `Cargo.toml` or lock file changed. `notes.rs` has no `unwrap`, `panic`, `let _ =`; its one `_ =>` matches a `&str` property name, not a project enum.

## Checklist and covering tests

| Line | Covering test (tests/cli/ unless noted) |
| --- | --- |
| Default and `--all`, oldest first | `notes::notes_lists_the_live_notes_of_the_six_types_oldest_first_and_all_lists_every_status`, `rows_are_in_written_order_then_type_order_then_identifier` |
| `--status`, `--type`, exits 2 | `notes::status_and_type_keep_what_they_name_and_a_status_a_type_lacks_is_a_usage_error` |
| Rows, JSON, `none notes`, empty property | `each_row_is_type_id_status_...`, `an_empty_property_is_a_dash_in_the_row_and_null_in_json`, `json_is_one_object_per_line_...`, `an_empty_listing_prints_none_notes_...` |
| Scope and property options | `scope_keeps_...`, `each_property_option_keeps_...`, `a_property_a_type_lacks_or_a_value_that_is_none_is_a_usage_error` |
| `--for` | `for_keeps_the_notes_with_a_code_link_...`, `for_combines_with_the_other_filters`, `for_a_mission_without_touches_...`, `for_a_mission_that_does_not_exist_...` |
| `show` of six types, JSON, missing | `show_of_each_note_type_...`, `show_json_holds_every_field_...`, `read::show_and_log_of_a_note_that_does_not_exist_fail_naming_it` |
| `log`, `search` | `log_of_each_note_type_...`, `log_without_an_identifier_...`, `search_finds_each_note_type_...` |
| No "not kept" message | grep above |
| `status` raised alert | `status::a_raised_alert_waits_between_older_and_newer_items_with_its_command`, `an_acknowledged_or_closed_alert_leaves_the_inbox`, `no_other_note_waits_and_every_raised_alert_does` |
| View | `view::act_tests::a_raised_alert_is_listed_in_waiting_and_the_act_keys_offer_nothing_for_it` (unit) |
| Writes nothing, marker, `notebook` help, `--help` | `notes::notes_writes_nothing_and_ignores_a_well_formed_role_marker`, `marker::a_read_command_ignores_a_malformed_marker`, `help::the_help_of_notebook_names_an_archive_...`, `help::the_help_lists_work_then_read_in_their_order`; `notebook.rs` untouched |
| Preserved behaviour | diff of existing tests below |
| fmt, clippy, tests | Commands above |
| Report maps lines | `report.md`, "Checklist, line by line" |

## What I tried to break

On the built binary in a scratch repository:

- `notes --status open --all`: exit 2, clap conflict. Held.
- `notes --type alert --priority high`: exit 2 naming the alert's property `level`. Held.
- `notes --scope initiative`: exit 2 naming DEC-0048. Held.
- `notes --for MIS-0001` with no such mission: exit 1. Held.
- An empty repository: `notes` prints `none notes`, `status` prints `waits none`. Held.
- A debt written with a link, listed in plain and JSON: row and object match the mission's shape (`links` as text, `written_at` in seconds).

Not reproduced by hand: the alert flow and the view, which the e2e and unit tests above cover and which passed at the reviewed commit.

## Process checks

- Tests before code: each milestone has a tests commit before its code commit (467a048/12e5035, 1c3b6c2/ad7b4f7, 6cce291/480e2ec, ea1e52d/de3c1c4). The report names the failures seen at each tests commit.
- Existing tests changed: `help.rs` (Read list gains `notes`, one new test), `marker.rs` (one row), `common.rs` `is_note` (stricter by one prefix, NB-0235), and `read.rs` (the not-kept tests of milestone 3 replaced, as the mission names). No assertion weakened: the removed `logs` refusals are kept in `read::logs_of_a_note_says_only_a_session_or_a_mission_has_a_log`, and the stray test is kept as `a_hand_made_debt_ref_is_a_stray_search_reports_and_log_skips`.
- The merge brought in MIS-0079 only (`orchestrate_queue.rs`, `work/flow-log.md`, its mission folder), outside this mission's `touches` and not part of the coder's work.

## Notebook candidates

1. `show` prints a note's claims leaf by leaf; two claims print `claims by coder` twice with no separator. Kind `design`, actor `normal use`, evidence `read only`, disposition `none`. File `crates/minifactory-cli/src/read.rs`, commit 27f7f01. A later mission gives each claim its own line; small. (From the coder's report; I did not reproduce it.)
2. `note write alert` with no entity link fails with `ALR-4294967295 must link at least one entity`: the message shows a placeholder identifier. Kind `defect`, actor `normal use`, evidence `reproduced` (`minifactory note write alert --scope project --title t --level critical --link src/a.rs@<sha>` in a scratch repository). File `crates/minifactory-cli/src/note.rs`, commit 27f7f01. Pre-existing from MIS-0077, so a note, not a block. A later mission would print no id; trivial.
3. `list` and `search --type` could take the note types and defer to `notes`; `list debts` is exit 2 today. Kind `design`, evidence `read only`, disposition none. File `crates/minifactory-cli/src/cli.rs`. Out of scope by DEC-0046; a human decides.

## Notebook upkeep

- NB-0235 (`is_note` took a `note NTE-` line for a hint line): fixed by 12e5035..de3c1c4, in `common.rs` (`is_note` excludes `note NTE-`). Propose `fixed`; the change is in the 27f7f01 tree.
- NB-0236 (six note kinds repeat one shape): still open; this mission added a seventh repeat of the shape in `shown.rs`. Stays open.
