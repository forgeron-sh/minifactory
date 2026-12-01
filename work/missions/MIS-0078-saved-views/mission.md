+++
id = "MIS-0078"
title = "View: saved views as tabs on every page with rows, defaults and the human's own, kept in views.toml"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0048", "DEC-0046", "DEC-0013", "DEC-0028"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0048-saved-views-in-the-view.md",
  "docs/prototypes/view-shell.py",
  "work/missions/MIS-0077-records-open-as-tickets/report.md",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

DEC-0048 gives each page with rows a row of tabs, one per saved view, under the title bar. Those pages are Initiatives, Missions, Sessions, Drives, Notebooks, Decisions and Questions.
- The defaults are fixed.
- The human adds, edits and deletes their own with `n`, `e` and `d`, in a small editor.
- The human's views are kept per user in `views.toml`, next to `agent.toml`.

Today the pages show every row. After this mission, the human filters each page by a tab, and their views come back at the next start.

## Scope

**Out of scope.**
- Sorting, grouping, or views over several pages: DEC-0048 has none.
- `view.toml` and its settings: MIS-0079. This mission writes only `views.toml`.
- Sharing views between users or syncing them: DEC-0048 keeps them per user.

**Accepted risks.**
- Two views running at once on one machine both rewrite `views.toml` whole. The last save wins. Accepted: views are a convenience, not a record of the work.

**Review focus.**
- A `views.toml` that does not parse, or names an unknown page, field or value: milestone 3.
- The three cases where nothing is written: `--read-only`, a read-only project, a path inside the working tree. Milestone 3.
- `D` and its confirmation, and `d` left to DEC-0028: milestone 2.
- The filter applied to a board's columns, not only to the list: milestone 1.

## Milestones

1. **Filters and default views, pure, tests first.**
   - A view is a name and, per field, a set of allowed values. A row is kept when every field with a set has its value in the set.
   - The fields per page and the default views are DEC-0048's two tables. "Needs you" is the rule of `status`.
   - Unit tests: each default view of each page on a seeded snapshot, and a board's columns filtered.
2. **Tabs and the editor.**
   - The tabs row, a blank row under the title bar: each view with its count, the current one highlighted, the human's in the accent colour.
   - On its right: `[ ] view   n new   e edit   D delete`.
   - `]`, `f` and `[` move between views, and the selection returns to the first row.
   - The editor card, as DEC-0048 describes it:
     - `n` starts it, and `e` edits one of the human's views or copies a default as `<name> copy`;
     - `D` deletes one of the human's views after DEC-0048's confirmation line, or refuses on a default with DEC-0048's line;
     - an empty or duplicate name is refused on the card.
   - `d` keeps DEC-0028's meaning only.
   - Scripted-key tests.
3. **views.toml.**
   - The file sits in the directory of `agent.toml`, found with the same function (exists, reuse), on Linux, macOS and Windows.
   - It is read at start and written whole after each save or delete, through a temporary file renamed over it.
   - A missing file means no views of the human's own. A file that does not parse, or names an unknown page, field or value, is refused whole: the defaults show, the status line names the file and the first entry at fault, and `n`, `e` and `D` refuse with the same line.
   - Nothing is written, and `n`, `e` and `D` refuse with one line, with `--read-only`, in a project opened from `view --all` or from the selector, and when the file's path is inside the working tree (compared as `run` compares `agent.toml`'s, DEC-0033). In the last case the file is not read either.
   - Tests on a temporary configuration directory.
4. **Guide.** A few lines on views and `views.toml` in the `view` paragraph.

## Checklist

- [ ] The Decisions page shows the tabs All, Accepted, Pending, Expired and Rejected with their counts. Pending keeps only proposed decisions. Shown by a TestBackend test on a store with one decision per state.
- [ ] On the Missions board, the view Backlog leaves only Draft and Ready cards, in their columns, shown by a TestBackend test.
- [ ] `]` then `[` returns to the first view, and each move puts the selection on the first row, shown by a scripted-key test.
- [ ] `n`, typing a name, checking `accepted` and Enter adds a tab in the accent colour. `views.toml` then holds that view, in DEC-0048's format. Shown by a scripted-key test reading the file.
- [ ] Restarting the view on the same configuration directory shows that tab again, shown by a test.
- [ ] `e` on a default view creates `<name> copy` and leaves the default unchanged, shown by a scripted-key test.
- [ ] `D` on one of the human's views asks the confirmation line. `y` deletes it from the tabs and from `views.toml`. Any other key keeps it. Shown by a scripted-key test.
- [ ] `D` on a default view writes nothing and shows `a default view cannot be deleted: e makes an editable copy`, shown by a scripted-key test.
- [ ] An empty name, and the name of another view of the page, are refused on the editor card, and nothing is written. Shown by a scripted-key test.
- [ ] With a mission in `Problem` selected, `d` asks DEC-0028's confirmation for `mission resolve done`. With a draft mission selected, `d` does nothing. No view is deleted in either case. Shown by a scripted-key test.
- [ ] With `--read-only`, in a project opened from the selector, and with `XDG_CONFIG_HOME` inside the working tree, `n` and `D` refuse with one line and `views.toml` is not created or changed. In the last case a `views.toml` placed there is not shown. Shown by tests.
- [ ] A `views.toml` holding `page = "nope"`, and one that does not parse, each leave the defaults shown and the file byte for byte unchanged. The status line names the file. A save is then refused. Shown by tests.
- [ ] Without `views.toml`, the view starts with the defaults and creates no file until a save, shown by a test.
- [ ] `run` reads `agent.toml` unchanged: its tests pass unmodified.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **Context.**
  - `run.rs` holds `config_location` (exists), and `overview/projects.rs` its sibling for `projects.toml`. Put the views' path next to them with the same rules, sharing the code rather than copying it.
  - The prototype's `VIEW_FIELDS`, `DEFAULT_VIEWS`, `view_tabs`, `draw_editor` and `key_editor` are the reference.
- **Author's choices.**
  - The rename over a temporary file in the same directory makes each save atomic on the three systems, so a crash never leaves half a file.
- **Stop condition.** If a key DEC-0048 binds collides with a key bound since MIS-0077, stop and say so.
