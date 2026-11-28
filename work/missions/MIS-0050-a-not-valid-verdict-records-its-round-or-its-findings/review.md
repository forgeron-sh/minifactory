# MIS-0050 review

Reviewed head: `422c2419dbdfe0f4e08267dcedb4c239b9f4e843` (base `5b4a46bbb41029e8dd322b14c2a53053c410585e`). Lane full, difficulty high.

**Verdict: valid.** No blocking finding, no chore.

A `not valid` verdict that opens a round lists its fix items and the snapshot keeps them; a board whose open round lacks a listed item is refused naming it, through the model, the store and the binary, including from a clone; the verdict after round 3 keeps its findings and `log` prints them. Stored-before verdicts and snapshots read and write back unchanged, and the old binary reads what the new one writes.

## Commands (at `422c241`)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: all green. cli unit tests 278, `tests/cli` 251, store 290, the other binary suite 415 (1 ignored, not touched), plus 1 and 2 in the small suites; 0 failed.
- The four new tests of `tests/cli/review.rs`, appended to `tests/cli/review.rs` of base `5b4a46b` in a worktree outside the repository with its own build directory: 4 FAILED, the 6 existing ones pass.
- Concurrency tests five times (`store` `lock::`, `group::of_racing`, `allocate::`: 13 tests; `tests/cli` `race::`: 5 tests): all pass each time; 81 s (first, with build), then 63, 63, 64, 63 s.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Round lists its items in finding order, snapshot `round_fixes` equals it | `flow::tests::a_round_opening_group_lists_its_items_in_finding_order` (order FIX-0002, FIX-0001 kept); binary `a_round_records_its_fix_items_in_the_verdict_and_the_snapshot` | pass; binary test FAILS on base |
| `FixNotCreated`, `FixNotListed`, `FixListedTwice` through `apply` and `write_group`, refs and `count-objects` unchanged | `a_group_whose_verdict_and_new_items_differ_is_refused_and_changes_nothing`; store `group::a_group_whose_verdict_and_new_items_differ_is_refused_with_nothing_written` | pass |
| `valid` listing an item, findings outside problem, `FixesForFindings` | same model test (valid with a list, valid with findings, round-opening verdict with findings); `the_declaration_needs_as_many_items_as_findings_when_a_round_opens` (both cases) | pass |
| Stored-before verdict and snapshot read and write back identical; legacy round with a ref deleted reads | `a_verdict_stored_before_reads_back_with_empty_lists_and_writes_the_same_text`; store `unreadable::a_round_opened_before_the_verdict_listed_its_items_reads_with_one_ref_deleted` | pass |
| `MissingFix` naming FIX-0002 in running/pending, running/one done, review, held from review; another round | `a_listed_item_that_is_gone_is_named_whatever_the_state_of_the_round` (also done); `a_listed_item_of_another_round_is_missing_and_one_beyond_the_round_is_refused`; store `a_listed_item_whose_ref_is_deleted_stops_the_board_naming_it` | pass; see ruling below |
| Binary: `fix start`, `board`, `review valid` fail with one line naming FIX-0002, refs unchanged | `a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it`, `a_fix_item_deleted_after_the_review_was_requested_stops_the_verdict` | pass; both FAIL on base |
| Unreadable listed item still reads and still blocks; existing NB-0023 tests unchanged but for literals | `an_unreadable_listed_item_is_not_missing_and_an_empty_list_checks_nothing`, store `a_listed_item_whose_ref_cannot_be_read_still_lets_the_board_read`; diff of `unreadable.rs` and `tests/cli/review.rs` | pass; only `NotValid` literals changed in the first, the second only appended to |
| Last verdict keeps findings, opens no round, allocates nothing; `log` text and JSON; rounds 1–3 carry `fixes` only | `the_verdict_after_the_last_round_keeps_the_findings_and_opens_nothing`; binary `the_verdict_after_the_last_round_keeps_the_findings_for_log` (counter ref compared) | pass; binary test FAILS on base |
| `log` unchanged for other events and stored-before JSON | existing `log` tests untouched and green; my attack: a round written by the base binary gives byte-identical `log` and `log --json` from both binaries | pass |
| fmt, clippy, tests, code rules | above; read of the diff | pass |
| Report maps lines to tests | `report.md` | yes, without outputs pasted; the counts are here |

## Deviations the coder reports

- **One commit, tests written alongside the code.** The milestones say "tests first". Not a block: no checklist line is false, and the type change of `Declaration::NotValid` and `MissionEvent::Verdict` means no new model or store test compiles on the base, so a tests-only commit could not have been run either. What NB-0018 asks for is covered by my run above: the four binary tests that carry the behaviour fail on the base binary.
- **No run against the old code.** Done here for the binary tests (4 FAILED on base). The model and store tests cannot compile on the base; the store's deletion case is the same behaviour as binary test (b), which fails on base.
- **Another round tested with a lower round.** Accepted. Milestone 2 says FIX-0002 with round 2 on a round-1 board "is refused too": it is, by `SnapshotIssue::FixRoundNotOpened`, which `from_read` checks before any flow issue, and the test asserts it. The checklist's "a listed item read with another round is refused the same way" holds with FIX-0002 read with round 1 on a round-2 board, which gives `MissingFix`. Making the higher round give `MissingFix` would mean reordering the snapshot checks, outside what the mission asks.

## What I tried to break

From a worktree of `422c241` outside the repository, with its own build directory, in a scratch test file using the binary and the store API (not committed):

- **Deleted listed item, from a clone (review focus 1).** Round of two opened in repo A; cloned with `refs/minifactory/*` fetched; `git update-ref -d` of FIX-0002 in the clone. `fix start FIX-0001` and `board MIS-0001` exit 1 with `MIS-0001 is at round 1 but FIX-0002 of that round is missing`, refs unchanged. `inbox` still runs. Held.
- **Concurrent verdicts.** Two threads run `review not-valid` with two findings each on the same mission in review, three times: exactly one succeeds each time, `round_fixes` is `["FIX-0001","FIX-0002"]` and `board` reads. Held.
- **Hand-built groups through `Store::write_group` (review focus 4 and 5).** Valid verdict with findings and round-opening verdict with findings: `FindingsOutsideProblem`; listed item of another mission: `OtherMission`; listed item with round 2: `RoundOutOfSequence`; a verdict listing nothing and creating nothing: `a round needs at least one item`. Refs unchanged each time. Held.
- **Stored-before data (review focus 3).** Round opened by the base binary, then read by the new one: `show --json` has no `round_fixes`, `log` and `log --json` byte-identical between the two binaries; with FIX-0002 deleted the board reads (DEC-0031's accepted weaker check) and, once FIX-0001 is fixed, the mission goes to review. The base binary reads a round written by the new one (`board` exit 0). Held, as the mission says.
- **Broken, not deleted, listed item (review focus 2).** Read: `read_board` passes `unreadable_items` only when a listed id is absent; `break_latest` on FIX-0002 lets the board read with one item (new store test), and every existing NB-0023 test is unchanged but for literals. Held.
- **Code rules.** No `unwrap`, panic or `#[allow]` outside tests. `read_board`'s `Some(_) | None => None` on `Named` keeps only fix names, the safe answer for any other variant, as `unreadable_items` already does with `let ... else`.

## Process checks

- Every touched file is in `touches`; `report.md` is the mission's own.
- No dependency added (`Cargo.toml` and `Cargo.lock` unchanged).
- Changed existing tests: `Declaration::NotValid`, `MissionEvent::Verdict` and `MissionSnapshot` literals, through `not_valid(items)` helpers. `rounds_are_numbered_in_sequence` and `a_fix_item_belongs_to_the_mission` now build the group by hand because `declare` numbers the round and sets the mission itself; same refusal asserted, not weakened. `a_not_valid_verdict_opens_a_fix_round`, `a_refusal_after_the_third_round_ends_in_problem` and `a_fourth_round_is_refused` gain the new fields in their expected values. `mission_history` in store `common.rs` lists FIX-0001 so it matches what `declare` writes; the legacy test replaces that verdict. No assertion weakened.
- Tests not committed before code: see Deviations.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0050 review 1, note 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "422c241"
kind = "question"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

With a listed fix item's ref deleted, `minifactory show MIS-0001` exits 0 and prints the mission at round 1 with no word of the missing item, while `board` and every advancing write refuse naming it (scratch test, clone with FIX-0002 deleted). The human sent to `show` by the `fix:` hint of the `board` error sees nothing wrong there. Out of this mission's scope (`show` is not touched).

A later mission could have `show` of a mission read the board, or print the listed items absent from the store; small.
```

## Notebook upkeep

- NB-0033: propose `fixed` by `422c241`.
- NB-0039: stays open for its actor half; its findings half is done by `422c241`.
- NB-0023: unchanged, its tests pass.
