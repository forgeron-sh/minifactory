+++
id = "MIS-0101"
title = "View: the Initiatives, Drives, Notebooks, Decisions and Questions pages, and the project selector"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0060", "DEC-0048", "DEC-0046", "DEC-0047", "DEC-0049", "DEC-0030"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0060-the-view-is-a-shell-of-pages.md",
  "work/decisions/DEC-0048-an-initiative-groups-missions.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "docs/prototypes/view-shell.py",
  "work/missions/MIS-0100-the-view-becomes-a-shell/report.md",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-cli/tests/cli/view.rs",
  "crates/minifactory-cli/tests/cli/overview.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

After MIS-0100 the view's shell has Home, Inbox, Missions and Sessions. This mission adds the other pages of DEC-0060 that show records, and the project selector:
- the Workshop page Initiatives (DEC-0048, built by MIS-0083 and done);
- the four Ledger pages: Drives, Notebooks, Decisions and Questions.

Each page lists every record of its kind in the Linear row form of DEC-0060, with its sidebar entry, count and key. The selector at the top of the sidebar reaches the other projects of `projects.toml`, read-only. Afterwards, every page of DEC-0060 but Settings exists.

## Scope

**Out of scope.**
- Tickets of these records: MIS-0102. Enter shows the existing detail screen (`show_in`), as in MIS-0100.
- Settings and its key `0`: MIS-0104.
- Saved views: MIS-0103.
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
     - initiatives: state glyph (DEC-0060's mapping of DEC-0048's statuses), id, title, a ten-cell progress bar and `done/total`, its missions read as `initiative show` reads them (exists, reuse);
     - drives: id, name, scope (project, initiative, mission or session, DEC-0047), state active or cleaned, last save;
     - notes of the types NTE, DEF, DBT, RSK, TRP and ALR (DEC-0046): id, type, status, scope, title, read as `minifactory notes` reads them (`notes.rs`, exists, reuse);
     - decisions: id, state, title;
     - questions: id, open or answered, a `blocking` pill when blocking (DEC-0049), its scope or mission, the question;
   - The sidebar counts:
     - all initiatives and all drives;
     - the notes not closed (statuses open, active, raised, acknowledged);
     - all decisions;
     - the open questions.
   - Unit tests on a seeded store: one record of every state of each kind.
2. **The pages drawn and reached.**
   - The sidebar gains the Initiatives entry under Workshop, and the Ledger section with its four entries, in DEC-0060's order. Their keys are `3` and `6` to `9`.
   - Each page lists its rows in the Linear form, newest first. Decisions are ordered by id, highest first.
   - The acts of DEC-0028 on a proposed decision (Decisions) and on an open question (Questions) work there, with their confirmation lines.
   - TestBackend tests at 120×40 and 170×40, and scripted-key tests for the acts.
3. **The project selector.**
   - The project's name at the top of the sidebar takes the focus from the sidebar (up from its first entry). A chevron then shows on its right.
   - Enter opens a list: the repository the view started in, then the projects of `projects.toml` (`overview/projects.rs`, exists, reuse).
   - Choosing another project shows its pages read-only: no act key bound, and the key line names the project and says read-only. Choosing the starting repository restores its acts.
   - A missing `projects.toml` lists only the starting repository, with one line naming the file's path.
   - An unreadable project is listed with `unreadable` and its error, and does not open.
   - A project opened from `view --all` shows no selector (DEC-0060): moving between projects there stays the overview's. Its key line says `q back`, not `q quit` (NB-0151).
   - The overview's Ctrl-C confirmation and its exit through a real terminal get a pty test, with the harness `tests/cli/view.rs` already uses for `view` (exists, reuse) (NB-0150).
   - Scripted-key tests on a temporary configuration directory.
4. **Guide.** The `view` paragraph names the new pages and the selector.

## Checklist

- [ ] Decisions in each state (proposed, accepted, superseded, rejected) are listed with their glyph and state, and the sidebar counts all four. Shown by a model test and a TestBackend test.
- [ ] Questions open and answered, blocking and not, are all listed, the blocking ones with their pill. The sidebar counts the open ones. Shown by a model test.
- [ ] Notes of each of the six types, in an open and a closed status each, are listed with their type and status; the sidebar counts the ones not closed. Shown by a model test.
- [ ] Drives of each scope (project, initiative, mission, session), active and cleaned, are listed with scope and state, shown by a model test.
- [ ] An initiative with two of four missions `Done` shows the progress bar half filled and `2/4`, shown by a TestBackend test.
- [ ] Keys `3`, `6`, `7`, `8` and `9` show Initiatives, Drives, Notebooks, Decisions and Questions, shown by a scripted-key test.
- [ ] `v` and `x` on a proposed decision on the Decisions page, and `a` on an open question on the Questions page, show the same confirmation lines as on Inbox and write the same records. Shown by scripted-key tests.
- [ ] From the selector, opening a second project from a `projects.toml` with two entries shows that project's missions, shown by a scripted-key test over two temporary repositories.
- [ ] In that project none of the act keys `a`, `v`, `x`, `u`, `d` and `h` writes anything. Shown by the same test.
- [ ] Coming back to the starting repository makes `v` on a draft mission confirm and act again, shown by the same test.
- [ ] Without `projects.toml`, the selector lists the starting repository and one line naming the expected path, shown by a scripted-key test.
- [ ] A project opened from `view --all` draws no selector, and its key line shows `q back`, shown by a TestBackend test (NB-0151).
- [ ] Through a pty, `view --all` answers Ctrl-C with its confirmation line, a second Ctrl-C ends it with code 0, and the terminal is restored, shown by a pty test (NB-0150).
- [ ] An unreadable entry in `projects.toml` is listed with `unreadable` and does not open on Enter, shown by a scripted-key test.
- [ ] MIS-0100's tests pass unmodified, apart from the sidebar's expected lines, which gain the new entries.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- NB-0150 and NB-0151 come to this mission by agreement with the session that hardens `run` (its MIS-0096 left them); mark both `fixed` in the report's notes.

- **Context.**
  - MIS-0100's report says how the pages' model and the shell were built: extend them, do not start another structure.
  - `read.rs` has `listed` for any kind (exists, reuse).
  - `notes.rs` lists notes of every type (exists). Expose a pure listing if the view needs one; `minifactory notes` keeps its output unchanged.
  - `overview/projects.rs` reads `projects.toml` (exists, reuse). `overview`'s opened project is the read-only pattern to follow.
- **Author's choices.**
  - The selector opens a project in place, inside the shell, rather than leaving for `view --all`'s screen, as DEC-0060 says.
  - Rows are newest first, so a long ledger shows what changed last.
- **Initiative states.** DEC-0048's statuses are `draft`, `active`, `done` and `abandoned`; the prototype's `planned` is `draft` (DEC-0060).
