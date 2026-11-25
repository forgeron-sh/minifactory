# Milestone 2 contract

All tests in crates/minifactory-cli/tests/cli/search.rs, run through the compiled binary.

| # | Requirement (verbatim, shortened) | Variants | Test |
| --- | --- | --- | --- |
| 2.1 | `search <TEXT>` prints each entity of the five kinds whose title (name for a drive) or body contains TEXT, and none that does not | per kind: one match, one non-match; title match (mission title, drive name); body match on line 2 (mission, milestone, fix, decision) | `search_finds_every_kind_by_title_or_body` |
| 2.2 | five kinds in order, identifier order inside a kind | - | `search_finds_every_kind_by_title_or_body` (order of `matches`) |
| 2.3 | fields `title`, `body`, `name`; hit = field, line from 1, line as written; two body lines give two hits | title, body, name; two hits in one body | `search_finds_every_kind_by_title_or_body` |
| 2.4 | text: `Row::line` then hits indented two spaces `<field>:<line>: <text>` | - | `text_and_json_carry_the_same_data` |
| 2.5 | `--type <TYPE>` keeps one kind, for each of the five values | missions, milestones, fixes, decisions, drives | `type_keeps_one_kind_only` |
| 2.6 | unknown TYPE is a usage error, exit 1 | - | `an_unknown_type_is_a_usage_error` |
| 2.7 | no match: `no match for "<TEXT>"`, exit 0, empty `matches` | without and with `--type` | `no_match_prints_so_and_exits_0` |
| 2.8 | refused query exits 1, one line on stderr naming the reason, checked before any read | empty; whitespace; `\n`; `\r`; inside and outside a repository | `a_refused_query_is_one_line_on_stderr` |
| 2.9 | `--json`: `query`, `type` (plural or null), `matches` (`id`, `kind`, `title`, `state`, `hits` with `field`, `line`, `text`), `strays` (`reference`, `reason`) | type null and plural | `search_finds_every_kind_by_title_or_body`, `type_keeps_one_kind_only` |
| 2.10 | text and JSON carry the same data: each `id`, `field`, `line`, `text` of the JSON appears in the text | all matches; with `--type` | `text_and_json_carry_the_same_data` |
| 2.11 | stray ref under `refs/minifactory/missions/` reported in text and `strays`, other missions still searched | misnamed ref; validly named ref to a commit that holds no entity | `a_stray_ref_is_reported_and_the_others_still_searched`, `an_unreadable_mission_is_reported_and_the_others_still_searched` |
| 2.12 | writes no ref, no object, nothing in the working tree | each command form above, text and JSON | `search_writes_nothing` |
| 2.13 | preserved: existing `list`, `show`, `log`, `board` tests pass unchanged | - | `cargo test -p minifactory-cli` (read.rs untouched) |

Ruling: `kind` in JSON is `EntityKind::as_str()` ("fix item" for a fix), as `show` prints it; why: one spelling per kind across the read commands; if wrong: a rename of one string.
Ruling: drive content refs that cannot be restored (`verify_contents`, which `list drives` adds) are not reported by `search`; why: search reads entities, not drive contents, which Scope excludes; if wrong: one extra loop.
