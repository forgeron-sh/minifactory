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
- This departs from DEC-0009's "links are fields" on the child, on purpose. A mission's plan is written once and never edited (`mission` has no edit command), so the link cannot go on the mission without a mission event outside its flow.
- A mission is in at most one initiative: `initiative add` checks it under the store lock (DEC-0034).
- Two clones may each add the same mission to a different initiative before they sync, since the check covers only the refs of one clone. Readers then show the mission in both. `show` marks it `also in INI-NNNN`, and `initiative remove` on either one repairs it. While the mission is in either, `initiative add` refuses it for any other initiative.
- An initiative may hold missions in any state.

**State, derived and never stored.**

| State | When |
| --- | --- |
| `planned` | no mission yet, or every mission in `Draft` or `Ready` |
| `done` | at least one mission, and every mission `Done` or `Abandoned` |
| `active` | every other case |

The progress is `done/total`: the missions `Done` over all the initiative's missions, abandoned ones included in the total.

**Commands.** All write through the store lock (DEC-0034).
- They are open to every actor, as `mission new` and `decision propose` are (DEC-0035): grouping missions grants no right and passes no gate. They follow DEC-0012 and DEC-0035 on the role marker.
- They belong to the human's circle of DEC-0040, next to `mission new`, and `--help` lists them there. The author uses them as it uses `mission new`.

| Command | Effect | Refused when |
| --- | --- | --- |
| `minifactory initiative new --title T --body B` | allocates an INI id and creates the initiative | (none) |
| `minifactory initiative add INI-ID MIS-ID...` | adds missions | a mission does not exist; it is in another initiative, naming that one; it is already in this one, saying so. Nothing is written if any mission is refused. |
| `minifactory initiative remove INI-ID MIS-ID` | removes a mission | the mission is not in that initiative |
| `minifactory list initiatives` | one row per initiative: id, state, progress, title | (none) |
| `minifactory show INI-ID` | the initiative's body, state, progress and its missions with their states | (none) |
| `minifactory log INI-ID` | the initiative's events: created, mission added, mission removed | (none) |

- `search` covers the initiatives' titles and bodies, as it covers the other kinds (DEC-0006). `diff` stays a command of drives.
- Each prints for its reader (DEC-0041), with exit codes of DEC-0041.

**The plain form** (DEC-0041, DEC-0043), fixed here:
- `list`: `initiative <INI-ID> <state> <done>/<total> <title>`. The progress has no space, and the title comes last.
- `show`: the line of `list`, then one line per mission, `member <MIS-ID> <mission state> <title>`, and the body as `show` prints a mission's.
- The writing commands print `initiative <INI-ID> created`, `initiative <INI-ID> added <MIS-ID>` and `initiative <INI-ID> removed <MIS-ID>`, then a `next` line as the other commands do.
- JSON carries the same fields.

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
