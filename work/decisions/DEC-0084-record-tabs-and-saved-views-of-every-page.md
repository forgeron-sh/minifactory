+++
id = "DEC-0084"
title = "Each kind of record opens on its own tabs, and each page has its saved views and filter fields, as the factory prototype shows them"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0060 gives the tabs of the records the first view had, and DEC-0061 gives the saved views and filter fields of its pages. The kinds and pages added by DEC-0063 to DEC-0081 have tabs and views in the prototype (DEC-0082), but none in a decision.

Some of DEC-0061's tables are also out of date:

- its Notebooks and Questions pages are gone (DEC-0067, DEC-0066);
- its Initiatives page is now Deliveries (DEC-0063);
- missions gained the `checks` and `human` states (DEC-0064).

## Choice

**Record tabs.** A record opens over the page, as DEC-0060 says, on these tabs. A tab in brackets shows only when it has content.

| Record | Tabs |
| --- | --- |
| Mission | Overview, Activity, Sessions, Live, Drive, (PR), (Checks), (Outcome) |
| Session | Log, Context, Info |
| Check run | Graph, Logs, (Sent back), ci.yml (DEC-0078) |
| Delivery | Overview, Missions, under its life line |
| Initiative | one page under its life line: why, the measure, its pitches and deliveries |
| Decision | Decision, Delta (DEC-0068) |
| Pitch | Pitch, Research, Sketches |
| Sketch | Overview, Files |
| Bench | Pipeline, Problem, Options |
| Release | Scope, Notes, Outcomes |
| Feature | Overview, History |
| Drive | Files, History |
| Ticket, question, research, term, component, cluster, improvement | one page |

A record with a life line (initiative, delivery) shows its states in a row under its title, the current one highlighted.

**Saved views and filter fields.** Each page with a list or a board has these default views, in this order, and these fields for the human's own views (DEC-0061):

| Page | Default views | Fields |
| --- | --- | --- |
| Initiatives | All (but dropped), Active (active, review), Drafts (draft, planned), Achieved, Dropped | state |
| Decisions | All, Accepted, Pending, Expired (superseded), Rejected | state, kind |
| Tickets | Open, Triage, Backlog, Active (planned, in progress), Bugs (DEF, ALR), Requests (REQ), Closed | type, status, priority |
| Each ticket type | Open, Closed | status |
| Research | All, Benchmarks, Watch, Stale | kind, state |
| Shaping | All (but dropped), To bet (shaped), Dropped | state |
| Sketches | All (but archived), Prototypes, Mockups, Archived | kind, status |
| Bench | All (but dropped), Open, To choose (recommended), Decided | state, kind, asked by |
| Deliveries | All, In progress (planned, active, review), Draft, Done, Abandoned | state |
| Missions | All, Active (running, checks, review, human), Backlog (draft, ready), Needs you, Done | state, lane, diff |
| Sessions | All, Running, Waiting, Ended, Failed | state, role |
| Drives | All, Active, Project, Cleaned | scope, state |
| Releases | All, Upcoming (planned, frozen, candidate), Released | state |

The values of a field are the states or kinds its record has in the model. A drive's scope is one of DEC-0047's four, with `initiative` read as `delivery` (DEC-0063).

## Consequences

- This replaces DEC-0060's table of tabs for the kinds it lists, and DEC-0061's tables of default views and fields.
- DEC-0061's other rules stand: where the views are kept, how they are edited, a view off the board shows as a list (DEC-0081).
