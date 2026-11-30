+++
id = "MIS-0063"
title = "The full-screen view and view --all in the Forgeron look of DEC-0041"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0041", "DEC-0040", "DEC-0027", "DEC-0028", "DEC-0030", "DEC-0038"]
context = ["CLAUDE.md", "work/decisions/DEC-0041-each-reader-gets-its-own-output.md", "work/decisions/DEC-0027-the-terminal-view.md", "work/decisions/DEC-0028-the-view-acts-through-the-commands.md", "crates/minifactory-cli/src/view/app.rs", "crates/minifactory-cli/src/view/draw.rs", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-cli/src/ui.rs", "crates/minifactory-cli/src/form.rs"]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-cli/src/ui.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
  "crates/minifactory-cli/tests/cli/overview.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

MIS-0062 gave every one-shot command the human form of DEC-0041 (accepted); the full-screen `view` and `view --all` still draw their own words and colours. Bring them to the same look. The prototype of DEC-0041 (https://claude.ai/artifact/CALs8Cxub2bPiKkPdFNuXa, page "TUI Forgeron", artboard "view — tableau de bord") is the reference for the layout; you may not be able to open it, so this mission describes it. Where it and DEC-0041 disagree, the decision wins. What `view` shows and what its keys do does not change (DEC-0027, DEC-0028); only how it looks.

## Milestones

1. **One vocabulary.** `view` and `view --all` take the state marks, words and colours from `ui.rs` (the ones MIS-0062 made for the one-shot commands): `● running` and `◎ review` warning, `✓ done` success, `✗ problem` danger, `○ ready`, `◌ draft`, `‖ held`, `⊘ abandoned` plain, `◆` for what waits on the human. If `ui::mark` matches state names with a wildcard arm (NB-0200), make it an exhaustive match on the state enums while you are there. Colour follows `NO_COLOR` and `TERM=dumb` as in `form.rs`. Unit tests on the model's rows.

2. **The layout of the prototype.** Top line: the project name and branch on the left, the counts on the right (`● 1 running  ◆ 3 need you  ○ 1 queued  ✓ 1 done`). Left panel: sections `NEEDS YOU · n`, `RUNNING · n`, `QUEUED · n`, `DONE · n` (uppercase, secondary), each row a mark, an identifier column, the title, and a right column (an age, the turn, or a short hash); the selected row in reverse video. Right panel, for a mission: its identifier and title in bold, `● running · round 0 · full · medium · sonnet`, `MILESTONES n/m` with one row per milestone, `SESSIONS` with one row per session (mark, id, role, how it ended or `running`, duration), then `LIVE · SES-… ROLE` with the last lines of the running session's log (DEC-0038) in a panel, as many as fit, cut to the panel's width (NB-0190: count a wrapped line by its rows, or cut it). Panels separated by plain lines with square corners, no rounded borders. Bottom line: the key hints, keys in normal text and their words secondary (`↑↓ move  ⏎ open  l logs  a answer  v validate  h hold  / filter  ? help  q quit`), only the keys `view` really has; if it has no `l` or `/`, leave them out (do not add keys). Rendering tests on the drawing functions at 80×24 and 120×40, following the existing draw tests.

3. **`view --all`.** The same marks and colours for each project's line; the selected line in reverse video. Tests.

4. **Status of a mission without a session.** A mission whose state is `running` but has no live session (its coder ended mid-way) is shown under NEEDS YOU with `coder ended mid-way` and its `run` command, not under RUNNING (NB-0185). A test.

5. **Guide.** In `docs/getting-started.md`, the description of `view` and `view --all` matches the new look in a few lines; no screenshot.

## Checklist

- [ ] What `view` shows and its keys are unchanged, except milestone 4; DEC-0028's acts still go through the commands.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder.

## Out of scope

- New keys or acts, a filter, a logs pane of its own.
- One-shot commands (MIS-0062).
