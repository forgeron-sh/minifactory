+++
id = "DEC-0098"
title = "The view follows today's model: Notes for Notebooks, a Project page, the next command on every record, phases of a running mission, the missing gates as acts, fuller tickets; `minifactory` alone opens the view in a configured project and says so when there is none"
status = "superseded"
superseded_by = ["DEC-0067", "DEC-0082"]
kind = "architecture"
+++

## Context

DEC-0060, DEC-0061 and DEC-0062 carried the prototype `docs/prototypes/view-shell.py` onto the model of DEC-0046 to DEC-0053. The view was then built by missions MIS-0098 to MIS-0105 while the model kept moving: typed notes, alerts, initiatives gathered by a steward, rules, session rounds, resumed sessions. On 2026-12-03 the human ran Minifactory for real on their own machine, with Claude Code as the agent, and found the view's names out of date ("Notebooks" for typed notes, while `minifactory notebook` reads a legacy archive drive).

A read-only audit the same day, `work/spikes/2026-12-03/view-model-delta.md`, compared the view with the model, the CLI's human gates and what a human needs while supervising a run. It ranks 20 gaps. Four block supervision: the view never shows the next command `status` and `run` print; a running mission has no phases; alerts, draft initiatives and risks wait on the human with no act; a steward's draft initiative cannot be judged because the notes it gathers are not shown. Others mislead: "N running" leaves out steward sessions, an act from the view keeps only the first line of its result, and `minifactory` with no subcommand prints the about text as an error reason, exit 2. A repository where `minifactory init` never ran looks like an empty project everywhere.

The human asked, on 2026-12-03, for a decision that restructures the view to match the model, keeps the prototype's logic, and gives a smooth, detailed and pleasant experience; and that `minifactory` alone opens the view, unless no project is configured, in which case it says so.

What does not change: the prototype's logic and look (a shell of pages in two sections, boards and lists, saved views, tickets as cards over the dimmed page, the key line, the forge on Home, themes and settings); DEC-0028's rule that an act is one human gate of one item, shows its command and runs only on `y`; `run`, `orchestrate`, `merge` and the drive commands stay outside the view; `view --all` keeps its screen (DEC-0030).

## Choice

### `minifactory` with no subcommand

- **A configured project** is a git repository whose store holds the project drive (DEC-0052). `minifactory init` creates it, and a clone that has synced with the authority has it, so the mark travels with the project and needs no new file.
- On a terminal, in a configured project, `minifactory` alone opens the view, exactly as `minifactory view` does.
- On a terminal, with no configured project, it opens nothing and prints, exit 1, in the three forms of DEC-0041:
  - outside a git repository: `no project here: not a git repository` with the fix `cd into a project, or git init then minifactory init`;
  - in a git repository without the project drive: `no project configured here` with the fix `minifactory init`;
  - in both cases, when `projects.toml` lists projects, one more line: `→ minifactory view --all` (DEC-0030).
- Without a terminal (a pipe, a script), `minifactory` alone prints the help on stdout and exits 0. A script never opens a screen by accident.
- `minifactory view` refuses a repository without the project drive with the same line and fix; the other commands are unchanged.

### The sidebar

The two sections and the keys of DEC-0060, with three changes:

| Section | Page | Key | Change |
| --- | --- | --- | --- |
| (top) | Home | 1 | |
| (top) | Inbox | 2 | each row gets its kind's glyph (mission, question, alert, initiative, decision) |
| Workshop | Initiatives | 3 | |
| Workshop | Missions | 4 | |
| Workshop | Sessions | 5 | |
| Ledger | Drives | 6 | |
| Ledger | **Notes** | 7 | renamed from Notebooks: the six types `NTE`, `DEF`, `DBT`, `RSK`, `TRP`, `ALR`, as `minifactory notes --type` lists them; questions stay on their own page, and the page title says so |
| Ledger | Decisions | 8 | |
| Ledger | Questions | 9 | |
| Ledger | **Project** | 0 | new, read-only (below) |
| (bottom) | Settings | `,` | moves from `0` to `,`; still at the bottom of the sidebar |

- The word "notebook" leaves the view. `minifactory notebook` keeps reading the legacy archive drive and stops telling a human to create one: with no such drive it says the project has no notebook archive and that `minifactory notes` lists the notes.
- "N running" at the bottom of the sidebar and on Home counts live sessions of every role, the steward included, so it agrees with "Running now". Home's done count counts `done` only; abandoned missions have their own count.

### The Project page

Read-only, one section per item, each with the command that changes it:
- **Configuration:** the project drive, `.minifactory/rules.toml`, the `/.minifactory/` exclusion, `.minifactory/checks.toml` and its checks; what is missing, with the command that sets it up.
- **Authority:** its remote, and the writes not yet sent, with `→ minifactory sync`.
- **Agent:** the path of `agent.toml`, and for each role whether `run` could launch it now, as `run --dry-run` would judge it; a role that could not names the key to add (for example `steward = "sonnet"` under `[models]`).
- **Rules:** each rule of `rules.toml` and what `minifactory rules check` would do now; the steward schedule (`[steward] every`) and when the next launch is due.

When the project lacks the authority, has unsent writes or cannot launch a role, one line under the project selector says so on every page and names the Project page.

### The next command

- Every record the human must act on shows the command that settles it, in the words `status`, `run` and `orchestrate` print (DEC-0041): on the Inbox row, on the selected card or row, in the ticket's properties, and on the key line as `next <command>`. That covers a held mission's recorded `next`, an orphan's `minifactory run MIS-ID`, a problem's `resolve`, a draft initiative's `activate`, and a raised alert's `acknowledge`.
- A record whose next step is outside the view (`run`, `orchestrate`, `merge`, `sync`) shows that command the same way; the view never runs it.

### A running mission

- The mission ticket gains a **Phases** tab, first when the mission is running or in review: the phase list `run` draws (coder, reviewer, fix round N, merge round N, checks, merge), each with its session, state and time, built from the same code as `run`'s live screen.
- A mission card shows its current phase, and its merge round when it has one, beside the live span.
- The **Live** tab keeps the last session's log after it ends, marked `ended`, until another session of the mission starts.
- **Running now** on Home is selectable; Enter opens the session's ticket.
- A digit works while a ticket is open: it closes the tickets and shows the page.

### Acts

Added under DEC-0028's last consequence: each is a human gate of one item, runs no session, shows its command and runs on `y`.

| Key | Record | Act |
| --- | --- | --- |
| `v` | draft initiative | `initiative activate` |
| `v` | raised alert | `note acknowledge` |
| `v` | open risk | `note accept` |
| `d` | active initiative | `initiative done` |
| `x` | draft or active initiative | `initiative abandon` |
| `x` | acknowledged alert (the model closes no raised alert: `v` acknowledges it first) | `note close` |
| `x` | open mission with no live session, not in problem | `mission abandon` |
| `h` | a mission the model can hold | `mission hold`, with the reason typed in, no longer queued missions only |

- `v` stays the forward gate of the selected record and `x` its refusal or end, as DEC-0028 set them for missions and decisions. `d` is done where the record has a done act, and deletes a saved view elsewhere, as DEC-0061 already rules for a mission in problem.
- An act shows the **whole** result of its command, every line (warnings, the note that `AGENTS.md` changed and must be committed, the unsent line and `sync`), in a panel that stays until the next key. An act calls the same code as its command, unsent line included.

### Tickets

- **Mission:** properties gain touches, decided decisions, the hold's reason and `next`, and, in problem, the last review's verdict and its blocking items; Activity gives each event its sentence, as the prototype did, not only its name.
- **Session:** properties: mission (Enter opens it), role, round, agent session, resumed from, its session drive, the question it waits on, start, end and how it ended, with readable dates. Tabs: Log and Drive.
- **Initiative:** a **Gathers** tab lists the notes it links, with their type, status and title, Enter opening each; the human reads it before activating a steward's draft.
- **Note:** an alert's level, a defect's severity and a debt's priority show on the row as pills, and the Notes page filters on them.
- **Question:** its links and the rule that wrote it.
- **Drive:** what it is bound to (mission, initiative, session or project) and its caps; `lifetime` leaves.

### Words

The stale words of DEC-0027 go: "NEEDS YOU", "four sections" and "read-only" in the view's code comments; the `view` help names the pages; the `instructions` help names five roles; the `init` help says what `init` sets up.

## Consequences

- DEC-0060 stays accepted; this decision changes its sidebar table (Notebooks to Notes, the Project page, Settings on `,`) and adds to its tickets. DEC-0028 is unchanged: the new acts follow its last consequence. DEC-0062's Settings keeps its content and moves to `,`.
- The prototype is not updated: this decision is the authority for these points.
- Every count, word and command the view shows comes from the same read layer as `status`, `show`, `list`, `notes`, `rules check` and `run --dry-run`, so the view and the CLI cannot disagree.
- The work splits into missions of one area each, every one tested on `TestBackend` and with end-to-end tests where a command's output changes: `minifactory` alone and the configured-project check; the sidebar, Notes, the Project page and the counts; the next command and the act result panel; the new acts; Phases and Live; the tickets.
- Not decided here: a view act for `note fix`, `mitigate`, `obsolete`, `archive` and `move-to-project`; running `run` or `orchestrate` from the view; `view --all`'s look. Each needs its own decision.
