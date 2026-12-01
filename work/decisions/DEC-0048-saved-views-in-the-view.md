+++
id = "DEC-0048"
title = "Saved views: each page of the view has tabs of filters, fixed defaults and the human's own, kept per user in views.toml next to agent.toml"
status = "accepted"
kind = "architecture"
+++

## Context

In Linear, every list has tabs of saved views, such as "All", "Active" and "Backlog", and the human can add their own. The view's prototype (`docs/prototypes/view-shell.py`, DEC-0046) does the same on each page with a list. On 2026-12-01 the human asked for it, for example "for decisions, see all of them, the accepted ones, the expired ones and the pending ones", and delegated the decisions and their acceptance to the supervising agent.

Minifactory writes nothing in the user's configuration directory today. `agent.toml` and `projects.toml` are only read (DEC-0013, DEC-0030).

## Choice

**Tabs.** On every page of DEC-0046 with rows, a row of tabs sits under the title bar, after a blank row. These pages are Initiatives, Missions, Sessions, Drives, Notebooks, Decisions and Questions.
- Each tab is a view: a name and a filter. It shows its count of rows.
- The current tab is highlighted. A tab the human made is in the accent colour.
- The tabs are followed, on the right of the same row, by `[ ] view   n new   e edit   d delete`.
- `]` (or `f`) and `[` move to the next and the previous view, and the selection goes back to the first row.
- A board (missions, sessions) shows the same filter: a column keeps only the rows the view keeps.

**A filter** is, for some fields of the page, a set of allowed values. A row is kept when, for every field with a set, its value is in the set. A field without a set keeps everything.

| Page | Fields and values |
| --- | --- |
| Initiatives | state: planned, active, done |
| Missions | state: draft, ready, running, review, done, problem, held, abandoned; lane: light, full; difficulty: low, medium, high |
| Sessions | state: running, waiting, ended, failed (the columns of DEC-0046); role: coder, reviewer, fixer |
| Drives | scope: mission, shared; state: active, cleaned |
| Notebooks | state: open, fixed, obsolete; kind: the `kind` values found in the notes |
| Decisions | state: proposed, accepted, superseded, rejected |
| Questions | state: open, answered; asked by: coder, reviewer, fixer |

**Default views**, the same for everyone, never deleted:

| Page | Views |
| --- | --- |
| Initiatives | All, Active (active), Planned (planned), Done (done) |
| Missions | All, Active (running, review), Backlog (draft, ready), Needs you (the missions `status` lists as waiting on the human), Done (done) |
| Sessions | All, Running, Waiting, Ended, Failed (one state each) |
| Drives | All, Active (active), Shared (shared), Cleaned (cleaned) |
| Notebooks | All, Open (open), Fixed (fixed), Obsolete (obsolete) |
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
- `d` deletes one of the human's views, without confirmation.
- `d` on a default view refuses with one line: `a default view cannot be deleted: e makes an editable copy`.

**Where they are kept.** `views.toml`, in the directory of `agent.toml` (DEC-0013), shared by all projects.
- The view writes the file whole after each save or delete, through a temporary file renamed over it, so a crash never leaves half a file. It is the first file Minifactory writes in that directory, and the only one besides `view.toml` (DEC-0049).
- A missing file means no view of the human's own.
- A file that does not parse, or that names an unknown page, field or value, is ignored: the view shows the defaults and says on its status line which file and which entry it skipped. It never rewrites a file it could not read; a save then refuses with the same line.

The format:

```toml
[[views]]
page = "decisions"
name = "Mine to read"
filter = { state = ["proposed", "accepted"] }
```

## Consequences

- The view's model gains filters as pure functions over rows, tested without a terminal.
- `n`, `e`, `[`, `]` and `f` are taken on the pages with tabs; DEC-0028's acts use none of them. `d` is also DEC-0028's act "resolve as done" on a mission in `Problem`. The act wins: while the selected row or card is a mission in `Problem`, `d` is that act, and the key line shows `d done` in place of `d delete`. With any other selection, `d` deletes the current view.
- Views are per user, not per project, and not synced: they are a way of looking, not a record of the work.
