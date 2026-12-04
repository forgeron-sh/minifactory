+++
id = "DEC-0076"
title = "The view's pages are regrouped: Home and Inbox on top, then Initiatives, Decisions and Tickets, then Knowledge, Discovery, Build and Factory, and Preferences at the bottom, after the prototype in docs/prototypes/factory-shell.py"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0060 puts nine pages in two sections, Workshop and Ledger. The decisions DEC-0063 to DEC-0075 add pages: initiatives and deliveries, tickets, the Product and the Architecture, shaping, research, sketches, the bench, checks, releases, health, cost, settings. Some pages leave: notebooks and questions. Two sections no longer say where a page is.

On 2026-12-04 the human set the regrouping in the prototype `docs/prototypes/factory-shell.py`, after several rounds: knowledge at the top, sessions and drives back under Factory, and a factory Settings page apart from Preferences.

## Choice

The sidebar, in order:

| Section | Pages |
| --- | --- |
| (top) | Home, Inbox |
| (after a blank row) | Initiatives, Decisions, Tickets, with a page per ticket type under it (Questions, Bugs, Incidents, Risks, Debt, Tasks, Requests) |
| Knowledge | Product, Architecture |
| Discovery | Shaping, Research, Sketches, Bench |
| Build | Deliveries, Missions, Checks, Releases |
| Factory | Production, Health, Cost, Sessions, Drives, Settings |
| (bottom) | Preferences |

- Knowledge is what every role reads before it works: what is true now, and why. Discovery is where the next work is found and thought through. Build is the work and its delivery. Factory is how the factory runs and is set.
- Initiatives, Decisions and Tickets steer the rest, so they sit above the sections. Decisions authorize the moves that matter (a plan, a bet) and write the Product and the Architecture (DEC-0068).
- Initiatives come first because everything under them serves one: a ticket is triaged, a pitch shaped and a delivery judged by the result an initiative aims at.
- Tickets sit above the sections because they feed both sides: a request goes to shaping, debt goes to a delivery the steward gathers.
- Above Home, the project's name and a project row: Enter or Right on it opens the project picker.
- The pages of the ticket types show under Tickets only while Tickets or one of them is open, so the sidebar stays short.
- Factory holds Production, Health, Cost, Sessions, Drives and Settings (DEC-0079).
- The keys: `1` Home, `2` Inbox, `3` Initiatives, `4` Tickets, `5` Product, `6` Shaping, `7` Missions, `8` Production, `9` Health, `0` Cost. Settings, opened rarely, has none.
- When the sidebar does not fit the terminal, the blank rows between sections go first.
- A page with sections (Product, Architecture, Production, Health) shows them as tabs under its title; Tab and Shift-Tab move between them.
- A drive's files are shown in one frame around the explorer and the file, the file's name in its top border, and where it was saved in its bottom border.

## Consequences

- This amends DEC-0060's page table and its keys. The shell itself (sidebar, framed content, tickets over the dimmed page, key line) stands. The Workshop and Ledger sections are gone, and so are the Notebooks and Questions pages.
- `docs/prototypes/factory-shell.py` becomes the reference for the pages it adds, as `view-shell.py` is for DEC-0060 to DEC-0062. Its notes in `factory-shell.md` explain each page.
- Each page is built by a mission of its own, after the decision that defines its records is accepted.
