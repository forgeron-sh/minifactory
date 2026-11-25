# MIS-0011 review (light lane, round 1)

Reviewed: PR #25, branch `claude/mis-0011-search`, head `73f78ee` (base `claude/charming-keller-nq6s5p` at `f8bf3a8`).

Started 2026-11-25T13:05:29Z, finished 2026-11-25T13:09:10Z (UTC, `date -u`).

## Verdict: valid

No blocking finding. No chore: the report has every section and count the mission asks for.

## Commands at 73f78ee

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | all pass: CLI unit 33, CLI end to end 124, model 174, store 0 + 114, doctests 0 + 1 + 2 (448 tests, 0 failed) |

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| Five kinds, title (name for a drive) or body, no non-matching entity, body match on line 2 | `search::search_finds_every_kind_by_title_or_body`: exact id list in kind order, exact hits per entity, MIS-0002, MIL-0002/0003, FIX-0002, DEC-0002, DRV-0002 absent from the text | yes |
| Case ignored, ASCII and non-ASCII | unit `ascii_case_is_ignored_on_both_sides`, `non_ascii_case_is_ignored`; both fail on the stub of `4c393d7` (`hits` returns `Vec::new()`) | yes |
| Field, line from 1, line as written; two body lines in order | unit `two_lines_of_one_body_give_two_hits_in_order`, `the_first_and_the_last_line_of_a_body`, `a_match_in_the_middle_of_a_line_keeps_the_line_as_written`; end to end MIS-0001 gives `title:1`, `body:2`, `body:4` | yes |
| `--type` for each of the five values; unknown TYPE exits 1 | `search::type_keeps_one_kind_only` (the seed matches all five kinds), `search::an_unknown_type_is_a_usage_error` (`assert_one_line_error` checks code 1) | yes |
| No match: message, exit 0, empty `matches` | `search::no_match_prints_so_and_exits_0` | yes |
| Refused query: empty, whitespace, line break; unit and one end-to-end test per case | unit `each_refused_query_names_itself_and_its_reason`; end to end `search::a_refused_query_is_one_line_on_stderr` (`""`, `"   "`, `"a\nb"`, `"a\rb"`, inside and outside a repository) | yes |
| Text and JSON carry the same data | `search::text_and_json_carry_the_same_data`: the text is rebuilt from the JSON and compared line for line, stronger than the line asks | yes |
| Stray ref under `missions/` reported, others still searched | `search::a_stray_ref_is_reported_and_the_others_still_searched`, plus `search::an_unreadable_mission_is_reported_and_the_others_still_searched` | yes |
| Writes nothing | `search::search_writes_nothing` (`state_of` before and after, every form, refused and usage-error runs included) | yes |
| Existing `list`, `show`, `log`, `board` tests unchanged | `tests/cli/read.rs` is not in `git diff --stat f8bf3a8 73f78ee`; it passes | yes |
| fmt, clippy, tests, code rules | commands above; no unwrap, panic or `let _ =` outside tests in `search.rs`; the matches on `EntityKind` are exhaustive without `_` | yes |
| Report maps each line to its proof | `report.md` table | yes |

## What I tried to break

In a scratch repository, with the built binary:

- **A kind on the wrong field** (Review focus 1). Read: `title_field` maps `Drive` to `name`, the four others to `title`; `Shown::body()` is `None` for a drive. The end-to-end test asserts the exact id list, so dropping a kind or a field fails it. Holds.
- **Non-ASCII case and line numbers** (Review focus 2). `search étape` finds a title `Étape -x one` and a body line `the ÉTAPE …` at the right line. `search İSTANBUL` finds `İstanbul`, `search istanbul` does not: the accepted Turkish dotted-I risk, not a finding.
- **Strays in other kinds** (Review focus 3). A misnamed ref `refs/minifactory/milestones/zzz` and a `refs/minifactory/decisions/DEC-0009` pointing at an empty tree: both reported (`its name is not one the store writes`, `it holds no entity`), the match still printed, exit 0, ref count unchanged.
- **Queries that look like options.** `search -x` searches for `-x` (`allow_hyphen_values`); `search -- --json` searches for `--json`; `search --json` alone is a one-line usage error, exit 1. Holds.
- **A body holding a lone `\r`.** `str::lines` does not split on it, so the hit's text keeps the carriage return and a terminal overwrites the start of the printed line. Note N1, not a block: the line is printed "as written", as the mission asks, and no checklist line covers it.
- **Output into a closed pipe.** `search étape | head -1` with 40 matches exits 0, no panic.

## Process

- Tests first: `4c393d7` (unit tests on stubs) before `4edba49`; `99efd10` (end-to-end tests) before `ede90ae`. I ran the end-to-end tests at `99efd10` in a separate worktree: 8 of 9 fail, `search_writes_nothing` passes, as the report says.
- Touches: every changed file is in `touches` or in the mission's own folder (`report.md`, `notes/`).
- No dependency added (`Cargo.toml` and `Cargo.lock` unchanged).
- No assertion weakened: `9437cf9` only names a test type for clippy; no existing test file changed.

## Notebook candidates

```markdown
+++
id = "NB-0055"
status = "open"
source = "MIS-0011 review 1, note 1"
file = "crates/minifactory-cli/src/search.rs"
commit = "73f78ee"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`search` splits bodies with `str::lines`, which splits on `\n` and `\r\n` but not on a lone `\r`, while `checked` refuses a query holding `\r` as "a line break". A body given with a lone `\r` (`decision propose --body $'the ÉTAPE here\rhidden étape'`, through a script or a pasted text) gives one hit whose text holds the raw `\r`; in a terminal the second half overwrites the first (`body:2: the ÉTAPE -x here^Mhidden étape` under `cat -A`). The JSON keeps the text intact. It makes no checklist line false: the line is printed as written.

A later mission would decide whether a lone `\r` is a line break everywhere (store, `show`, `search`) or is escaped when printed: a few lines and a test.
```

```markdown
+++
id = "NB-0056"
status = "open"
source = "MIS-0011 review 1, note 2"
file = "crates/minifactory-cli/src/search.rs"
commit = "ede90ae"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`search.rs` `searched` repeats the stray-collecting loop of `read.rs` `listed` (listing strays, `is_about_content` errors pushed as strays, `Ok(None)` skipped). `read.rs` was outside `touches`, so the coder copied it, as the mission asked. The two can drift: a new stray kind handled in one only. Reported by the coder.

A later mission touching both files would move the loop to `shown.rs` and call it from both: one function, no behaviour change.
```

```markdown
+++
id = "NB-0057"
status = "open"
source = "MIS-0011 review 1, note 3"
file = "crates/minifactory-cli/src/main.rs"
commit = "73f78ee"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Pre-existing, not introduced by MIS-0011. `minifactory decision --help | head -12` panics in `minifactory::usage` (`main.rs:128`): `failed printing to stdout: Broken pipe (os error 32)`, with a backtrace on stderr. Printing help into a pipe closed early is normal use. The `Output` path of the read commands does not panic (`search étape | head -1` exits 0).

A later mission would write the usage text with `writeln!` and treat a broken pipe as a normal end: a few lines and a test.
```

## Notebook upkeep

No open note has its `file` in this mission's touches. NB-0031 (show of a decision lists no reverse links) stays open, as the mission says.
