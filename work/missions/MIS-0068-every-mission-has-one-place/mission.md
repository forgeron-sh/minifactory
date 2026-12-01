+++
id = "MIS-0068"
title = "Every mission has exactly one place and one count in status, view and view --all, including the edge cases of NB-0214"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0041", "DEC-0040", "DEC-0027"]
context = ["CLAUDE.md", "work/notebook/NB-0214-edge-missions-listed-nowhere-or-twice.md", "work/notebook/NB-0215-the-review-mark-colour-is-not-asserted.md", "work/missions/MIS-0065-the-dashboard-counts-each-mission-once/review-2.md", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-cli/src/status.rs", "crates/minifactory-cli/src/overview.rs"]
touches = [
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-cli/tests/cli/status.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
  "crates/minifactory-cli/tests/cli/overview.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

MIS-0065 made one rule place and count missions in `status`, `view` and `view --all`. Its review found two kinds of mission the rule still gets wrong (NB-0214). The supervisor rules, on the human's delegation of 2026-12-01: **every open mission is in exactly one section, and every count is the number of missions in its section**. A mission goes to the first of these that applies:

1. **NEEDS YOU**: held, in problem, waiting on a question (whatever its state, `review` included), or `running` with no live session and no question (a coder that ended mid-way). It is counted as needing you, not as running.
2. **RUNNING**: has a live session that belongs to its current phase, or is in `running` or `review`.
3. **QUEUED**: what the queue would take, including a done mission whose merge is still to do.
4. **DONE**: done and merged, or abandoned.

A live session of a done and merged mission (a leftover or stale one) does not make it running: the mission stays under DONE, and its session row is not shown under RUNNING. Do not touch `run.rs` or the store: another mission changes them at the same time.

## Milestones

1. **The rule.** One function returns a mission's section by the order above, used by `status`, `view` and `view --all` for both placement and counts. Unit tests: one per case above, plus a review mission waiting on a question (NEEDS YOU), an orphan running mission (NEEDS YOU, not counted running), a done merged mission with a live leftover session (DONE only), a done mission with its merge to do (QUEUED only).

2. **The three screens agree.** An integration test builds one store holding every case of milestone 1, and checks that `status` (plain form), the `view` header and section titles (a rendering test), and `view --all` (plain form) give the same four counts, and that each mission's id appears in exactly one section.

3. **The review mark.** Restore an assertion on the colour of the review mark `◎` (warning) on a row that has it (NB-0215).

4. **Guide.** The `status` and `view` rows of the table in `docs/getting-started.md` state the rule above in two sentences, replacing the current wording.

## Checklist

- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0214 and NB-0215.

## Scope

- Out of scope: keys, acts, the JSON form, `run`, the store.
- Review focus: the single function and the three-screen test.
