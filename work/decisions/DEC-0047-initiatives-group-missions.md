+++
id = "DEC-0047"
title = "Initiatives: a new record, INI, that groups missions under one aim; missions are added and removed by commands, a mission is in one initiative at most, and the state is derived from the missions"
status = "accepted"
kind = "architecture"
+++

## Context

The view's prototype (`docs/prototypes/view-shell.py`, DEC-0046) has an Initiatives page in its Workshop section. An initiative is an aim larger than a mission, such as "Greetings" or "Command line". It shows how many of its missions are done, and opens on a ticket that lists them. Linear calls this a project.

Today nothing in the model groups missions:
- the record kinds are MIS, MIL, FIX, DEC, DRV, SES and QST (`minifactory-model/src/id.rs`);
- a mission's plan is fixed once created, and `mission` has no edit command (`cli.rs`, "changing it is a new mission").

On 2026-12-01 the human asked for the prototype to become the view, and delegated the decisions and their acceptance to the supervising agent.

## Choice

**The record.**
- A new kind, `Initiative`, with the prefix `INI` and its own counter. It is one ref per record (DEC-0009), under `refs/minifactory/initiatives/`, and is synced like every other kind.
- An initiative has a title, a body in markdown, and its moment of creation.

**Membership.**
- The initiative holds its missions, as events on the initiative's own ref. The mission record does not change: its plan stays fixed.
- A mission is in at most one initiative.
- An initiative may hold missions in any state.

**State, derived and never stored.**

| State | When |
| --- | --- |
| `planned` | no mission yet, or every mission in `Draft` or `Ready` |
| `done` | at least one mission, and every mission `Done` or `Abandoned` |
| `active` | every other case |

The progress is `done/total`: the missions `Done` over all the initiative's missions, abandoned ones included in the total.

**Commands.** All write through the store lock (DEC-0034). The human and the `author` role may run them; the `coder`, `reviewer` and `fixer` roles are refused, as DEC-0035 refuses a role on a command it does not own.

| Command | Effect | Refused when |
| --- | --- | --- |
| `minifactory initiative new --title T --body B` | allocates an INI id and creates the initiative | (none) |
| `minifactory initiative add INI-ID MIS-ID...` | adds missions | a mission does not exist; it is in another initiative, naming that one; it is already in this one, saying so. Nothing is written if any mission is refused. |
| `minifactory initiative remove INI-ID MIS-ID` | removes a mission | the mission is not in that initiative |
| `minifactory list initiatives` | one row per initiative: id, state, progress, title | (none) |
| `minifactory show INI-ID` | the initiative's body, state, progress and its missions with their states | (none) |

Each prints for its reader (DEC-0041).

**In the view (DEC-0046).**
- The Initiatives page lists the initiatives: state glyph, id, title, a progress bar of ten cells, and `done/total`.
- Its ticket has two tabs:
  - Overview: the body, and the progress in the properties card;
  - Missions: its missions as rows of the Missions page.
- A mission's ticket names its initiative in its properties card.
- The view does not add, remove or create: those stay commands. This is the rule of DEC-0028 for acts that are not human gates.

## Consequences

- `EntityKind` gains a variant. Every exhaustive match on it gains an arm, in the model, the store, the CLI and their tests.
- A mission's plan file does not name an initiative. The author runs `initiative add` after `mission new`. A plan key may come later, once used.
- Deleting or renaming an initiative is out. An initiative with no mission stays `planned`.
- One mission builds the record, the commands and `list` and `show`. The view's page comes with the view's missions.
