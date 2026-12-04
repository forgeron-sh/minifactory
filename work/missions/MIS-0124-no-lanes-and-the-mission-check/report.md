# MIS-0124 report

Complete: 12 of 12 checklist lines covered, two with a caveat (lines 1 and 8, see below); format, lint and tests pass on b652640. The mission's `touches` missed files the removal needs: they are listed under "Files outside touches", each with why.

## What was built

**Milestone 1, the lane leaves.** `Lane` and `LaneError` are gone from `minifactory-model`; `Mission` has no `lane` field, and serde skips the key when an older snapshot holds it, so it reads and the next write leaves it out. The plan file, the `propose` action of `rules.toml`, `show` (plain, human and JSON), the live screen of `run`/`orchestrate`, the view (card pill, card foot, the `lane` filter of Missions, the ticket's lane row and its icon) and `run` (`--lane`, `resolve_lane`, the `{lane}` placeholder) lose it. `{lane}` now falls into the unknown-placeholder failure, a plan or a rule that names a lane is refused as an unknown key.

**Milestone 2, `minifactory check mission <MIS-ID> [--base <REV>]`.** `minifactory_model::mission_check` is the pure check: `parse_mission` reads the `+++` front matter's `touches` and counts the numbered items of `## Milestones`; `check` returns `Breach`es for a path outside `touches` (both sides of a rename; the mission's own folder is always inside), a listed milestone no commit names, a milestone whose first commit that changes code comes before any of its commits that changes a test (or has none), a milestone whose tests and all its code are one commit, a test removed or newly `#[ignore]`d across the changed Rust files taken together, and a `Cargo.lock` package with a `source` that the report's dependencies section does not name. `crates/minifactory-cli/src/check.rs` reads git (merge base, `diff --name-status -M`, `rev-list --no-merges`, `diff-tree` per commit, blobs at the base and the head) and the mission and `report.md` from `work/missions/<ID>-*/` at HEAD, prints one line per breach and exits 1, or prints nothing and exits 0.

**Milestone 3, the checks.** `.minifactory/checks.toml` gains `concurrency` (the store's `racing`, `concurren`, `race` and `lock::` tests and the CLI's `race::` tests, five times) and `mission` (runs `check mission "$MISSION"` when `MISSION` is set). `ci.yml` keeps its one job: the Scope step also outputs `mission`, read from a `claude/*` head branch that holds `mis-NNNN`; a "Concurrency, five times" step runs when the store or the CLI is in scope; a "Mission check" step runs `check mission "$MISSION" --base HEAD^1` when a mission is named, with a full checkout for such a branch so the milestone order can be read. `let_underscore_must_use` joins the workspace lints; it flagged eight sites, all in tests, each now says what it does with the result.

**Milestone 4, the instructions set (3.0.0).** `review-mission` is rewritten around DEC-0085: the reviewer reads, runs nothing, and goes through six reading items (DEC-0085's 1, 4 for assertions, 5, 6 for the licence, 7, 8; items 2, 3 and the removal half of 4 are the mission check's). `references/full-lane.md` is deleted. `write-mission`, its template, and the binary's `author.md` and `reviewer.md` lose the lane rules. `implement-mission` asks for `milestone N` in commit subjects and one run of `check mission`; the report format gains a Dependencies section. `work/FLOW.md` no longer cites DEC-0093: its three merge lines are two, on DEC-0064 and DEC-0099.

## Checklist, line by line

| Line | Proof | Result |
| --- | --- | --- |
| `git grep -n -i "lane" crates/ .claude/ …` returns only the compatibility read and its test | the command, on b652640 | Holds with a caveat: besides the compatibility read (`entity.rs:341`, the comment on the field) and its tests (`entity/tests.rs`, `store/tests/store/lanes.rs`), it hits the tests that prove the refusals (`run/tests.rs` `the_lane_is_an_unknown_placeholder`, `tests/cli/run.rs` `a_prompt_naming_the_lane_is_refused_like_any_unknown_placeholder`, `rule/tests.rs` `a_lane_is_an_unknown_key_in_propose`, `tests/cli/create.rs` the "a lane" case, `tests/cli/read.rs` the JSON has no `lane`), one older test of `view/saved_tests.rs` that uses `lane` as an unknown filter key, and three notebook fixtures under `tests/fixtures/notebook/`, which are dated records the notebook tests read. |
| A snapshot holding `lane = "full"` reads, the next write has no `lane` | `store::lanes::a_snapshot_with_a_lane_reads_and_the_next_write_has_none`; `entity::tests::a_mission_written_with_a_lane_reads_and_writes_back_without_it` | pass |
| `{lane}` refused by `run --dry-run` like any unknown placeholder | `cli::run::a_prompt_naming_the_lane_is_refused_like_any_unknown_placeholder`; `run::tests::the_lane_is_an_unknown_placeholder` | pass |
| fails naming the path outside `touches`, a rename included | `check_mission::a_file_outside_touches_is_named`, `check_mission::a_rename_whose_new_path_is_outside_touches_is_named`; model `a_file_outside_touches_is_named`, `a_rename_whose_new_path_is_outside_touches_is_named` | pass |
| fails naming the milestone when its first commit changes code and no test; passes tests first | `check_mission::a_milestone_whose_code_comes_before_its_tests_is_named_and_passes_the_other_way`; model `a_milestone_whose_first_commit_changes_code_and_no_test_is_named`, `a_milestone_squashed_into_one_commit_is_named` | pass |
| fails on a removed or ignored test, and on a new package the report does not name | `check_mission::a_removed_or_ignored_test_is_named`, `check_mission::an_added_package_needs_its_line_in_the_reports_dependencies`; model `a_removed_test_is_named`, `a_test_that_gains_ignore_is_named`, `an_added_package_the_report_does_not_name_is_named` | pass |
| exits 0 and prints nothing on a clean branch | `check_mission::a_branch_that_breaks_no_rule_passes_and_prints_nothing` | pass |
| CI runs `check mission` in its one job on a `claude/*` mission branch, and the concurrency loop when store or CLI is in scope, no new job | `.github/workflows/ci.yml` (steps "Scope", "Concurrency, five times", "Mission check") | Workflow written; the run on this pull request shows the concurrency step. This branch is `claude/project-thread-8kvfkh`, which names no mission, so the mission step is skipped here; its result on this branch is below, run by hand. |
| `git grep -n "DEC-0093" work/FLOW.md` hits nothing | the command | no output, exit 1 |
| `review-mission/SKILL.md` lists the reading checklist, says the reviewer runs nothing; `full-lane.md` gone | the file; `git ls-files .claude/skills/review-mission` | pass |
| repository checks pass, `CLAUDE.md` code rules hold | below | pass |
| report maps each line to its proof | this table | |

## Commands on b652640

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --no-fail-fast` | exit 0 in 353 s: model 739, store 441, CLI units 873, CLI end to end 1056 (1 ignored, as before), others 4 |
| concurrency filters, once | store 16 tests in 20 s, CLI `race::` 6 tests in 10 s; five runs about 2.5 min |
| `minifactory check mission MIS-0124 --base origin/main` | exit 1, the lines below |

The mission check on its own branch fails, and each line is expected:

- 22 paths outside `touches`: the files of the next section.
- `milestone 4: db40b7b changes code and no test of the milestone comes before it`: `instructions.rs` holds its tests in an inline `#[cfg(test)]` module, which the check counts as code (accepted limit below).
- 16 tests "removed": 6 tested the lane itself (`resolve_lane`, `--lane`, the lane in the prompt) and are gone with it; 10 were renamed because their name counted the lane among the fields (`…_three_fields_…` became `…_two_fields_…`, `…_four_fields_…` became `…_three_fields_…`, and so on). The check cannot tell a rename from a removal.

## Files outside touches

The mission asks for the lane to leave `show`, `run` and the view, and for the instructions version to be bumped, but its `touches` do not hold every file that needs. Each is the smallest change that compiles or keeps a test true:

- `crates/minifactory-cli/src/read.rs` (`show`'s lane row and JSON key), `orchestrate.rs` and `live.rs` (the `lane …` meta line of the run screen), `init.rs` (the commented `lane` of the `rules.toml` it writes), `help.rs` (`check` added to the repair list its test compares with clap).
- `crates/minifactory-cli/src/view/{pages,draw,icons,ticket_draw,views}.rs` and their tests `{views_tests,ticket_draw_tests,ticket_facts_tests,project_tests}.rs`: the card's lane, its pill, the `lane` filter, the ticket's lane row and `Icon::Lane`. MIS-0123 owns the view and plans the same removal (its checklist line on "no lane"); whichever merges second rebases.
- `crates/minifactory-model/src/{alert,question}/tests.rs`: `Action::Propose` lost its field; `alert/tests.rs` and `risk/tests.rs`: two `let _ =` sites the new lint flags.
- `crates/minifactory-cli/src/instructions.rs`, `instructions/{VERSION,CHANGELOG.md}`: the version bump of DEC-0011 that milestone 4 asks for; `instructions/EVALUATION.md` lost "same lane".
- `work/prompts/reviewer.md`: it pointed at `full-lane.md`, now deleted.

## Commits that changed tests

All changes to existing tests are setup or expected text that the removal makes false: the `--lane` arguments and the lane in plan and rule fixtures are gone; prompts no longer hold `{lane}`; the `show` row lists and the ticket's property rows drop the lane, so the ticket test that measured the Touches card's room gets one more row (7, `+6 more`); the view filter tests use `difficulty` where they used `lane`. Two orchestrator tests now use `{difficulty}` where they used `{lane}` to prove the same thing (a per-role value reaches the agent; the steward refuses a mission placeholder). No assertion about a remaining behaviour was weakened.

## Dependencies

None.

## Decisions where the mission left room

- Milestones are read from commit subjects: `milestone N` anywhere in the subject, any case, as this repository's coders already write. Merges are left out. A milestone fails when its first commit that changes code comes before any of its commits that changes a test, or has no test at all, so a first commit of docs or configuration opens no way around the rule (review finding 1); and when that code commit also holds its tests and all of its code (the squash of the accepted risk). A commit with tests and a stub of code passes when a later commit of the milestone changes code. A listed milestone no commit names fails too: without it a coder with no markers passes the rule.
- A test path is under a `tests/` directory, or `tests.rs`, `*_tests.rs`, `*_test.rs`. An inline `#[cfg(test)]` module counts as code; telling it apart needs the diff's hunks. Cost: a false failure like this branch's milestone 4.
- Removed and ignored tests are counted by name over the changed Rust files together, so a test moved between changed files is neither; a test written by a macro (`refuses!`) is not seen.
- A package counts as added when it has a `source` at the head and not at the base, so the workspace's own new crates (MIS-0125's) need no line. It is explained when its name stands as a word in the section whose heading says "dependenc".
- The mission and its report are read from `work/missions/<ID>-*/` at HEAD, since this repository keeps them as files (DEC-0001). The store of a project on Minifactory is not read: that comes with the GitHub flow of MIS-0127.
- CI names the mission from a `claude/*` head branch that holds `mis-NNNN`, as the mission says. No branch of this project does today; branches of future missions should carry it, or the step never runs.

## Fix round 1

A fresh one-pass review returned "to fix" with one finding and two questions; all three are taken.

- Finding 1, the order rule read the milestone's first commit, so a first commit with no code skipped it: it now reads the first commit that changes code. Tests: `code_before_tests_is_named_after_a_first_commit_with_no_code` (docs, then code, then tests; and code that never gets a test).
- Question 2, an attribute wrapped over several lines between `#[test]` and the `fn` hid the test: attributes are now read to their closing bracket. Test: `a_test_with_a_wrapped_attribute_is_still_seen`.
- Question 3, on a cold cache with only the CLI in scope the store's test binary was first built inside the 120 s timeout of the concurrency loop: the step now builds both binaries once before the loop.

## Not done, and why

- A CI run of the mission step: this branch names no mission. Shown by hand above instead.
- `implement-mission` and `review-mission` still cite DEC-0093 in places outside FLOW.md (the `notes/checks.md` record); the mission only asked for FLOW.md.

## Notebook candidates

- `check mission` cannot tell a renamed test from a removed one (`crates/minifactory-model/src/mission_check.rs`, `tests_lost`): a later version could pair a removed and an added name in the same file with the same body.
- Inline `#[cfg(test)]` modules count as code in the milestone rule (`kind_of`).
