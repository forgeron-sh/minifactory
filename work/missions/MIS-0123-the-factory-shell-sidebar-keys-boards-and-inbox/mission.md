+++
id = "MIS-0123"
title = "View: the factory shell (sidebar in Knowledge, Discovery, Build, Factory; the keys of DEC-0082; boards on every state page; the Inbox order; Preferences)"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0076", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084", "DEC-0074", "DEC-0085"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0076-the-sidebar-knowledge-discovery-build-factory.md",
  "work/decisions/DEC-0082-the-factory-prototype-is-the-reference-for-the-view.md",
  "work/decisions/DEC-0081-boards-titled-sections-and-framed-files.md",
  "work/decisions/DEC-0083-what-the-inbox-holds.md",
  "work/decisions/DEC-0084-record-tabs-and-saved-views-of-every-page.md",
  "docs/prototypes/factory-shell.py",
  "docs/prototypes/factory-shell.md",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/tests/**/view*.rs",
  "crates/minifactory-cli/tests/**/status*.rs",
]
drives = []
+++

## Objective

The view still has the Workshop and Ledger sections of DEC-0060, as amended by the view decision PR #100 brought, with Notes, a Project page on `0` and Settings on `,`. After this mission it has the shell every later page plugs into: the sidebar of DEC-0076 in its order and with its keys, the browsing and act keys of DEC-0082 as one table the pages fill, a board on every page whose records move through states with `t` to switch to a list (DEC-0081), the Inbox in the order of DEC-0083 (with `minifactory status` in the same order), and DEC-0062's Settings renamed Preferences at the bottom of the sidebar (DEC-0074). The pages whose records do not exist yet are not shown: each later mission adds its page to the table this one sets up. `docs/prototypes/factory-shell.py` is the reference for words, glyphs, colours, keys and order (DEC-0082).

This is the first mission of the wave that implements DEC-0063 to DEC-0092. It starts from `main` once PR #100 is merged.

## Scope

**Out of scope.**
- The records of the new pages (initiatives, deliveries, tickets, Product, Architecture, shaping, research, sketches, bench, checks, releases, production, health, cost, factory settings): each comes with the mission that builds its records, which adds its page to the sidebar table and its act keys to the act table.
- The Project page of the PR #100 view decision: DEC-0076 gives `0` to Cost and has no Project page. Its facts (authority, unsent writes, role launch) move to the warning line under the project row, which stays, and to the factory Settings mission (MIS-0128) for the agents. The page itself is removed here.
- Any change to the CLI commands an act runs.

**Accepted risks.**
- Until the later missions land, some keys of DEC-0076 (`3`, `4`, `5`, `6`, `8`, `9`, `0`) open nothing and say on the key line that the page is not built yet. Accepted: the alternative is placeholder pages that show nothing true.

**Review focus.**
- A key bound both to moving and to an act (DEC-0082: a key an act needs is never reused for moving): milestone 2.
- `--read-only` binding an act key: milestone 2.
- The Inbox and `status` disagreeing on order or count: milestone 3.
- A saved view with a record off the board shown as a board: milestone 4.

## Milestones

Each milestone is a commit, tests first.

1. **The sidebar of DEC-0076.** Sections, order, blank rows that go first when the terminal is short, the project row above Home with the picker on Enter or Right, the ticket type pages shown only while Tickets or one of them is open, Preferences at the bottom. A page is declared once (name, section, key, icon, count, built or not) and the sidebar, the keys and the help read that declaration. Notebooks, Questions, Notes and the Project page are gone.
2. **Keys.** The browsing keys of DEC-0082 (`<`, Left to the sidebar, Tab and Shift-Tab for saved views and sections, `t`, `n`/`e`/`d`, Enter, Esc, `?`, `q`), and one act table keyed by record kind and state that pages fill. A key outside the table, or in another state, does nothing and says so on the key line. `--read-only` binds no act. `r` refreshes except where the act table binds it.
3. **The Inbox and `status`.** One ordering function used by both, with the twelve kinds of DEC-0083 in order, oldest first within a kind. The kinds this repository does not have yet are empty, not stubbed with fake data. The sidebar count is the number of distinct records.
4. **Boards, titled sections, figures and frames.** The board of DEC-0081 as one widget: a column per state with glyph, name and count, cards with id, age, title, a line of what waits and a faint context line. `t` switches to a list and the choice is kept per page in `view.toml`. A saved view with any record off the board shows as a list. The titled block, the frameless figure row, solid chart cells, the one-row top margin and the framed file are shared drawing functions the later pages use. Missions and Sessions use the board as DEC-0084 gives their views, without any lane pill or filter (DEC-0085).

## Checklist

- [ ] The sidebar lists, in this order, Home, Inbox, a blank row, then the built pages of DEC-0076's table by section, and Preferences last, shown by a draw test at 120x40 and at a height where the blank rows are dropped.
- [ ] Keys `1` and `2` open Home and Inbox, `7` opens Missions; a key of a page not built yet opens nothing and the key line says so, shown by a key test per key `1` to `0`.
- [ ] No page named Notebooks, Questions, Notes or Project exists, shown by a test over the page declaration.
- [ ] Tab and Shift-Tab move between saved views on Missions and Sessions, and `<` moves the focus between sidebar and content, shown by key tests; `[`, `]` and `f` no longer change the view.
- [ ] An act key pressed on a record in a state the act table does not list does nothing to the store and the key line names why, for Mission `v` on a running mission and `h` on a done one, shown by tests that read the store after.
- [ ] Under `--read-only`, every act key of the act table does nothing, shown by one test that walks the table.
- [ ] `minifactory status` and the Inbox list the same records in the same order on a store holding a held mission, a draft mission and a mission at the `human` gate, shown by one test comparing the two.
- [ ] `t` switches Missions between board and list, the choice survives a restart through `view.toml`, and the Done view (records off the board) is drawn as a list, shown by tests.
- [ ] No mission card or filter shows a lane, shown by a draw test of a card whose snapshot still holds a lane.
- [ ] Preferences opens from the bottom of the sidebar and holds theme, motion, backdrop and icons as DEC-0062's Settings did, shown by the existing settings tests renamed.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The prototype is Python and draws everything; copy its words and order, not its structure. Where the prototype and an accepted decision disagree on structure, the decision wins and you say so in the report.
- Exists, reuse: the board of Missions and Sessions, `saved.rs` and `views.rs` for saved views, `look.rs` and `theme.rs`, the ticket overlay. The settings page of PR #100 becomes Preferences; keep its file history with a move.
- Many existing view tests will be false: list them by file with their new expected result in the report, as the PR #100 decision on the tests a mission makes false asks (searches to run: `git grep -n "Notes\|Notebook\|Ledger\|Workshop\|Project" crates/minifactory-cli/src/view`).
- Stop if keeping `status` in the Inbox order needs a change outside `status.rs` and the view.
