+++
id = "MIS-0065"
title = "What the human and agents read: each mission counted once, view opens on a row, plain list rows carry their detail (DEC-0043), plain live screen on a dumb terminal, clearer release refusal, guide without merge"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0043", "DEC-0041", "DEC-0040", "DEC-0042", "DEC-0025", "DEC-0027"]
context = ["CLAUDE.md", "work/decisions/DEC-0043-plain-list-rows-carry-their-detail.md", "work/decisions/DEC-0041-each-reader-gets-its-own-output.md", "work/notebook/NB-0194-status-counts-a-running-mission-as-queued.md", "work/notebook/NB-0202-a-running-mission-is-listed-twice-in-view.md", "work/notebook/NB-0204-view-opens-with-nothing-selected.md", "work/notebook/NB-0196-plain-list-rows-lost-their-detail.md", "work/notebook/NB-0198-term-dumb-still-gets-the-live-redraw.md", "work/notebook/NB-0209-release-refusal-on-a-mission-not-held.md", "work/notebook/NB-0210-the-guide-still-presents-minifactory-merge.md", "crates/minifactory-cli/src/status.rs", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-cli/src/view/app.rs", "crates/minifactory-cli/src/shown.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/live.rs", "crates/minifactory-cli/src/form.rs", "crates/minifactory-cli/src/mission.rs"]
touches = [
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/form.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/ui.rs",
  "crates/minifactory-cli/tests/cli/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Six defects of what the human and agents read, all found in reviews or in the demo of 2026-12-01, each small. On 2026-12-01 the human ruled on the two that change what is shown: a mission is shown and counted once, under RUNNING while it runs (NB-0194, NB-0202); plain list rows carry their detail as DEC-0043 (accepted) says (NB-0196). Do not touch `run.rs`, `logs.rs` or the store: two other missions change them at the same time.

## Milestones

1. **Each mission once.** A mission with a live session, or in `running` or `review`, is under RUNNING in `view` and counted as running in `status` and `view --all`, never also as queued; QUEUED holds only what the queue will take next and is not running. One function decides it, used by all three. Tests on the model and on `status` output (one running mission: `1 running · 0 queued`).

2. **View opens on a row.** `view` opens with the first row of the first section that has one selected (NB-0204), and keeps a selection when the selected row leaves its section. Tests.

3. **Plain list rows (DEC-0043).** For each type that has a detail in its human row or JSON object (at least drive, session, question; check every type `list` shows), fix the list of fields and their order, print every field (`-` when empty, no space in a value), title last. List the fields per type in the guide under "Reading Minifactory from an agent". Restore the host assertions MIS-0062 dropped in the session tests. Tests per type, including an empty field and a host name with a space.

4. **Plain live screen on a dumb terminal.** With `TERM=dumb`, the live screen of `run` and `orchestrate` takes the plain form (no cursor movement), as when stdout is not a terminal (NB-0198). A test.

5. **Release refusal.** `mission release` on a mission that is not held says so: `<MIS-ID> is <state>, not held: there is nothing to release`, and its next step is `minifactory run <MIS-ID>` for an open mission or `minifactory show <MIS-ID>` otherwise (NB-0209). Tests in the three forms.

6. **Guide.** `docs/getting-started.md` no longer presents `minifactory merge` as a step (NB-0210): `run` merges, and a conflict opens a merge round (DEC-0042); the list of commands matches DEC-0040's circles.

## Checklist

- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing each NB it fixes.

## Scope

- Out of scope: new keys or commands, the JSON form (unchanged), `run`, `logs`, the store.
- Review focus: milestone 1's single rule across status, view and view --all; milestone 3's field lists against the human rows and JSON.
