+++
id = "DEC-0060"
title = "The view is a shell of pages: a sidebar of pages in two sections, a page per kind of record as a list or a board, and a record opened as a ticket over the dimmed page, after the prototype in docs/prototypes/view-shell.py"
status = "accepted"
amended_by = ["DEC-0076", "DEC-0081", "DEC-0082", "DEC-0084", "DEC-0085"]
kind = "architecture"
+++

## Context

`minifactory view` (DEC-0027, DEC-0028, MIS-0038, MIS-0040) is one screen today. It shows four sections, NEEDS YOU, RUNNING, QUEUED and DONE, then a detail screen per item. It draws in the Forgeron look of DEC-0041. `view --all` (DEC-0030) lists the projects of `projects.toml` and opens each one read-only.

From 2026-11-30 to 2026-12-01 the human and the supervising agent iterated on a prototype of a Linear-style shell for the view. It is a Python curses script on fake data, kept in the repository as `docs/prototypes/view-shell.py`; `python3 docs/prototypes/view-shell.py` runs it. The human then asked for it to become the view, and delegated the decisions and their acceptance to the supervising agent on 2026-12-01 and 2026-12-02.

Meanwhile, another line of work settled the model the view must show, in accepted decisions:
- notes are typed entities: `NTE`, `DEF`, `DBT`, `RSK`, `TRP`, `QST` and `ALR` (DEC-0046);
- drives have four scopes: project, initiative, mission and session (DEC-0047);
- an initiative groups missions, and a human moves its status (DEC-0048);
- a question may be blocking or not (DEC-0049);
- rules propose drafts, alerts and inbox entries (DEC-0050);
- a steward proposes draft initiatives (DEC-0051).

On 2026-12-02 the human set the authority between the two. Those decisions are the authority on structure: the record kinds, their fields, their states and who moves them. The prototype is the authority on everything the view shows: layout, words, glyphs, keys and look. This decision and DEC-0061 and DEC-0062 carry the prototype onto that model. They settle what the prototype cannot: what is read, what may be written and where, and how DEC-0028's acts carry over. The prototype's data is invented and proves nothing about the store.

This decision settles the structure: the shell, the pages, the tickets and the keys. The other parts have their own decisions:
- saved views: DEC-0061;
- themes, the home page and settings: DEC-0062.

## Choice

### The shell

- **Sidebar, left**, part of the background:
  - the name `Minifactory`, a blank row, then the project selector;
  - then the pages, in two named sections.
  - The width is 22 columns below 140 columns of terminal, 28 below 190, and 32 above.
  - Each page shows its count on the right. Inbox shows its count in the accent colour.
  - The bottom shows `N running` and `N queued`.
- **Content, right**, in a frame with rounded corners:
  - a title bar with the page's name on the left and its display settings on the right;
  - a rule that touches the frame;
  - the content.
- **Key line**, under the frame: the keys of the current screen.
- The terminal must be at least 80×20. Below that, the view shows one line asking for a larger terminal, and nothing else.

### The pages, in order

The keys `1` to `9` give the pages in this order, and `0` gives Settings.

| Section | Page | Key | Shows |
| --- | --- | --- | --- |
| (top) | Home | 1 | DEC-0062 |
| (top) | Inbox | 2 | what `minifactory status` lists as waiting on the human, in its order and words: one row with the id, the title and its reason |
| Workshop | Initiatives | 3 | every initiative (DEC-0048): its state glyph, id, title, a ten-cell progress bar and `done/total`, as the prototype's Initiatives page |
| Workshop | Missions | 4 | every mission, as a board or a list |
| Workshop | Sessions | 5 | every session, as a board or a list |
| Ledger | Drives | 6 | every drive (DEC-0004), as a list |
| Ledger | Notebooks | 7 | every note of the types `NTE`, `DEF`, `DBT`, `RSK`, `TRP` and `ALR` (DEC-0046), as `minifactory notes` lists them, as a list |
| Ledger | Decisions | 8 | every decision, as a list |
| Ledger | Questions | 9 | every question (`QST`, DEC-0049), open and answered, blocking or not, as a list |
| (bottom) | Settings | 0 | DEC-0062 |

**Missions board.** Five columns:

| Column | States (`MissionState`) |
| --- | --- |
| Draft | Draft |
| Ready | Ready |
| In progress | Running, Problem, Held |
| In review | Review |
| Done | Done, Abandoned |

- In a column, a mission keeps the glyph of its own state, the prototype's (`G`), so Held, Problem and Abandoned stay visible.
- The list shows the same missions in the same order.

**Sessions board.** Four columns:

| Column | Sessions |
| --- | --- |
| Running | state Running or Stale |
| Waiting | ended `Waiting` |
| Ended | ended `Exited` with code 0 |
| Failed | ended with a non-zero code, `TimedOut`, `Interrupted` or `Failed`, and the state Lost |

**A row** of a list follows the prototype's Linear form:
- the state glyph, then the id, then the title;
- pills on the right for the facts the board shows on cards (lane, difficulty, round, role), each a dot and a word;
- the age at the far right.

**A card** of a board shows the state glyph before the title, its id, and only what the column does not already say. For example, a session card in Running does not repeat "running". The card's top-right corner holds one short fact:
- the duration of a live session;
- a mission's round;
- `queued 1st` for a queued mission.

**The state glyph** comes before the title on every row, card and ticket.

**Records of the other line of work, shown with the prototype's words.**
- An initiative's states of DEC-0048 take the prototype's initiative glyphs: `draft` is the prototype's `planned` (`○`, secondary), `active` is `◍` in yellow, and `done` is `●` in green; `abandoned` is `⊘`, secondary. The progress counts the missions `Done` over all the initiative's missions.
- A note shows its type's prefix in its id and its status in words. A question shows `blocking` as a pill when it is blocking.
- A drive shows its scope of DEC-0047 as a pill.
- What `status` lists waits on Inbox, whatever its kind: draft initiatives, alerts and rule entries included (DEC-0048, DEC-0050). An item with no act of DEC-0028 opens its ticket and takes no act key.

### The project selector

- The selector shows the current project's name. With the focus on it, a chevron appears on its right.
- Enter lists the current repository and the projects of `projects.toml` (DEC-0030).
- Choosing another project shows that project's pages read-only, as `view --all` opens a project. Choosing the repository the view was started in returns to it with its acts.
- Without a `projects.toml`, the selector lists only the current repository and says where the file goes.
- `view --all` keeps its own screen and its rules (DEC-0030): it does not open the repository of the current directory, and `q` in an opened project comes back to the overview. A project opened from `view --all` shows the shell read-only, **without the selector**: moving between projects there stays the overview's job.

### Tickets

- Enter on a row or a card opens its **ticket**:
  - a large card over the page, 4 columns from each side and 1 row from the top and bottom (1 and 0 below 100 columns);
  - the page stays visible behind it, dimmed.
- Every ticket starts with a breadcrumb and the record's title.
- Its properties sit in a card on the right, the text column aligned for every row.
- Tab and Shift-Tab change the ticket's tab. Esc closes it.

**Tabs per kind**

| Kind | Tabs |
| --- | --- |
| Mission | Overview, Activity, Sessions, Live, Drive |
| Session | its log, as `minifactory logs` shows it |
| Drive | Files, History |
| Decision | its text |
| Question | its text, and its answer, or an answer line when it is open |
| Initiative (DEC-0048) | Overview (its goal, and its progress in the properties card), Missions (its missions as rows of the Missions page) |
| Note, of each type | its title, its body and its links, with its type's properties in the properties card |

**What the mission tabs show**

| Tab | Content |
| --- | --- |
| Overview | the body, the milestones under "Done when", and the fix items under the round's name, as the prototype's `mtab_overview` draws them |
| Activity | the events of `minifactory log`, newest first |
| Sessions | the mission's sessions as a small board of the same four columns |
| Live | the live session's log, followed as `logs --follow` does |
| Drive | the mission's drive, browsed as a file tree |

**Drives** are browsed as a file tree:
- Enter opens or closes a folder, or shows a file's text;
- History lists the saves, each with its commit, the role that saved it, its moment and its message (`DriveSave`).

### Keys and acts

- **Pages:** `1` to `9` and `0` change page, in browsing only. While a text line is open (DEC-0028's answer or hold line, DEC-0061's view editor), every key types: the digits keep DEC-0028's meaning of filling the proposed answer. Tab moves the focus between the sidebar and the content. The arrows and `j` `k` move. Left and right change column on a board.
- **Records:** Enter opens a ticket. Esc closes it. `t` switches a page between board and list, on the pages that have both. `?` shows the help.
- **Quitting:** `q` quits. Ctrl-C keeps DEC-0027's behaviour.
- **Acts:** the acts of DEC-0028 keep their keys, items, confirmation line and code. They apply to the selected row, card or ticket when it is an item DEC-0028 names, wherever the shell shows it. DEC-0028's sections become these places:
  - an open question: its row on Inbox and on Questions, its ticket, and its mission's ticket, where `a` answers the mission's oldest open question;
  - a draft, held or problem mission, and a proposed decision: their rows, cards and tickets;
  - a queued mission (DEC-0028's `h`): a mission in `orchestrate`'s queue, on its row, card or ticket.
  
  A key with no act for the selected item does nothing, as DEC-0028 says. Nothing in this decision adds an act.
- **Read-only:** `--read-only` keeps its meaning: no act key is bound, and the key line says so.

### Reading

- The pages read the store as the view does today: every two seconds, on `r`, and after an act.
- Inbox and Missions use the functions that `status`, `view` and `orchestrate` already use, so the view never disagrees with them.
- Initiatives, Drives, Decisions, Notebooks and Questions use the read layer of `show`, `list` and `notes`, so the view shows what those commands show.
- The model of every page is pure, tested without a terminal, as DEC-0027 asked.

### Relation to DEC-0041

- For `minifactory view` only, the look described here and in DEC-0062 replaces DEC-0041's Forgeron look:
  - rounded frames;
  - an accent colour from the theme;
  - the glyphs of the prototype's `G` map, state glyphs included (`◍` running, `◉` review, `●` done, `✕` problem, `○` ready, `◌` draft, `‖` held, `◆` waiting on the human), with `⊘` for abandoned, which the prototype has no record of;
  - the selection on a grey background rather than in reverse video.
- `NO_COLOR` and a terminal without colour still give the same layout without colour, the glyphs carrying the state.
- Every other command keeps DEC-0041.

## Consequences

- DEC-0027's four-section screen is replaced by the shell. Its command, its refresh and its terminal handling stand.
- DEC-0028 stands, apart from what the view shows: its acts are placed as above, and the tickets show what the prototype shows, so the detail screen's list of commands goes with the detail screen.
- No new dependency: ratatui and crossterm draw everything (DEC-0027).
- DEC-0053's answer to NB-0203 holds with the Inbox page in place of NEEDS YOU: `view --all`'s `waiting` counts what Inbox lists.
- DEC-0030 stands. The view's selector adds a second way to reach the same read-only project screen.
- The view's code grows by pages and tickets. Each page's model stays a pure function from the store's data to rows.
- Missions build the shell and the pages first, then the tickets, then DEC-0061 and DEC-0062.
- The prototype is kept as long as the missions refer to it. It is not run by CI.
