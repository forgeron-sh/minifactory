+++
id = "MIS-0077"
title = "View: every record opens as a ticket over the dimmed page, with its tabs, its properties card and drives browsed as a tree"
status = "ready"
lane = "light"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0046", "DEC-0047", "DEC-0028", "DEC-0038", "DEC-0004"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-the-view-is-a-shell-of-pages.md",
  "docs/prototypes/view-shell.py",
  "work/missions/MIS-0076-the-ledger-pages-initiatives-and-projects/report.md",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/drive.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/logs/**",
  "crates/minifactory-cli/src/drive.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

After MIS-0076, Enter on any row shows the old detail screen, the text of `board` or `show`, inside the content frame. DEC-0046 replaces it with a ticket per kind:
- a large card over the page, which stays visible behind it, dimmed;
- a breadcrumb, the title, a properties card on the right, and tabs switched with Tab and Shift-Tab.

This mission builds the tickets of all seven kinds DEC-0046 lists: mission, session, drive, decision, question, initiative, and the notebook note, which shows its text like a decision. The acts of DEC-0028 work from the tickets.

## Scope

**Out of scope.**
- Editing a drive's files from the view: DEC-0028 keeps drives out of the view's acts.
- Saved views: MIS-0078.
- Themes: MIS-0079. The ticket's frame uses the fixed accent.
- New acts: none. `a` answers from the question ticket and from the mission ticket's question, as DEC-0046 says.

**Accepted risks.**
- The Live tab follows the session log of this machine only, as `logs --follow` does (DEC-0038). A session run elsewhere shows its kept log once it ends.

**Review focus.**
- The mission ticket's five tabs on a mission with sessions, a fix round and an open question: milestone 2.
- A drive tree with nested folders, an empty drive and a cleaned drive: milestone 3.
- Tab and Shift-Tab wrapping, and Esc from a file back to the tree, then to the page: milestones 2 and 3.
- 80×24, where the ticket's margins shrink to 1 and 0: milestone 1.

## Milestones

1. **The ticket's frame, tests first.**
   - Enter on a row or card of any page opens its ticket:
     - a card 4 columns from each side and 1 row from top and bottom, 1 and 0 below 100 columns, with the accent frame;
     - the page drawn behind it in the faint colour only;
     - a breadcrumb, the title with its state glyph, a rule;
     - the properties card on the right, its text column aligned on its widest glyph.
   - Esc closes it. Tickets stack when one opens another (a mission's session), and Esc closes the top one.
   - TestBackend tests at 80×24 and 170×40.
2. **Mission, session and initiative tickets.**
   - Mission tabs:
     - Overview: the body, the milestones with their boxes, the fix items, the open questions as selectable rows, and last the commands that act on the mission outside the view, as today's detail screen names them (DEC-0028);
     - Activity: the events of `minifactory log`, newest first;
     - Sessions: a small board of the four session columns, Enter opening a session ticket;
     - Live: the live session's log, followed while it runs;
     - Drive: the drive tree of milestone 3.
   - Its properties: state, lane, difficulty, model, round, initiative, branch, drive.
   - The session ticket: its log, as `logs` shows it, with role, host, start, duration and end in properties.
   - The initiative ticket: Overview with the body, and its progress in properties; Missions with its missions as rows, Enter opening their ticket.
   - The acts of DEC-0028 on the ticket's record: the mission acts on the mission ticket, and `a` on the open question selected in its Overview. Scripted-key tests, with two open questions.
3. **Drive, decision, question and note tickets.**
   - The drive ticket:
     - Files, a tree of the drive's last save, folders first. Enter opens or closes a folder, and on a file shows its text, scrollable, Esc returning to the tree.
     - History: the saves, each with its commit, the role that saved it, its moment and its message.
   - The decision and note tickets show their text.
   - The question ticket shows the question, the agent's proposals, and the answer or, when open, the answer line of `a`.
   - Tests on a seeded drive with a nested folder, on an empty drive and on a cleaned one, which says it is cleaned.
4. **Guide.** The `view` paragraph names tickets, Tab and Shift-Tab.

## Checklist

- [ ] Enter on a row of each of the seven kinds (mission, session, drive, decision, question, initiative, note) opens its ticket, with its title and state glyph on the first lines, shown by a scripted-key test per kind.
- [ ] At 170×40 the ticket's frame starts at column 4 and row 1 of the screen. At 80×24 it starts at column 1 and row 0. Shown by TestBackend tests.
- [ ] Behind an open ticket, the page's cells outside the card use only the faint colour, shown by a TestBackend test reading cell colours.
- [ ] On a mission ticket, Tab goes Overview, Activity, Sessions, Live, Drive, then Overview again. Shift-Tab goes the other way. Shown by a scripted-key test.
- [ ] The Activity tab lists the mission's events newest first, the same events `minifactory log MIS-ID` prints, shown by a test comparing both.
- [ ] Enter on a session in the mission's Sessions tab opens that session's ticket. Esc returns to the mission ticket, and Esc again to the page. Shown by a scripted-key test.
- [ ] The Live tab of a mission whose session is running shows lines appended to its log after the ticket opened, shown by a test that appends to a session log between two refreshes.
- [ ] On a drive with `a/b/c.txt` and `d.txt`, the Files tree shows `a` closed first. Enter on `a` shows `b`. Enter on `c.txt` shows its text. Esc returns to the tree. Shown by a scripted-key test.
- [ ] A cleaned drive's ticket says it is cleaned, and its History still lists its saves, shown by a test.
- [ ] On a mission with two open questions, `a` with the second selected in Overview answers the second, shown by a scripted-key test.
- [ ] The mission ticket's Overview ends with the same commands the detail screen named before this mission, shown by a TestBackend test.
- [ ] `v` on a draft mission's ticket and `a` on an open question's ticket show DEC-0028's confirmation lines and write the same records as from the pages, shown by scripted-key tests.
- [ ] With `--read-only`, the act keys `a`, `v`, `x`, `u`, `d` and `h` write nothing from any ticket, shown by a scripted-key test.
- [ ] `minifactory log`, `logs` and `drive` print unchanged: their existing tests pass unmodified.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **Context.**
  - The prototype's `ticket_*`, `mtab_*`, `browse` and `tree` functions are the reference for layout.
  - `read.rs`, `logs.rs` and `drive.rs` already read events, logs and drive contents (exist). Expose a pure reading where the view needs one, and keep the commands' output unchanged.
- **Author's choices.**
  - The notebook note shares the decision's ticket shape, its text only: DEC-0046 names no tabs for it.
  - The ticket draws over a faint page rather than a blank one, as the prototype does, so the human keeps their place.
- **Stop condition.** If reading a drive's last save needs restoring it to disk, stop and say so. The view must not write a drive (DEC-0028).
