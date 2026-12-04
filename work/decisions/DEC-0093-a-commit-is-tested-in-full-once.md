+++
id = "DEC-0093"
title = "A commit is tested in full once; the reviewer, the fixer and the orchestrator reuse the recorded result, and CI is the run of record of a merge"
status = "superseded"
superseded_by = ["DEC-0064", "DEC-0085"]
kind = "process"
+++

## Context

Measured on 2026-12-02 over MIS-0091, MIS-0095, MIS-0101, MIS-0102 and MIS-0103 (commit times, CI step times, `--report-time` on every test binary):

- One full run (`cargo test --workspace`) costs 1 907 s of test CPU: 1 135 s in the CLI end-to-end binary, 513 s in the binary's unit tests, 259 s in the store, under 1 s in the model. On the 4-core container that is about 8 minutes of wall time when one other agent runs, and up to 19 minutes when three do.
- The same head was run in full 4 to 5 times: by the coder at the end (and again for each rerun of the flaky NB-0304, because `cargo test` stops at the first failing binary and the model and store tests then need a second command), by the reviewer, by the orchestrator after the merge, and by CI on each push, 4 of 9 CI runs being cancelled by the next push.
- `implement-mission` also asks the coder to run "the crate's" tests after each milestone. For a change in `minifactory-cli` that is 1 600 tests, 3 to 4 times per mission.
- Over the three complete missions (253 minutes from launch to green CI), the coder's final checks took 58 minutes (23 %) and the reviews 45 minutes (18 %), most of both waiting on full runs.

The checks are not useless: they caught a CI-only failure (a missing git identity, MIS-0102) and the flaky test. They are repeated, not missing.

## Choice

1. **Coder and fixer, during the milestones.** After each milestone, the milestone's tests and the narrowest test modules of the files the milestone changed, selected by `cargo test` filters (for example `cargo test -p minifactory-cli --bin minifactory view::ticket_draw`, 6 s, where `view::` alone takes 104 s). Not the whole crate (353 s for `minifactory-cli`).
2. **Coder and fixer, at the end.** One full run on the final commit: `cargo fmt --check`, clippy with warnings denied, and `cargo test --workspace --no-fail-fast`. Its result is written to `notes/checks.md` in the mission folder: the commit, each command, the passed, failed and ignored counts per binary, the wall time. A failing test named in an open notebook note as flaky is rerun alone once, and both results are written. A commit that only adds or changes tests is followed by the test binaries it touched, not by a new full run.
3. **Reviewer.** When the reviewed head is the commit of `notes/checks.md`, the reviewer does not rerun the whole suite. It runs fmt and clippy, the tests the mission adds or changes, the old-code runs the review asks for, and its own attacks, and it reads `notes/checks.md`. It runs the whole suite when the head differs from that commit, when `notes/checks.md` is missing or incomplete, or when CI on that commit is red.
4. **Orchestrator.** After a merge with no conflict, no local test run: CI on the pushed head is the full run of the merge. After a merge with a conflict, the tests of every crate that holds a conflicted file, before the push. Bookkeeping (status, flow log, notebook) travels in the same push as the merge, one push per merged mission.
5. **CI** is the run of record of every merged head. A red CI on a merged head is the orchestrator's to fix before the next merge.

## Consequences

- `implement-mission`, `apply-fixes` and `review-mission` change; the instructions set takes a minor version (MIS-0111). `work/FLOW.md` and the prompts change (MIS-0112).
- A mission's report keeps mapping each checklist line to its proof; `notes/checks.md` becomes the proof of the two standard lines.
- Risk: a coder writes a `checks.md` for a commit it did not run. The reviewer still runs fmt, clippy and the mission's tests, and CI runs everything on the merged head, so a false record is caught before the next merge at the latest.
- Expected effect, measured by the spike of 2026-12-02 (`work/spikes/2026-12-02/SPK-DEC-0093-0097.md`): about 8 minutes less per mission on the coder's side (0 to 18), 5 to 7 on the reviewer's (its run falls from about 430 s to 12 to 142 s), and 7 minutes of machine time on the orchestrator's side. The gain comes from removing repeated full runs; filtering by module saves about 4 minutes per milestone only where the coder ran the whole crate.
- Measure: `work/flow-log.md` gains no column; the elapsed minutes per mission are compared before and after.
