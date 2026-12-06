# MIS-0201 report

Milestone 1 is a commit of tests, then the code, skills and the version bump. The mission was set `ready`.

## What was built

- `minifactory-model` `review::rereview`, pure: `block_status` reads each block of the previous brief as `fixed` only when every one of its proof tests ran and passed at the new head, and `not fixed` otherwise. `rereview_outcome` judges a finding against the fix diff (`FixDiff`): a finding asking to undo an earlier round (`Reround::undoes`) is dropped unless marked `security`, and a confirmed finding outside the fix diff becomes a `triage` ticket, never a block, even a security one.
- `review::document`: `ReviewDocument` renders `review.md` from the verified findings: verdict first, then earlier blocks on a re-review, blocks with trigger and proof, chores, coverage, then the tickets. A review with no finding says "No finding." in one line.
- The skills `review-contract`, `review-defects` and `verify-finding` with the do-not-flag list, and `review-mission` now says it keeps the lead's part and the shape of `review.md`. `write-fix-brief` and `apply-fixes` already existed and are unchanged.
- Instructions version 4.1.0 to 4.2.0, with its changelog entry.

## Checklist

- A new finding outside the fix diff becomes a ticket, and a finding asking to undo an earlier round is dropped unless security: `cargo test -p minifactory-model review::rereview_tests`, tests `a_new_finding_outside_the_fix_diff_becomes_a_ticket_and_does_not_block`, `a_finding_asking_to_undo_an_earlier_round_is_dropped`, `a_finding_asking_to_undo_an_earlier_round_is_kept_when_marked_security`, `a_security_finding_outside_the_fix_diff_still_does_not_block`.
- `review.md` starts with the verdict, then blocks with trigger and proof, chores and coverage; no finding is one line: `cargo test -p minifactory-model review::document_tests`, snapshot tests `a_review_with_no_finding_says_so_in_one_line` and `a_review_opens_on_the_verdict_then_blocks_with_trigger_and_proof_chores_and_coverage`.
- Local gates: `cargo fmt`, `cargo test -p minifactory-model review` (82 passed incl. 14 new), `cargo test -p minifactory-cli --test instructions_version`. Clippy and the full suite are left to the CI.

## Touches widened

Ely authorized widening the touches (message of 2026-12-05 21:43 UTC). Used for `instructions/VERSION` and `instructions/CHANGELOG.md` at the repository root, which the mission's touches only listed under `crates/minifactory-cli/instructions/**`, and for the work files of this mission.

`crates/minifactory-model/src/change/runs.rs` (one test initializer, `route: None`) was also touched: main no longer compiled its tests after a `route` field was added to `MissionEvent::ChecksPassed`. Two server test files (`checks.rs`, `ticket_follow.rs`) were also fixed for the same reason: main did not compile them after two merged PRs crossed (`refresh` lost an argument, `CodeBackend` gained three methods).

## Review round

One fix round after the one-pass review: the `_`-like catch-all arm in `rereview_outcome` now lists every `Outcome`.

## Not done, on purpose

- No session runs a finder or verifier: there is no runner yet (MIS-0167, MIS-0169), so the functions above are what the runner will call. Reading the proof test results from the checks, and the fix diff from git, is the runner's side.
- No steward changes (DEC-0114).
## Tests removed

- `the_version_is_4_1_0_and_its_changelog_entry_stands_above_4_0_0` in `crates/minifactory-cli/tests/instructions_version.rs`: renamed to `the_version_is_4_2_0_and_its_changelog_entry_stands_above_4_1_0` because the instructions version moved to 4.2.0; the assertions are the same ones on the new version.
