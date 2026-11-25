# MIS-0011 report

Complete: 12 of 12 checklist lines covered; format, lint and tests pass on 9437cf9.

Started 2026-11-25T12:32:00Z, finished 2026-11-25T12:38:03Z (UTC, `date -u` at both ends; the report and pull request came after).

## What was built

**Milestone 1.** `crates/minifactory-cli/src/search.rs` holds `checked(query) -> Result<&str, Failure>`, which refuses an empty query, one holding `\n` or `\r`, and one of only whitespace, with a one-line `Failure` naming the query (Debug form) and the reason; and `hits(query, text) -> Vec<Hit>`, which returns, for each line of `text` (`str::lines`) holding `query` with both sides passed through `str::to_lowercase`, its line number from 1 and the line unchanged.

**Milestone 2.** `minifactory search <TEXT> [--type <TYPE>]` (`Command::Search` in `cli.rs`, reusing `Kind`; dispatched in `main.rs` to `search::run`). `run` checks the query before opening the store, then for each kind (five in order without `--type`) lists the ids through `Store::list`, reads each snapshot through the `Shown` trait, and matches the title (field `name` for a drive) and the body. Strays from the listing and entities the store cannot read (`is_about_content`) are collected as `list` does and printed `stray <reference>: <reason>`. Text is `Row::line` then `  <field>:<line>: <text>` per hit; JSON is `{query, type, matches[{id, kind, title, state, hits[{field, line, text}]}], strays[{reference, reason}]}`.

## Checklist, line by line

Unit tests are in `crates/minifactory-cli/src/search.rs` (`search::tests`); end-to-end tests in `crates/minifactory-cli/tests/cli/search.rs`.

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| Five kinds, title (name) or body, no non-matching entity | `search_finds_every_kind_by_title_or_body` | per kind one match and one non-match (MIS-0002, MIL-0002/0003, FIX-0002, DEC-0002, DRV-0002 absent); title match (mission), name match (drive), body line 2 (mission, milestone, fix, decision); order of kinds | failed before the command (unrecognized subcommand), passes on 9437cf9 |
| Case ignored, ASCII and non-ASCII | `ascii_case_is_ignored_on_both_sides`, `non_ascii_case_is_ignored`; end to end `text_and_json_carry_the_same_data` with `NEEDLE` | "Store"→"store", "THE STORE"; "STORE"→"Store"; "étape"→"ÉTAPE" and the reverse | both failed on the empty stub (tests commit 4c393d7), pass after 4edba49 |
| Hit = field, line from 1, line as written; two body lines in order | `two_lines_of_one_body_give_two_hits_in_order`, `the_first_and_the_last_line_of_a_body`, `a_match_in_the_middle_of_a_line_keeps_the_line_as_written`; `search_finds_every_kind_by_title_or_body` (MIS-0001: `title:1`, `body:2`, `body:4`) | first, middle, last line; trailing newline; leading and trailing spaces kept; fields `title`, `body`, `name` | failed on the stub, pass after |
| `--type` for each of five values; unknown TYPE usage error exit 1 | `type_keeps_one_kind_only`, `an_unknown_type_is_a_usage_error` | missions, milestones, fixes, decisions, drives, each against a seed where "needle" matches all five kinds; `widgets` | failed before, pass after |
| No match: message, exit 0, empty `matches` | `no_match_prints_so_and_exits_0` | text found nowhere; text found only in another kind than `--type` | failed before, pass after |
| Refused query: empty, whitespace, line break, exit 1, one line | `each_refused_query_names_itself_and_its_reason`; `a_refused_query_is_one_line_on_stderr` | `""`, `"   "`, `" \t "`, `"a\nb"`, `"a\rb"`; end to end inside a repository and outside one (checked before any read), nothing on stdout | failed before, pass after |
| Text and JSON same data | `text_and_json_carry_the_same_data`, also asserted in the stray test | the text is rebuilt line for line from the JSON (row, each hit `  field:line: text`, strays) and compared for equality, for no type, upper-case query, `--type missions`, `--type drives` | failed before, pass after |
| Stray ref reported, others still searched | `a_stray_ref_is_reported_and_the_others_still_searched`, `an_unreadable_mission_is_reported_and_the_others_still_searched` | `refs/minifactory/missions/junk` (misnamed); `refs/minifactory/missions/MIS-0003` pointing at a commit that holds no entity; text and `strays` | failed before, pass after |
| Writes nothing | `search_writes_nothing` | every form above, text and `--json`, refused and usage-error runs, with a stray present; `state_of` before and after | passes before and after: guards preserved behaviour |
| Existing `list`, `show`, `log`, `board` tests unchanged | `tests/cli/read.rs` not in the diff (`git diff --stat f8bf3a8`) | - | 124 of 124 CLI end-to-end tests pass |
| fmt, clippy, test, code rules | commands below | - | all exit 0 |
| Report maps each line | this table | - | - |

Sample run, in a fresh repository with one decision:

```
$ minifactory search REF
DEC-0001  proposed             One ref per entity
  title:1: One ref per entity
  body:2: Each entity has its own Ref.
$ minifactory search ref --type drives
no match for "ref"
$ minifactory search $'a\nb'
minifactory: cannot search for "a\nb": the query holds a line break; fix: give a text of one line, such as minifactory search store
(exit 1)
```

## Commands on the final commit (9437cf9)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 warnings |
| `cargo test --workspace` | ran on ede90ae: CLI unit 33, CLI end to end 124, model 174, store 114, others 3; 0 failed. 9437cf9 changes only a type alias in the test file; the 9 search tests rerun there: 9 passed |

## Tests run against the code before the change

No test guards a fix. Each tests commit was run before its code commit: 4c393d7, 6 of 7 unit tests fail on the empty stubs (`no_match_gives_no_hit` passes, as an empty stub returns no hit); 99efd10, 8 of 9 end-to-end tests fail with `unrecognized subcommand 'search'` (`search_writes_nothing` passes, as it guards that nothing is written).

## Commits that changed tests

9437cf9 replaced the return type of the test helper `expected()` by a type alias, for `clippy::type_complexity`: setup only, no assertion touched. No existing test was changed.

## Decisions where the mission left room

- `kind` in the JSON is `EntityKind::as_str()` ("fix item" for a fix), as `show` prints it. Cost if wrong: one string.
- Drive content refs that cannot be restored, which `list drives` adds through `verify_contents`, are not reported by `search`: it reads entities, and drive contents are out of scope. Cost if wrong: one loop.
- A query holding a line break and only whitespace (`"\n"`) is refused as a line break, the more specific reason. Cost if wrong: wording.
- `Failure::new` collapses whitespace runs, so a query of three spaces is named `" "` in the message; the unit test compares with the collapsed form. Cost if wrong: the message shows fewer spaces than typed.
- Lines are split with `str::lines`, as `show` prints bodies, so a `\r\n` ending is not part of the line printed.

## Assumptions that turned out false

None.

## Not done, and why

Nothing.

## Notebook candidates

- `read.rs` `listed` and `search.rs` `searched` repeat the same stray-collecting loop (ede90ae); `read.rs` was outside `touches`, so it was copied, not shared.
