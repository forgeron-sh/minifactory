Complete: 10 of 10 checklist lines covered; format, lint and tests pass on 27b1c4f.

Started 2026-11-25T16:46:02Z, finished 2026-11-25T16:54:05Z (by `date -u` in the session).

## What was built

**Milestone 1.** `Mission` (`crates/minifactory-model/src/entity.rs`) has `touches: Vec<String>`, `#[serde(default, skip_serializing_if = "Vec::is_empty")]` as `drive` does, so an older snapshot reads back with none and is written back byte for byte. The plan of `mission new --from` (`plan.rs`) takes an optional `touches = [..]` and `Plan::mission` copies it. `show` of a mission prints `touches: <globs joined by ", ">` or `touches: none` under the title, and a top-level JSON `touches` array (`read.rs`). The new module `minifactory_model::glob` has `pub fn matches(glob, path) -> bool`: `*` is any characters but `/`, `**` any characters, `**/` also no segment; matched by a table over glob and path, so the time is bounded by the product of their lengths.

**Milestone 2.** `minifactory notebook [--for <MIS-ID>] [--all]` (`notebook.rs`, `cli.rs`, `main.rs`) finds the drive named `notebook`, checks the caller's role with a save-0 read as `diff` does, then reads the last save through `Store::drive_save_files`. Each file's TOML front matter between `+++` lines gives `id`, `status` and `file`; a note prints `id  status  file  first line`, and `--json` gives `notes` (with `path`) and `unreadable` (`path`, `reason`). Open notes by default, all three statuses with `--all`. `--for` keeps notes whose `file` matches a touch, and says so and keeps every note when the mission has no touches. Unreadable notes are listed in every mode.

## Checklist, line by line

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| Touches kept, `show` prints them; old snapshot reads back with none, equals its replay | `entity::tests::a_mission_records_its_touches_and_an_older_one_reads_without`, `entity::tests::an_older_mission_snapshot_reads_back_unchanged_and_equals_its_replay`, `create::a_plan_with_touches_shows_them_and_one_without_shows_none` | Mission JSON with and without touches; MissionSnapshot JSON after `Validated`, `Started` written back identical and equal to `replay`; with touches kept through the replay; `show` text and JSON, with and without; snapshot JSON omits an empty list | all three fail on a5187b9 (missing field on older JSON; plan refuses `touches`), pass on 202a9e7 |
| Glob matches and refuses each case | `glob::tests::{an_exact_path, a_star_within_a_segment, a_star_does_not_cross_a_slash, a_double_star_at_the_start, a_double_star_in_the_middle, a_double_star_at_the_end, a_double_star_slash_matches_zero_segments, no_match}` | exact; `*` prefix, suffix, middle, empty; `*` vs `/` in four forms; `**` start, middle, end, `**` alone; `**/` zero segments at start and middle, twice; refusals in each test | 8 fail on a5187b9 (stub returns false), pass on 202a9e7 |
| No option lists every open note only; `--all` adds fixed and obsolete | `notebook::open_notes_by_default_and_all_adds_fixed_and_obsolete` | exact lines, both modes; a note only in an earlier save absent | fails on 50a893b, passes on 27b1c4f |
| `--for` keeps matching notes; without touches says so and lists every open note | `notebook::for_a_mission_keeps_the_notes_its_touches_match`, `notebook::for_a_mission_without_touches_says_so_and_lists_every_open_note`, `notebook::for_a_mission_that_does_not_exist_fails_with_one_line` | one match; with `--all` the fixed one too; a glob matching nothing; no touches; unknown mission | fail on 50a893b, pass on 27b1c4f |
| Unreadable: no front matter, no `file`, unknown status, in every mode | `notebook::unreadable_notes_are_listed_in_every_mode` (and `assert_unreadable` in every listing test) | no front matter, bad TOML, no `file`, no status, status `closed`; modes default, `--all`, `--for` with touches, `--for --all`, `--for` without touches | fails on 50a893b, passes on 27b1c4f |
| No notebook: one line, exit 0; refused role: one line, exit 1 | `notebook::no_notebook_drive_says_how_to_create_it`, `notebook::a_reader_restricted_notebook_refuses_a_role_outside_its_readers`, `notebook::a_notebook_never_saved_lists_no_note` | a drive with another name only; text and JSON; refused coder, author, fixer; allowed reviewer | fail on 50a893b, pass on 27b1c4f |
| Text and `--json` carry the same notes; writes nothing | helper `listed` (every listing test) compares the note and unreadable lines rebuilt from JSON with the text; helper `notebook_as` compares `state_of` before and after every run, refusals included | every run in `tests/cli/notebook.rs` | as above |
| Preserved: existing tests of `mission new`, `show`, `list`, snapshots unchanged | whole suite | no existing test file edited but by appending (`create.rs`) and one `mod` line (`main.rs`) | `cargo test --workspace`: all pass |
| fmt, clippy, tests pass; code rules hold | commands below | | below |
| Report maps each line | this table | | |

## Commands on the final commit (27b1c4f)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0; cli unit 72, cli end-to-end 180, model 184, store 121, others 1 and 2; 0 failed |

## Tests run against the code before the change

Each milestone's tests commit is the old code plus the tests. a5187b9: the 10 new model tests fail (the stub glob returns false; `touches` was declared without serde defaults, so the older JSON fails to read), and the end-to-end test fails because the plan refuses `touches`. 50a893b: the 8 notebook tests fail, `unrecognized subcommand 'notebook'`. None passed on its tests commit.

## Commits that changed tests

No existing assertion changed. `tests/cli/create.rs` gained one test at its end; `tests/cli/main.rs` gained `mod notebook;`.

## Decisions where the mission left room

- `show` prints `touches: none` and JSON `"touches": []` for a mission without them; the snapshot omits the empty list. Why: "one without shows none" has to be visible. If wrong: one line of output.
- The drive's `content:` label moved into its own detail closure in `read.rs`, so a mission's detail carries `touches:`. Why: `output.rs` is outside touches. Output unchanged for drives.
- `a/**` does not match `a`; `***` reads as `**`. Why: Scope defines `**` as characters, and `a/` is literal.
- Several drives named `notebook`: the lowest identifier is read. DEC-0005 names one notebook.
- The refusal is a copy of `diff`'s `failure` in `notebook.rs`, worded for `notebook`. Why: `diff`'s is private and `diff.rs` is outside touches. If wrong: two copies to keep in step.
- An unreadable note's reason is the first failing check in this order: UTF-8, front matter, TOML, status, id, file. A note without `id` is unreadable too.
- A notebook never saved prints `<DRV> was never saved: no note`; `--for` with an unknown mission fails with one line.

## Assumptions that turned out false

None.

## Not done, and why

Nothing.

## Notebook candidates

- `crates/minifactory-cli/src/notebook.rs` and `crates/minifactory-cli/src/diff.rs` (27b1c4f): the two `failure` functions list every `StoreError` variant the same way; a shared helper for "a drive read under its readers rule" would keep them in step.
