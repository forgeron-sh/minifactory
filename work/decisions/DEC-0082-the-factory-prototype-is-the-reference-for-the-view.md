+++
id = "DEC-0082"
title = "docs/prototypes/factory-shell.py is the reference for everything the view shows, as view-shell.py was; its keys replace those of DEC-0060 and DEC-0061"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0060 made `docs/prototypes/view-shell.py` the authority on everything the view shows: layout, words, glyphs, keys and look. The decisions are the authority on structure: the record kinds, their fields, their states, and who moves them.

DEC-0063 to DEC-0081 add the product side in a second prototype, `docs/prototypes/factory-shell.py`, which started as a copy of `view-shell.py`. Since then the two have drifted apart:

- **Keys.** The factory prototype uses `<` for the sidebar, and Tab and Shift-Tab for saved views and sections. DEC-0060 and DEC-0061 use Tab for the focus, and `[`, `]` and `f` for views. Brackets need Option on a French Mac keyboard.
- **Act keys.** The factory prototype binds an act key on every record that a human gate moves. DEC-0063 to DEC-0081 name the commands but not the keys.

On 2026-12-04 the human asked for every missing decision to be written, and said that the prototype is the reference.

## Choice

**The reference.**

- `docs/prototypes/factory-shell.py` takes the place DEC-0060 gave `view-shell.py`. It is the authority on what the view shows: layout, words, glyphs, colours, keys and order. Its notes are in `docs/prototypes/factory-shell.md`.
- The decisions stay the authority on structure. Where the prototype and an accepted decision disagree on structure, the decision wins, and the prototype is fixed.
- `view-shell.py` is kept as history and is no longer edited.

**Keys while browsing.**

| Key | Does |
| --- | --- |
| `1` to `0` | open a page (DEC-0076) |
| `<` | move the focus between the sidebar and the content |
| Left, in the first column or a list | move the focus to the sidebar |
| Right or Enter, in the sidebar | open the page; on the project row, open the project picker |
| Up, Down, `j`, `k` | move |
| Left, Right, on a board | change column |
| Tab, Shift-Tab | the next or previous saved view; on a page with sections, the next or previous section |
| `t` | board or list (DEC-0081) |
| `n`, `e`, `d` | a new saved view, edit it, delete it (DEC-0061) |
| Enter | open the selected record |
| `?` | help |
| `q` | quit |

**Keys in an open record.**

- Tab and Shift-Tab change its tab; Up and Down select in a tab; Enter opens what is selected; Esc closes the record.
- In a drive, Enter or Right opens a folder or a file, and Left closes the folder.
- `a` answers: a question, a bench's workshop when it is the human's turn, or a mission waiting on a question.

**Act keys.** Each key acts on the selected row, card or open record, only in the states named here. Any other key, or the same key in another state, does nothing and says so on the key line.

| Record | State | Key: act |
| --- | --- | --- |
| Mission | draft | `v` ready |
| Mission | human | `v` approve and merge, `c` ask for changes |
| Mission | any open | `h` hold, `u` release when held, `x` abandon |
| Decision | proposed | `v` accept and apply its delta, `x` reject |
| Initiative | draft | `p` propose its plan (writes a proposed decision) |
| Initiative | planned | `s` start |
| Initiative | active | `v` open its review |
| Initiative | review | `v` achieved |
| Initiative | any but achieved, dropped | `x` drop |
| Delivery | draft | `p` propose its plan |
| Delivery | planned | `s` start |
| Delivery | active | `v` open its review |
| Delivery | review | `v` done |
| Delivery | any but done, abandoned | `x` abandon |
| Ticket | triage | `v` accept to the backlog |
| Ticket | backlog | `l` open a mission that closes it |
| Ticket | any open | `x` won't do |
| Pitch | shaped | `b` bet (writes a proposed decision) |
| Pitch | any but bet | `x` drop |
| Sketch | in review | `v` choose a variant |
| Sketch | any | `l` link a mission |
| Bench | recommended | `v` choose, `x` drop |
| Research | stale | `r` recheck |
| Check run | failed | `r` rerun the failed jobs (DEC-0078) |
| Question | assumed | `c` contradict the assumed answer |
| Release | planned | `f` freeze |
| Release | candidate | `v` cut |
| Improvement | proposed | `v` start a trial, `x` dismiss |
| Improvement | trial | `v` keep, `x` revert |

Every act runs the CLI command the prototype shows on its toast, and goes through the gate policy of DEC-0074.

## Consequences

- This amends DEC-0060 on the reference and on Tab. It amends DEC-0061 on the keys of saved views.
- `r` refreshes, as DEC-0060 says, except on a failed run or stale research, where it acts.
- `--read-only` binds no act key, as DEC-0060 says.
- A key that an act needs is never reused for moving around.
