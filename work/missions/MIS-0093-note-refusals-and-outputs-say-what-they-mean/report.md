# MIS-0093 report

Complete: 14 of 14 checklist lines covered; format, lint and tests pass on the last commit of branch `wt93` (see `git log`). Not pushed, no pull request: the orchestrator merges.

## What was built

- Milestone 1: `Kind::view` in `crates/minifactory-cli/src/note.rs` is one provided method built from `Noted::entry` (its six fields became `pub(crate)`); `crates/minifactory-store/src/stored.rs` writes the six note `Stored` impls with one `stored_note!` macro. The eight other impls are untouched.
- Milestone 2: `check_line` refuses U+2028 and U+2029 with `LineControl`; `NoEntityLink` prints `an alert must link at least one entity` (it keeps its `note` field, unused by the message, so the tests commit compiles alone).
- Milestone 3: `point_at` takes no fix and derives it from the target's kind through `shown::list_command` (shared with `shown::missing`); `main.rs` turns clap's `InvalidValue` for a note word under `list` or `search` into the exit 2 line with `minifactory notes --type <singular>`, read from the parser's context, not its text; `help.rs` says `Answer an open question, blocking or not`.
- Milestone 4: `read.rs::claim_lines` prints `claims by <role> at <secs> link <link>`; `shown::question_detail` gives `mission` null outside a mission scope and `session` null for the human.

## Checklist to proof

| Line | Test or command |
| --- | --- |
| 1 roles of `note write` | `notes::an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is`, now over the four `AGENTS` (unset, four malformed, SES-0099, ended, other-role marker exit 3 naming the role) |
| 2 gates | `notes::a_gate_with_an_authority_ends_with_what_sends_it`, acknowledge and close added |
| 3 human verdict | `rules::a_valid_verdict_recorded_by_the_human_sets_the_open_debt_fixed_by_the_human` |
| 4 factoring | diff, and `cargo test --workspace` |
| 5 `check_line` | `note::tests::a_line_refuses_the_unicode_line_and_paragraph_separators_and_accepts_a_space` |
| 6 six titles, reason, import | `notes::a_title_holding_a_unicode_line_separator_is_refused_for_each_type_and_writes_nothing` (both separators), `notes::a_reason_holding_a_unicode_paragraph_separator_is_refused_and_the_debt_stays_open`, `import::tests::a_title_holding_a_unicode_line_separator_is_skipped_as_a_refused_title` |
| 7 alert | `notes::an_alert_with_only_a_code_link_is_refused_without_an_identifier`; the entity-link path is covered by existing tests |
| 8 fourteen kinds | `notes::a_missing_link_names_what_is_missing_and_the_fix_of_its_kind_through_each_caller`, `notes::a_missing_drive_link_keeps_its_names_line_and_names_the_drives_fix` |
| 9 list and search | `read::list_of_a_note_type_is_a_usage_error_...`, `search::search_of_a_note_type_is_a_usage_error_...` (twelve words, and `nothing`) |
| 10 help | `help::the_help_says_anyone_answers_an_open_question_blocking_or_not` |
| 11 claims | `notes::show_prints_one_line_per_claim_in_claim_order_and_none_when_there_is_none` (debt and defect) |
| 12 questions | `questions::a_question_gives_null_where_it_has_no_mission_or_no_session_in_show_and_in_list` |
| 13 notebook | `grep -H '^status\|^disposition'` on the nineteen files, as the checklist gives |
| 14 preserved | see "Commits that changed tests" |

## Commands on the final commit

`cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace`: cli unit 520, cli integration 896 (1 ignored, as before), model 677, store 385, doc 1 and 2; no failure. The store tests and the `race::`, `notes::`, `questions::`, `rules::` tests (157) were run five times in a row after the last code commit: all passed each time. No new test touches file permissions.

## Tests run against the code before the change

Each tests commit was run before its code commit. Failing there, for the reason in the requirement: milestone 2: the model test, the import test and the three end-to-end tests; milestone 3: all five new tests; milestone 4: the two new tests and the changed initiative test. Passing there by design (they guard behaviour that holds today): the three milestone 1 tests.

## Commits that changed tests

- Milestone 1 tests (`d9a9931`): two tests extended with cases, one test added; no assertion changed.
- `alert::tests::an_alert_with_no_entity_link_is_refused_at_writing`: one assertion replaced, `contains("ALR-0001")` by an equality with the new message, because the mission removes the identifier.
- `questions::show_of_a_question_at_an_initiative_prints_it_where_a_project_question_prints_project`: the mission assertions changed to the new values, as the mission names.
- `questions::show_of_a_human_question_at_the_project_prints_project_a_dash_blocking_and_its_links`: `mission project` and `session -` changed to `mission none` and `session none`. The mission names only the test above; this one asserted the same plain lines (commit `1cbcb1b`). The mission was incomplete on this point.
- Two expectations of my own new milestone 4 tests were wrong and fixed in the code commit: the human form prints `session: -`, and a claim's link displays as `src/lib.rs at abcdef1` (as `paths` do), not `src/lib.rs@abcdef1`.
- No assertion on a `point_at` line or on clap's line for a note word needed a change.

## Decisions where the mission left room

- `NoEntityLink` keeps its field: a smaller change, and the tests commit compiles alone. Cost if wrong: an unused field.
- `note claim` with a missing link of a kind the model does not take as a claim (the twelve kinds but milestone and fix item): the model refuses such a link before the existence check, so the checklist line could not be met as written. After the model's refusals of role and status, a `NoteClaimLink` refusal now first checks existence, so a missing link says `does not exist` with the fix of its kind; an existing one keeps the model's line. Cost if wrong: a missing non-claim link says "does not exist" instead of "cannot link".
- The claim's link reads as the model's `Display` (`src/lib.rs at abcdef1`), as `paths` do; the mission's `<link>` does not say more.

## Not done, and why

Nothing. Stop conditions did not apply: no public signature of `minifactory-store` or `minifactory-model` changed (only `NoteError::NoEntityLink`'s message), and no file outside `touches` was changed.

## Notebook candidates

None.
