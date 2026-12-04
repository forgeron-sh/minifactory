+++
id = "DEC-0061"
title = "Saved views: each page of the view has tabs of filters, fixed defaults and the human's own, kept per user in views.toml next to agent.toml"
status = "accepted"
amended_by = ["DEC-0082", "DEC-0084", "DEC-0085"]
kind = "architecture"
+++

## Context

In Linear, every list has tabs of saved views, such as "All", "Active" and "Backlog", and the human can add their own. The view's prototype (`docs/prototypes/view-shell.py`, DEC-0060) does the same on each page with a list. On 2026-12-01 the human asked for it, for example "for decisions, see all of them, the accepted ones, the expired ones and the pending ones", and delegated the decisions and their acceptance to the supervising agent. The page names, tab names and keys are the prototype's (DEC-0060); the fields and values are those of the model's decisions (DEC-0046 to DEC-0049), which are the authority on structure.

Minifactory writes nothing in the user's configuration directory today. `agent.toml` and `projects.toml` are only read (DEC-0013, DEC-0030).

## Choice

**Tabs.** A row of tabs sits under the title bar, after a blank row, on these pages of DEC-0060: Initiatives, Missions, Sessions, Drives, Notebooks, Decisions and Questions. Inbox has none: it is one list in the order of `status`, and Home has no rows of its own.
- Each tab is a view: a name and a filter. It shows its count of rows.
- The current tab is highlighted. A tab the human made is in the accent colour.
- The tabs are followed, on the right of the same row, by `[ ] view   n new   e edit   d delete`.
- `]` (or `f`) and `[` move to the next and the previous view, and the selection goes back to the first row.
- A board (missions, sessions) shows the same filter: a column keeps only the rows the view keeps.

**A filter** is, for some fields of the page, a set of allowed values. A row is kept when, for every field with a set, its value is in the set. A field without a set keeps everything.

| Page | Fields and values |
| --- | --- |
| Initiatives | state: draft, active, done, abandoned (DEC-0048) |
| Missions | state: draft, ready, running, review, done, problem, held, abandoned; lane: light, full; difficulty: low, medium, high |
| Sessions | state: running, waiting, ended, failed (the columns of DEC-0060); role: author, coder, reviewer, fixer, steward |
| Drives | scope: project, initiative, mission, session (DEC-0047); state: active, cleaned |
| Notebooks | type: note, defect, debt, risk, trap, alert; status: every status of DEC-0046's life cycles; scope: project, initiative, mission |
| Decisions | state: proposed, accepted, superseded, rejected |
| Questions | state: open, answered; blocking: yes, no (DEC-0049); asked by: author, coder, reviewer, fixer, steward, human |

**Default views**, the same for everyone, never deleted:

| Page | Views |
| --- | --- |
| Initiatives | All, Active (active), Planned (draft), Done (done) |
| Missions | All, Active (running, review), Backlog (draft, ready), Needs you (the missions `status` lists as waiting on the human), Done (done) |
| Sessions | All, Running, Waiting, Ended, Failed (one state each) |
| Drives | All, Active (active), Shared (scope project), Cleaned (cleaned) |
| Notebooks | All, Open (the statuses that are not closed: open, active, raised, acknowledged), Fixed (fixed) |
| Decisions | All, Accepted (accepted), Pending (proposed), Expired (superseded), Rejected (rejected) |
| Questions | All, Open (open), Answered (answered) |

"Needs you" is a fixed rule, not a field, and cannot be copied into a filter.

**The human's own views.**
- `n` opens the view editor, a small card in the middle of the screen. It has the view's name on one line, then each field of the page with its values, each value checked or not.
  - Up and down move.
  - Space checks or unchecks a value.
  - Typing on the name line edits the name.
  - Enter saves, Esc cancels.
  - An empty name, or the name of another view of the page, is refused on the card's last line.
- `e` on one of the human's views edits it.
- `e` on a default view opens a copy named `<name> copy`, saved as a new view of the human.
- `d` deletes one of the human's views, without confirmation, as the prototype does.
- `d` on a default view refuses with one line: `a default view cannot be deleted: e makes an editable copy`.
- `d` is also DEC-0028's act "resolve as done" on a mission in `Problem`. The act wins: while a mission in `Problem` is selected, `d` is that act, and the key line shows `d done` in place of `d delete`. With any other selection, `d` deletes the current view. This amends DEC-0028's "a key with no act for the selected item does nothing" for `d` only.

**Where they are kept.** `views.toml`, in the directory of `agent.toml` (DEC-0013), shared by all projects. It is the human's preference, not a record of the work: no ref, no sync.
- The view writes the file whole after each save or delete, through a temporary file renamed over it, so a crash never leaves half a file. It is the first file Minifactory writes in that directory, and the only one besides `view.toml` (DEC-0062).
- A missing file means no view of the human's own.
- As DEC-0030 does with `projects.toml`, the whole file is refused when it does not parse or names an unknown page, field or value. The view shows the defaults only, and says on its status line the file and the first entry at fault. It never rewrites a file it refused: `n`, `e` and `d` then refuse with the same line.
- **When the view writes nothing.** The view does not write `views.toml`, and `n`, `e` and `d` (on a view) refuse with one line, in these cases:
  - with `--read-only`;
  - in a project opened from `view --all` or from the selector, which are read-only (DEC-0028, DEC-0030);
  - when the file's path is inside the working tree of the repository the view opened, compared as DEC-0033 compares `agent.toml`'s path. The view then also reads no `views.toml`, so a file a session can write never shapes the human's screen.
  
  Moving between views (`[`, `]`, `f`) works in all three cases.

The format:

```toml
[[views]]
page = "decisions"
name = "Mine to read"
filter = { state = ["proposed", "accepted"] }
```

## Consequences

- The view's model gains filters as pure functions over rows, tested without a terminal.
- `n`, `e`, `[`, `]` and `f` are taken on the pages with tabs; DEC-0028's acts use none of them. `d` is shared with DEC-0028 as said above.
- Writing `views.toml` is not a write to the store or to the working tree. `view` stays out of DEC-0035's writing commands, and it never writes inside the working tree (DEC-0022, DEC-0033).
- No new dependency: the file is written with the standard library's rename.
- Views are per user, not per project, and not synced: they are a way of looking, not a record of the work.
