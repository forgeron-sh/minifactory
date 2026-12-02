# SPK-DEC-0064: would "the author lists the tests a mission makes false" have caught the three missions?

Method: mission text as added (MIS-0091 and MIS-0095 at f4a7f7b, MIS-0102 at f8fe40b; MIS-0102 also re-run at 0662d00, the coder's start, which has the same test file). `git grep -E <pattern> <commit> -- <test files>`; "test files" = the 119-122 `.rs` files under `tests/`, `*/tests.rs`, `*_tests.rs`. Nothing written in the repository, no cargo run. Minutes are my estimate of an author reading hits.

## Table

| Mission | Caught? | Search that finds it | Hits (files) | Problem file rank / among | False positives to read | Extra author minutes |
|---|---|---|---|---|---|---|
| MIS-0091 (`model/src/drive.rs`, `may_clean`) | Yes, but as a pointer to the owner of the rule, not as "a test that becomes false" | `drive clean\|clean_drives\|may_clean` | 47 hits, 4 files | `model/src/drive/tests.rs` is 1 of 4 files (its hits sit at 974-980: `may_clean(&[], BoundState::None)` gives `NoSession`) | 3 files, about 45 hits, mostly CLI/store clean tests that do not touch the steward case | 15-20 |
| same | Yes, sharper | `BoundState\|bound_of` | 26 hits, 1 file (`model/src/drive/tests.rs`) | 1 of 1 | 0 | 5 |
| same (other behaviours of the mission) | n/a | `Role::ALL\|Role::Fixer` / `\.mission\b` | 109 hits, 26 files / 234 hits, 28 files | not relevant to the miss | about 50 files, mostly legitimate and already in `touches` or named by the mission | 40-60 for the whole mission (the author is exhaustive over 5 milestones) |
| MIS-0095 (`show` exits 0 on a missing fix item vs `review::a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it`) | Yes | `(missing\|deleted).{0,40}fix\|fix.{0,40}(missing\|deleted)` | 4 hits, 3 files | `cli/tests/cli/review.rs` is 1 of 3 (the other two are `flow/tests.rs`, `store/tests/store/unreadable.rs`, both store/model-level) | 2 | 3 |
| same | Yes | `update-ref.*-d.*fix` | 5 hits, 2 files | `review.rs` (2 hits: lines 372 and 391) is 1 of 2 | 1 file (`unreadable.rs`, store-level) | 3 |
| same | Yes, but noisy | `round_fixes\|fixes_of` | 13 hits, 5 files | `review.rs` 1 hit (line 353) of 5 files; the test itself does not contain these words: it is found only by reading `review.rs` | 4 (struct literals `round_fixes: Vec::new()` and model tests) | 10 |
| same | No (too broad) | `fix[-_ ]item\|FIX-[0-9]` | 439 hits, 32 files | `review.rs` in the list, no signal | 31 | not workable |
| same | No (too broad) | `"show"` / `show.*MIS-` | 204 hits, 33 files / 79 lines in cli tests | `read.rs` 18, `review.rs` 7 | 32 | not workable |
| MIS-0102 (`overview/screen_tests.rs`, `a_detail_opened_in_a_project_...`) | Yes | `\bdetail` (case-insensitive) | 24 hits, 4 files (f8fe40b); the overview test is NOT matched by `\bdetail` because its name is `a_detail_opened...` (underscore) | use plain `detail`: 41 hits, 6 files, `overview/screen_tests.rs` has 1 hit | 5 files: 4 in `view/` (inside `touches` through `view/**`) and `model/src/rule/tests.rs` ("Details.", a false positive) | 8 |
| same | Yes | `fn .*(open\|enter).*detail\|detail.*(open\|enter)` | 6 hits, 3 files (f8fe40b); 7 hits, 4 files (0662d00) | `overview/screen_tests.rs` 1 of 3-4 | 2-3 files, all in `view/` | 4 |
| same | Yes (the only file outside `touches` besides a false positive) | `app\.detail\|\.detail\b\|Detail` minus files already covered by `touches` | 41 hits, 6 files; outside `touches`: 2 (`overview/screen_tests.rs`, `rule/tests.rs`) | 1 of 2 | 1 | 2 |
| same | Yes | `board_in` (the function the test calls to compute the old detail text) | 15 hits, 3 files | `overview/screen_tests.rs` 1 hit | 2 (`view/tests.rs`, `store/objects.rs`) | 5 |

Caveat common to the three: the rule says "list each test that will be false after the mission". Strictly, in MIS-0091 the existing `NoSession` test at `drive/tests.rs:974` stays true after the fix (the fix adds a `BoundState` variant); the search finds the file that owns the rule, and the author must then read `may_clean` to see the refusal. In MIS-0095 the test is false and is found as such. In MIS-0102 the test is false (asserts the removed screen's text).

## Would a simpler, mechanical check have caught each?

- MIS-0091: yes. "For each function in `touches` that the mission says changes its answer (`bound_of` in `store/src/drive.rs`), list its consumers": `git grep -E 'bound_of|BoundState'` outside tests gives 3 source files, and the only one outside `touches` is `model/src/drive.rs` (consumer `may_clean`, line 335). That is a source-file check, not a test check: the rule as written (tests only) finds it only indirectly, through the tests of `may_clean`.
- MIS-0095: yes. "Every test file that names the command and the entity the mission changes", here `show` plus a fix item deleted: `update-ref -d` on a `refs/minifactory/fixes` ref gives 2 test files, one in the CLI tests. A plain "`show` in the CLI tests" check does not (79 lines). The discriminating term is the failure condition (deleted/missing), not the command.
- MIS-0102: yes, and the cheapest of the three. "Test files outside `touches` that reference a module or symbol of a removed thing": `grep -l detail` or `grep -E 'crate::view|read::board_in'` over test files, minus the `touches` globs, leaves 2 files for `detail` (1 real, 1 false) and 2 for `crate::view` (`overview/model_tests.rs`, `overview/screen_tests.rs`). The reverse-dependency check "which tests outside `touches` import the touched module" finds it without reading any mission text.

## Verdict (3 lines)

1. Effect: yes, on all three. A search on the changed behaviour's own words puts the problem file in the first 1-6 files and costs the author about 3-20 minutes per behaviour; the 68-minute loop of MIS-0091 and the human stop of MIS-0095 each cost far more, but the rule does not help when the author searches with a term too common (`show`, `FIX-`: 200-440 hits).
2. Measure: for each future mission, count files the final `git diff --stat` has outside `touches` plus tests changed that were not named in Notes (compare against the author's list), and the stops/"needs a human" in `work/flow-log.md`; add the author's search commands to the mission's Notes so their hit counts can be audited.
3. Wording: say "tests *and the source files that decide* the behaviour" (MIS-0091 was a rule in a source file whose test stays true), require a search on the failure condition and on each function or screen removed, and add a mechanical line to the self-check: "every file outside `touches` that a `git grep` of the removed or changed symbols hits is either named in `touches` or justified as a false positive".

## Summary

Run on the trees at f4a7f7b (MIS-0091, MIS-0095) and f8fe40b/0662d00 (MIS-0102). The rule would have caught all three, with the problem file among 1-6 files for well-chosen searches (MIS-0091: `BoundState|bound_of` gives one test file; MIS-0095: `update-ref.*-d.*fix` gives 2 files; MIS-0102: `detail` minus `touches` gives 2 files, 1 real), at an estimated 3-20 minutes each. Broad searches (`show`, `FIX-`) give 200-440 hits and would not. MIS-0091 is only caught indirectly, because the existing test stays true after the fix and the real defect was in a source file; the rule should name source files that decide the behaviour, not only tests, and a mechanical consumer/reverse-dependency check ("symbols of changed code, hits outside `touches`") does the same job faster for all three.
