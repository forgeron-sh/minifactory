+++
id = "MIS-0073"
title = "The run screen shows every phase of the mission from the start, with its state, also when run resumes"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0041", "DEC-0040", "DEC-0042"]
context = ["CLAUDE.md", "work/decisions/DEC-0041-each-reader-gets-its-own-output.md", "crates/minifactory-cli/src/live.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/run.rs", "work/missions/MIS-0072-a-coder-after-a-reviewer-gets-a-writable-drive/report.md"]
touches = [
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/tests/cli/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The human asked on 2026-12-01: when `run` resumes a mission, show the phases already done too, so the screen always shows every phase with its state. Today the live screen shows only the phases of the current call, plus `○ reviewer`, `○ checks`, `○ merge` (MIS-0072): after `run MIS-0001 --step` (the coder), a later `run MIS-0001` shows the reviewer onwards and the coder is gone.

The supervisor rules, on the human's delegation: in the human form, the screen opens with every session the mission has recorded, oldest first, each as a line like the ones `run` draws today (`✓ coder SES-0004 58s`, `✗ coder SES-0015 21s waiting`, a mark per how it ended, its duration from its recorded start and end), followed by the phases of this call and the pending ones. Merge rounds and fix rounds appear as their sessions do, in order; the meta line already says the round. A merge done before this call shows as `✓ merge`. Nothing else changes: the plain and JSON forms print what this call does, as today; `orchestrate` gets the same screen per mission.

## Milestones

1. **The history.** A function builds the past phase lines of a mission from its recorded sessions (role, id, how it ended, duration), with unit tests: no session; coder done; coder, reviewer, fixer, reviewer; a merge round; a session still live (it is the running line, not a past one); a session that ended waiting on a question.

2. **The screen opens with it.** `run` and `run --step` and `orchestrate`, in the human form, draw the history first, then this call's phases, then the pending ones. Unit tests on the frames, and a test of the resumed case: `run --step` for the coder, then `run`, whose first frame holds the coder's `✓` line.

3. **Guide.** One sentence in the `run` paragraph of `docs/getting-started.md`.

## Checklist

- [ ] The plain and JSON forms are unchanged: their existing tests pass unmodified.
- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the cli tests run once as an unprivileged user if the environment allows (MIS-0072's CI failure came from root ignoring permissions).
- [ ] `report.md` in this folder.

## Scope

- Out of scope: the view, the plain form, sessions of other missions.
- Review focus: the order of the lines, and that a live session is not drawn twice.
