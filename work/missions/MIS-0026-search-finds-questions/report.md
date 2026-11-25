# MIS-0026 report

`search <TEXT>` without `--type` now also reads questions, printed after decisions and before drives. The change is one entry in `KINDS` in `crates/minifactory-cli/src/search.rs`. Tests were committed first, the code after.

## Checklist

- **Open question found, text and JSON.** `a_search_without_type_finds_an_open_question_in_text_and_json` (tests/cli/search.rs). It failed before the change and passes after.
- **Order mission, milestone, fix, decision, question, drive.** `a_search_without_type_prints_decisions_then_questions_then_drives`, one match each, checked in JSON and in text. It failed before the change and passes after. Mission, milestone and fix keep their place, covered by the existing `search_finds_every_kind_by_title_or_body`.
- **Sessions not in the default search.** `a_search_without_type_leaves_sessions_out_and_type_sessions_finds_them`: `coder` without `--type` lists nothing, and `--type sessions` finds SES-0001. This test guards preserved behaviour, so it passes on the old code too.
- **Existing tests unchanged.** The 9 existing tests of `tests/cli/search.rs` pass with no assertion changed. The seeded data was not extended.
- **Checks on the final commit.** `cargo clippy --workspace --all-targets -- -D warnings` is clean. `cargo test --workspace` passes: 93, 247, 234, 150, 1 and 2 tests across the binaries, 0 failed. `cargo fmt` was run on `minifactory-cli`.

## Rulings

- Test helpers `ask` and `session` are imported from `tests/cli/questions.rs` (already `pub`), so `common.rs` is untouched.
- The pull request was not opened: the session instructions forbid it unless asked.

## Notebook candidates

None. NB-0088 is settled here, for the reviewer to propose `fixed`.
