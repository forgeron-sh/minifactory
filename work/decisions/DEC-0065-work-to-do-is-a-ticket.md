+++
id = "DEC-0065"
title = "Work to do is a ticket: defects, incidents, risks, debt, tasks, requests and questions are ticket types, with one status line that the mission closing them moves"
status = "accepted"
amended_by = ["DEC-0114"]
kind = "architecture"
+++

## Context

DEC-0046 made defects, debt, risks and alerts typed notes, each with its own life cycle: `open` → `fixed`, `open` → `mitigated`, `raised` → `acknowledged` → `closed`. Each life cycle says the same thing in its own words: some work is to be done, then it is done or refused. A board cannot show four vocabularies for one meaning, and nothing links the note to the mission that does the work except a link a reviewer remembers to set.

The factory prototype (`docs/prototypes/factory-shell.py`, notes in `factory-shell.md`) gives work its own family, as Linear's issues: requests from users and GitHub issues come in beside what agents find, are triaged, and are closed by the mission that does them. On 2026-12-04 the human asked for tickets to sit at the top of the view, near the Inbox, because they feed both the product side (a request goes to shaping) and the technical side (debt goes to a delivery the steward gathers).

## Choice

**The family.** A ticket is work to do. It has the base of DEC-0046 (`id`, `title`, `body`, `scope`, author, `links`, time) and one of these types, each with its own prefix and counter:

| Type | Prefix | For | Properties |
| --- | --- | --- | --- |
| Bug | `DEF` | a defect, seen or latent | `severity`, `effort`, `evidence`, `actor` |
| Incident | `ALR` | something broken now | `level` |
| Risk | `RSK` | what could go wrong, not yet seen | `severity`, `actor` |
| Debt | `DBT` | design, refactoring, naming, a missing test | `priority`, `effort` |
| Task | `TSK` | a chore with no defect behind it | `priority`, `effort` |
| Request | `REQ` | what a user or the human asks the product to do | `priority` |
| Question | `QST` | DEC-0066 | DEC-0066 |

The property values are DEC-0046's closed lists. Every ticket also has a `priority`, and a `source`: an agent role and session, a review, the human, a user, or a GitHub issue by number.

**One status line.** `triage` → `backlog` → `planned` → `in progress` → `done`, or `won't do` with a reason, and `shaping` for a request a pitch answers.

- `triage` is where every ticket an agent or a user writes starts. Moving it to `backlog` or `won't do` is a gate: the human, or the steward when the project's gate policy says so (DEC-0074). A ticket the human writes starts in `backlog`.
- `planned`, `in progress` and `done` are never set by hand. A mission declares the tickets it `closes`, as a commit says `Fixes #12`; the ticket follows that mission: `planned` while it is a draft or ready, `in progress` while it runs, `done` when it merges.
- `shaping` follows the pitch a request links to, then the delivery the bet creates.

**Three ways on from the backlog.** A mission that closes the ticket, for small work; a delivery the steward gathers (DEC-0051), for deep work; a pitch, for a product request.

## Consequences

- This amends DEC-0046: `DEF`, `DBT`, `RSK` and `ALR` leave the notes and become ticket types; their prefixes, counters and properties stand. Their statuses are read once into the new line: `open` and `raised` to `backlog`, `acknowledged` to `backlog`, `fixed`, `mitigated` and `closed` to `done`, `obsolete` and a risk's `accepted` to `won't do` with the old status as the reason.
- A reviewer no longer sets `fixed`: the merge of the mission that closes the ticket does. A coder or fixer that finds a ticket fixed in passing names it in its report, and the author adds it to the mission's `closes`.
- DEC-0050's rules select tickets instead of notes, with the same actions.
- `minifactory ticket` lists, shows, triages (`accept`, `wontdo`) and writes tickets. `minifactory mission new --closes <ID>` writes a mission that closes one.
- A request linked to a GitHub issue keeps the issue's number; the factory closes the issue when the ticket is `done`. The issue is a view, never the source.
- The view shows Tickets in the top group, after Initiatives and Decisions, with a page per type under it (DEC-0076).
