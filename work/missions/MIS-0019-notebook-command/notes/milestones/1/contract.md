# Contract, milestone 1

| Requirement | Variants | Test (file) | Guards a fix |
| --- | --- | --- | --- |
| `Mission` gains `touches: Vec<String>`, written once at creation | with touches | entity/tests.rs `a_mission_records_its_touches_and_an_older_one_reads_without` | new field: fails to compile before |
| A snapshot without the field reads back with an empty list and is written back without it | Mission JSON; MissionSnapshot JSON | same test, and `an_older_mission_snapshot_reads_back_unchanged_and_equals_its_replay` | yes |
| ... and still equals its replay | snapshot after events vs `replay` of the creation | `an_older_mission_snapshot_reads_back_unchanged_and_equals_its_replay` | yes |
| The plan takes an optional `touches = [..]` | given; absent | tests/cli/create.rs `a_plan_with_touches_shows_them_and_one_without_shows_none` | yes |
| `show` of a mission prints them: one line `touches:` and the JSON field | text and JSON, with and without | same e2e test | yes |
| Glob: exact path | match, and a different path refused | glob/tests.rs `an_exact_path` | yes |
| Glob: `*` within a segment | prefix, suffix, middle, empty | `a_star_within_a_segment` | yes |
| Glob: `*` not crossing `/` | `a/*` vs `a/b/c`, `*.rs` vs `a/b.rs` | `a_star_does_not_cross_a_slash` | yes |
| Glob: `**` at start, middle, end | `**/x`, `a/**/x`, `a/**` | `a_double_star_at_the_start/middle/end` | yes |
| Glob: `**/` matching zero segments | `**/x` vs `x`, `a/**/x` vs `a/x` | `a_double_star_slash_matches_zero_segments` | yes |
| Glob: no match | several | `no_match` and refusals in each test | yes |
| Existing tests of mission new, show, list, snapshots pass unchanged | | full suite | preserved |

Rulings
- A mission without touches prints `touches: none` and JSON `"touches": []` at the top level of `show --json`; the snapshot's own JSON omits the empty field (like `drive`).
- `a/**` does not match `a` itself: `**` stands for characters after `a/`, as Scope words it.
- Three or more stars in a row read as `**`.
