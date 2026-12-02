+++
id = "MIS-0076"
title = "View: the Initiatives, Drives, Notebooks, Decisions and Questions pages, and the project selector"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0046", "DEC-0047", "DEC-0030", "DEC-0004", "DEC-0005"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-the-view-is-a-shell-of-pages.md",
  "work/decisions/DEC-0047-initiatives-group-missions.md",
  "docs/prototypes/view-shell.py",
  "work/missions/MIS-0075-the-view-becomes-a-shell/report.md",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

After MIS-0075 the view's shell has Home, Inbox, Missions and Sessions. This mission adds the other pages of DEC-0046 that show records, and the project selector:
- the Workshop page Initiatives (DEC-0047, built by MIS-0074);
- the four Ledger pages: Drives, Notebooks, Decisions and Questions.

Each page lists every record of its kind in the Linear row form of DEC-0046, with its sidebar entry, count and key. The selector at the top of the sidebar reaches the other projects of `projects.toml`, read-only. Afterwards, every page of DEC-0046 but Settings exists.

## Scope

**Out of scope.**
- Tickets of these records: MIS-0077. Enter shows the existing detail screen (`show_in`), as in MIS-0075.
- Settings and its key `0`: MIS-0079.
- Saved views: MIS-0078.
- Acts on these pages beyond DEC-0028's. `v` and `x` on a proposed decision, and `a` on an open question, act from the Decisions and Questions pages as from Inbox. Nothing else is added.

**Accepted risks.**
- A project opened from the selector is read on each refresh, like `view --all`'s opened project. On a slow disk this slows refresh. Accepted, as DEC-0030 accepted it.

**Review focus.**
- Questions answered and open, and decisions in all four states, each with their glyph and the counts in the sidebar: milestone 1.
- The selector without `projects.toml`, with an unreadable project, and coming back to the starting repository with its acts: milestone 3.
- An act key on a project opened from the selector: milestone 3.

## Milestones

1. **The five pages' model, pure, tests first.**
   - Rows, from the store, for:
     - initiatives: state glyph, id, title, a ten-cell progress bar and `done/total` (DEC-0047's derived state, MIS-0074, exists, reuse);
     - drives: id, name, scope, state active or cleaned, last save;
     - notebook notes: id, status, kind, file, title, read as `minifactory notebook` reads them, with the `kind` of each note's front matter;
     - decisions: id, state, title;
     - questions: id, open or answered, its mission, the question.
   - The sidebar counts:
     - all initiatives and all drives;
     - the open notes;
     - all decisions;
     - the open questions.
   - Unit tests on a seeded store: one record of every state of each kind.
2. **The pages drawn and reached.**
   - The sidebar gains the Initiatives entry under Workshop, and the Ledger section with its four entries, in DEC-0046's order. Their keys are `3` and `6` to `9`.
   - Each page lists its rows in the Linear form, newest first. Decisions are ordered by id, highest first.
   - The acts of DEC-0028 on a proposed decision (Decisions) and on an open question (Questions) work there, with their confirmation lines.
   - TestBackend tests at 120×40 and 170×40, and scripted-key tests for the acts.
3. **The project selector.**
   - The project's name at the top of the sidebar takes the focus from the sidebar (up from its first entry). A chevron then shows on its right.
   - Enter opens a list: the repository the view started in, then the projects of `projects.toml` (`overview/projects.rs`, exists, reuse).
   - Choosing another project shows its pages read-only: no act key bound, and the key line names the project and says read-only. Choosing the starting repository restores its acts.
   - A missing `projects.toml` lists only the starting repository, with one line naming the file's path.
   - An unreadable project is listed with `unreadable` and its error, and does not open.
   - A project opened from `view --all` shows no selector (DEC-0046): moving between projects there stays the overview's.
   - Scripted-key tests on a temporary configuration directory.
4. **Guide.** The `view` paragraph names the new pages and the selector.

## Checklist

- [ ] Decisions in each state (proposed, accepted, superseded, rejected) are listed with their glyph and state, and the sidebar counts all four. Shown by a model test and a TestBackend test.
- [ ] Questions open and answered are both listed. The sidebar counts only the open ones. Shown by a model test.
- [ ] Notebook notes with status open, fixed and obsolete are listed with their status and kind. The sidebar counts the open ones. Shown by a model test.
- [ ] Drives of scope mission and shared, active and cleaned, are listed with scope and state, shown by a model test.
- [ ] An initiative with two of four missions `Done` shows the progress bar half filled and `2/4`, shown by a TestBackend test.
- [ ] Keys `3`, `6`, `7`, `8` and `9` show Initiatives, Drives, Notebooks, Decisions and Questions, shown by a scripted-key test.
- [ ] `v` and `x` on a proposed decision on the Decisions page, and `a` on an open question on the Questions page, show the same confirmation lines as on Inbox and write the same records. Shown by scripted-key tests.
- [ ] From the selector, opening a second project from a `projects.toml` with two entries shows that project's missions, shown by a scripted-key test over two temporary repositories.
- [ ] In that project none of the act keys `a`, `v`, `x`, `u`, `d` and `h` writes anything. Shown by the same test.
- [ ] Coming back to the starting repository makes `v` on a draft mission confirm and act again, shown by the same test.
- [ ] Without `projects.toml`, the selector lists the starting repository and one line naming the expected path, shown by a scripted-key test.
- [ ] A project opened from `view --all` draws no selector, shown by a TestBackend test.
- [ ] An unreadable entry in `projects.toml` is listed with `unreadable` and does not open on Enter, shown by a scripted-key test.
- [ ] MIS-0075's tests pass unmodified, apart from the sidebar's expected lines, which gain the new entries.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **Context.**
  - MIS-0075's report says how the pages' model and the shell were built: extend them, do not start another structure.
  - `read.rs` has `listed` for any kind (exists, reuse).
  - `notebook.rs` reads the notes from the notebook drive (exists). A pure function over its notes may need to be exposed. Its output for `minifactory notebook` stays unchanged.
  - `overview/projects.rs` reads `projects.toml` (exists, reuse). `overview`'s opened project is the read-only pattern to follow.
- **Author's choices.**
  - The selector opens a project in place, inside the shell, rather than leaving for `view --all`'s screen, as DEC-0046 says.
  - Rows are newest first, so a long ledger shows what changed last.
- **Stop condition.** If MIS-0074 is not merged, stop: the Initiatives page needs its record.
