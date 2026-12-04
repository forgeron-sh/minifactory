# The view against the model: what `minifactory view` shows, names and lets the human do

Read-only audit of branch `claude/bold-cannon-bcm5z3` at `4fc022d`. Paths are under `crates/minifactory-cli/src/` unless they start with `crates/`, `docs/` or `work/`. "Verified" means run against a debug build of `4fc022d` in scratch repositories; everything else is read from the code, and the few points not checked either way are marked "not verified".

## What the view must keep

The prototype is `docs/prototypes/view-shell.py` (DEC-0060, DEC-0061, DEC-0062). Its logic, which a redesign keeps:

- A shell: a sidebar of pages in two named sections, Workshop (where work is made) and Ledger (what the work leaves written), with a count per page; content in a rounded frame; a key line (`view-shell.py:287-296`).
- Each page is a board or a list of one kind of record, with tabs of saved views (`view-shell.py:218-240`, DEC-0061).
- Enter opens a record as a ticket: a large card over the dimmed page, with tabs, a properties card on the right, and side cards for what the record touches (`view-shell.py:1177-1340`).
- An act shows the command it equals and runs only on `y` (`view-shell.py:1667-1683`, DEC-0028).
- Home: the name over the forge, the counts, "Needs you" and "Running now" (DEC-0062).

DEC-0060 sets the authority: the model decisions (DEC-0046 to DEC-0053) for structure, the prototype for what is shown. The prototype's data predates DEC-0046: its notebook rows are `NB-NNNN` notes with `kind` values (`view-shell.py:242-246`), its drive scopes are `mission` and `shared` (`view-shell.py:218-227`), and it has no steward, alert, rule or note type. Its names for those things are not evidence for the model.

## 1. Entities and states

### Where each kind is shown

| Kind (model) | Page | Shown | Not shown |
| --- | --- | --- | --- |
| Mission (`MissionState`: draft, ready, running, review, done, problem, held, abandoned) | Missions board and list, Inbox rows, Home "Needs you" | All eight states with their own glyph (`view/pages.rs:287-298`); five columns (`view/pages.rs:342-352`); card corner = live span, `queued Nth`, merge head, or `round N` (`view/pages.rs:420-430`); card line = hold reason, waiting question, live role, or a state word (`view/pages.rs:431-457`); lane, difficulty and milestone progress | Merge round on cards and rows (`MissionCard` has `round` only, `view/pages.rs:368`); the hold's `next` command anywhere (`hold.next` is never read in `view/`); why a mission is in problem; the initiative on cards |
| Mission ticket | Missions, Inbox, Home | Tabs Overview, Activity, Sessions, Live, Drive (`view/ticket.rs:57`); properties: state, lane, difficulty, model, `round N · merge round M`, initiative, branch, drive (`view/ticket_draw.rs:81-147`); milestones and fix items grouped as `Fix round N` / `Merge round N` (`view/ticket.rs:518-551`) | Hold reason and `next`; touches and decided decisions (the prototype's "Touches" and "Decided" cards, `view-shell.py:1336-1340`); Activity is event names, actor, time and hash only (`view/ticket_draw.rs:754-776`, `read.rs:1146-1151`), not the prototype's sentences (`view-shell.py:1220-1237`); Live is empty once the session ends (`view/ticket_draw.rs:904-913`) |
| Milestone, fix item | Inside the mission ticket only | Done or not, by round | No page; a milestone or fix id opens as `Other`, the text of `show` (`view/ticket.rs:48`, `:228`) |
| Session (`SessionState` running, stale, ended, lost; `Ending`) | Sessions board and list, Home "Running now", mission ticket's Sessions tab | Four columns of DEC-0060 (`view/pages.rs:554-569`); stale shows `silent for N` (`view/pages.rs:599-602`); a `Waiting` session names its question (`view/pages.rs:606-609`); ticket = its log, kept 500 lines and re-read every two seconds (`view/ticket.rs:58`, `:573-588`) | The session's `round` (added by MIS-0115), `agent_session`, `resumed` (DEC-0045), and its session drive (DEC-0052) (`view/ticket_draw.rs:149-176`); the phase it belongs to |
| Steward session (DEC-0051) | Sessions, Home "Running now" | Shown; its mission reads `project` (`shown.rs:362-364`) and its title is empty | Not counted in "N running" on Home and the sidebar, which count missions placed RUNNING (`view/model.rs:253-258`), so a running steward shows `0 running` beside a "Running now" row |
| Drive (scopes project, initiative, mission, session; active or cleaned) | Drives list | Scope pill, project in violet; active or cleaned; last save (`view/ledger.rs:232-255`, `view/draw.rs:1362-1384`); ticket Files and History | What it is bound to (`Drive.initiative`, `Drive.session`, `crates/minifactory-model/src/drive.rs:171-176`); its caps (DEC-0018); the ticket still shows `lifetime`, which DEC-0047 made a consequence of the scope (`view/ticket_draw.rs:255`) |
| Decision (proposed, accepted, superseded, rejected) | Decisions list, Inbox (proposed) | Status pill and tone; ticket = text | What superseded it (not verified whether the text shows it) |
| Initiative (draft, active, done, abandoned) | Initiatives list, Inbox (draft) | Glyph per status (`view/ledger.rs:195-202`), ten-cell bar of `Done` over all its missions; ticket Overview (goal, progress) and Missions | The notes it gathers (`Initiative.links`, `crates/minifactory-model/src/initiative.rs:57-61`), which is what a human reads before activating a steward's draft; its drive; the open notes of its scope (DEC-0048 says `show` lists them); "N of M missions merged" counts `Done`, not merged (`view/ticket_draw.rs:1004`) |
| Question (`QST`, open or answered, blocking or not) | Questions list, Inbox, question ticket, mission ticket (`a`) | `blocking` pill, scope, asked by, session, age; proposed answers; the answer line (`view/ticket_draw.rs:402-446`, `:1254-1302`) | Its links and the rule that wrote it (`Question.links`, `Question.rule`, `crates/minifactory-model/src/question.rs:51-55`) |
| Notes `NTE`, `DEF`, `DBT`, `RSK`, `TRP`, `ALR` | Notebooks list | Type pill coloured per type, status, scope (`view/draw.rs:1386-1412`); ticket: body, links, type properties, author | Properties on the row: an alert's `level`, a defect's `severity`, a debt's `priority` are only in the ticket; no filter on them (`view/views.rs:107-126`) |
| Alert (`ALR`, raised, acknowledged, closed) | Inbox while `raised` (`status.rs:111-116`, `:227-241`), Notebooks | Inbox row `raised · waits for acknowledge` | Any act: an alert is no kind of DEC-0028 (`view/app.rs:1072-1081`); the Inbox glyph is the same `◆` for every kind (`view/draw.rs:988`), so a critical alert looks like a draft |
| Rules (`.minifactory/rules.toml`, DEC-0050) | Nowhere | Their products appear as ordinary records: a draft mission, an alert, a non-blocking question (`crates/minifactory-model/src/rule.rs:226-237`) | The rules, `rules check`, which rule wrote a record; `rules` and `steward` occur in `view/` only as filter words (`view/views.rs:96`, `:137`) |
| Steward schedule (`[steward] every`) | Nowhere | | When the next steward is due, which `rules check` prints (`rules.rs:222-256`) |
| Hold | Card line, Inbox reason | `held: <reason>` (`view/pages.rs:240-252`, `:431-432`) | `next`, the command the hold recorded (`crates/minifactory-model/src/flow.rs:311-319`); `status` prints it (`status.rs:69-72`) |
| Problem resolution | Inbox, card | `needs a decision`; keys `d` and `x` | The last verdict's findings (only as fix item titles, by round) |
| Orphan (running, agent ended mid-way) | Inbox, card | `<role> ended mid-way` (`view/model.rs:289-297`) | `→ minifactory run MIS-ID`, which `status` prints (`status.rs:296-297`) |

### Human gates of the CLI against the view

A gate is a command that calls `require_human` (or refuses agents through it). The view's acts are `view/act.rs:15-23`, bound in `view/app.rs:1012-1029`.

| CLI command | Gate | View | Where |
| --- | --- | --- | --- |
| `decision accept` | `decision.rs:86` | yes, `v` | Inbox, Decisions, ticket |
| `decision reject` | same | yes, `x` | same |
| `decision supersede` | same | no (DEC-0028 keeps it out) | |
| `answer` | `question.rs:313` | yes, `a`, digits fill a proposed answer | Inbox, Questions, question ticket, mission ticket |
| `mission ready` | `mission.rs:297` | yes, `v` | Inbox, Missions, ticket |
| `mission hold` | same | partly, `h`: only on a mission of `orchestrate`'s queue (`view/app.rs:1033-1050`); the model also holds a running or reviewed mission (`crates/minifactory-model/src/flow.rs:421-434`); `--next` is always the release command (`view/act.rs:57-61`) | |
| `mission release` | same | yes, `u` | |
| `mission resolve done|abandoned` | same | yes, `d` / `x` | |
| `mission abandon` | same | no; the prototype had `x abandon` on any mission (`view-shell.py:1677`) | |
| `initiative activate` | `initiative.rs:224` | no: shown in Inbox, refused as a kind on purpose (`view/app.rs:1069-1072`) | |
| `initiative done`, `initiative abandon` | `initiative.rs:203` | no | |
| `note accept` (risk), `note acknowledge`, `note close` (alert) | `note.rs:934-942`, `:851` | no | |
| `note import` | `note/import.rs:854` | no | |
| `drive create`, `drive clean`, `drive caps` | `drive.rs:257`, `:1007`, `:1132` | no (DEC-0028) | |
| `run`, `run --step`, `run --steward`, `orchestrate` | `run.rs:1334`, `:1513`, `orchestrate.rs:338`, `:498` | no (DEC-0028: they run long and take the terminal) | |
| `merge`, `worktree` | `merge.rs:49`, `worktree.rs:18` | no | |

Moves that are not `require_human` gates but that the human makes, as reviewer or alone: `note fix`, `note mitigate`, `note obsolete`, `note archive`, `note move-to-project` (`note.rs:910-930`, gate flag `false`). The view has none of them. `sync` and `agents` are not gates and are not in the view either.

DEC-0028's last consequence allows a later act "without a new decision, as long as it is a human gate of one item that runs no session". `mission abandon`, `initiative activate/done/abandon`, `note accept/acknowledge/close` all qualify. They are missing by choice of the missions, not by a decision.

Two effects of acting from the view that differ from the command:
- `decision accept` from the command adds the unsent line and `next minifactory sync` (`decision.rs:113-115`, `sync.rs:25-55`); `accept_in`, which the view calls, does not (`decision.rs:118-120`). The same holds for the other `_in` functions.
- The view shows the first line of the result only (`view/act.rs:86-91`), so the `note` that `AGENTS.md` was rewritten and must be committed (`decision.rs:155-158`) and any warning are lost.

## 2. Names and structure

| Name in the view | Today's vocabulary | Gap |
| --- | --- | --- |
| Inbox (page 2) | `minifactory status` (DEC-0040 removed `inbox`) | The page is `status`, as DEC-0060 says, but it drops `status`'s `next` line for each item and for orphans (`view/pages.rs:259-273`, `status.rs:276-298`). Code still says NEEDS YOU and "four sections" (`view/model.rs:1-2`, `:19`, `:98`, `:615`); `view.rs:1-2` still says "read-only". |
| Notebooks (page 7) | `minifactory notes`; `minifactory notebook` reads the legacy archive drive (`cli.rs:72-74`, DEC-0046) | Three words for one thing. The page lists the six typed notes (`notes.rs:583-600`), not the notebook, and not questions, which `notes` lists by default (verified: `notes` printed a `QST` row). DEC-0060's table says "as `minifactory notes` lists them", which is not true for questions. |
| Questions (page 9) | Questions are notes (DEC-0049) | A page of their own is defensible (they are the only notes that block), but it contradicts "Notebooks lists what `notes` lists". |
| Alerts | Wait on the human (DEC-0046, DEC-0010) | Live in Inbox and in Notebooks, with no act and no glyph of their own. |
| Sessions | Includes the steward's, bound to the project | Shown with mission `project`; not counted as running (above). |
| Drives | Four scopes (DEC-0047), auto-created (DEC-0052) | Shown; the binding and the legacy `notebook` drive (a project drive named `notebook`) are not told apart. |
| Rules, `rules check`, `[steward]` | DEC-0050, DEC-0051 | Absent. |
| "Workshop" / "Ledger" | Prototype words | Fine. |
| `view --all` | DEC-0040 renamed `overview` | Its own screen keeps DEC-0041's look, reverse video and no frame (`overview/screen.rs:123-168`); DEC-0060 allows it. `--json` omits `done` though the plain line prints it (verified). It counts what Inbox counts (`overview/model.rs:15-21`), so it matches `status`. |
| `cli.rs:113-119` (`view` help) | | "what runs, what waits on you, what is queued and what was done": DEC-0027's four sections. |
| `cli.rs:143` (`instructions` help) | Five roles (DEC-0051) | Says "author, coder, reviewer or fixer"; `instructions steward` works (verified). |
| `cli.rs:27`, `help.rs:20` (`init`) | `init` also writes `rules.toml` and the project drive (DEC-0050, DEC-0052) | "Record the authority remote". |
| `notebook.rs:251` | DEC-0046: the notebook drive is a read-only archive | With no `notebook` drive, it tells the human to create one with `drive create --name notebook` (verified). |

## 3. Supervising a real run

What a human needs while `run` or `orchestrate` works in another terminal, and how far the view is from Home:

| Need | In the view | Keys from Home |
| --- | --- | --- |
| Is something running, which | Home counts and "Running now" card | 0, but the card is not selectable (only "Needs you" rows are, `view/app.rs:587`, `:616`) |
| The live session's log | Sessions page, first card of Running, Enter: its log, re-read every 2 s | 2 (`5`, `⏎`) when the session wanted is the newest running one; otherwise more |
| Which phase of the mission (coder, review, fix round N, merge round N, checks, merge) | Not shown as phases. `live.rs` already builds the phase list for `run`'s live screen (`live.rs:85-142`, `:144-170`); the view does not use it (no `live::` in `view/`) | n/a |
| Merge rounds | Ticket properties and Overview headings only | 3+ (`4`, move to the card, `⏎`) |
| Merge in progress (checks running) | Nothing: no session exists; the card says `merge to do` (`view/pages.rs:451`) | n/a |
| Fix rounds | Card corner `round N` only when nothing else takes the corner (`view/pages.rs:420-430`); fix items in the ticket | 3+ |
| Why a mission stopped | Hold reason on the card and the Inbox row; problem says `needs a decision`; orphan says `<role> ended mid-way` | 0-1 |
| The next command | Never, except as an act's confirmation line. `status` prints it for every item; `run` and `orchestrate` print it on every stop (DEC-0041) | n/a |
| After the run: what happened | Mission ticket Activity: event names, no reasons; Sessions tab of the ticket; session tickets | 3+ |
| A past session's log | Mission ticket, Sessions tab, select, Enter; or Sessions page, Ended column | 4+ |

Friction found reading the keys:
- A digit does nothing while a ticket is open (`view/app.rs:940-945`): Esc first, then the page.
- Live is empty as soon as the session ends, even between two phases of one `run` (`view/ticket.rs:553-571`); the log the human was reading vanishes.
- The session ticket has one tab and no link to its mission, its round, its drive or the question it waits on.
- Counts mean different things per page: Inbox counts missions once however many rows (`view/model.rs:615-643`), Notebooks and Questions count live or open records, Missions and Sessions count everything ever (`view/pages.rs:169-198`); Sessions grows without bound.
- Home "● N done" counts done and abandoned (`view/model.rs:120`, `:609`), DEC-0062 says done.
- A mission waits on a non-blocking question: the card does not say it (`view/pages.rs:413-417` keeps blocking ones only); acceptable by DEC-0049, but invisible.

What a mission ticket lacks for supervision, against the prototype and the model: the touches, the decided decisions, the hold reason and `next`, the problem's cause (the last verdict), the phase, the session's round, the event details, and a "next" line.

### `minifactory` with no subcommand

`cli.rs:14` sets `arg_required_else_help = true`. clap answers with `DisplayHelpOnMissingArgumentOrSubcommand`, which `main.rs:360-376` treats as a usage error; `Failure::usage` takes the first non-empty line of the rendered text as the reason (`failure.rs:140-166`), and that line is the `about` text. Verified, exit 2 in every form:

- plain (pipe): `minifactory: invalid command line: Missions, milestones, fix items and decisions, kept in git refs.; fix: minifactory --help`
- human (terminal): `✗ invalid command line`, then the about text as the reason, then `→ minifactory --help`
- `--json`: `{"error":"invalid command line","fix":"minifactory --help","why":"'minifactory' requires a subcommand but one was not provided"}`

So the bare command prints neither the help nor the view, and its human and plain reasons are wrong (the about line is not a reason). Nothing opens Home or prints `status`.

### "No project configured", precisely

The store opens any git repository (`crates/minifactory-store/src/config.rs:15-24`, `init.rs:272-277`); there is no "initialised" mark.

1. **Not a git repository.** Every command that opens the store prints `cannot open the git repository: no git repository here: Could not find a git repository in "<dir>" or in any of its parents; fix: run minifactory inside a git repository, or git init`, exit 1 (verified for `status`, `list`, `notes`, `rules check`, `notebook`). `view` checks the terminal first: without one it says `view needs a terminal`, with one it prints the git error and exits 1 before taking the screen (verified). `instructions` works anywhere (verified). `view --all` reads no repository; it needs `projects.toml` and lists a non-repository path as `unreadable` with that error (verified).
2. **A git repository without `minifactory init`.** Everything works on an empty store: `status` says `waits none`, the lists say `none`, writes succeed (`decision propose` created `DEC-0001`, verified), and `view` opens normally on an empty Home that says `Nothing waits on you` (verified). What is missing, and nothing says so: the project drive (DEC-0052, created by `init`, `init.rs:353`); `.minifactory/rules.toml` (`rules check` says `no .minifactory/rules.toml: this repository has no rules`, verified); the `/.minifactory/` line in `info/exclude` (`init.rs:295-297`; that drive folders then show as untracked files is not verified); the authority.
3. **No authority.** `init` without an `origin` remote prints `no authority: sync does nothing until minifactory init --authority <remote>` (`init.rs:303-306`); `sync` fails with `cannot sync: no authority is configured, so nothing was fetched or pushed; fix: minifactory init --authority <remote>`, exit 1 (verified). Writes print no unsent line (`sync.rs:31-33`). The view never mentions the authority or unsent writes (`authority` does not occur in `view/` or `overview/`).

Related, for a run: without `agent.toml`, `run --steward --dry-run` fails with a long one-line message naming the file and the whole format (verified); `orchestrate` with an empty queue says `queue empty` and exits 0 without reading it (verified).

## Ranked gaps

Severity: **blocks supervision** (the human cannot see or do what the run needs from the view), **misleading** (the view says something false or contrary to the CLI), **friction**, **cosmetic**.

1. **Blocks supervision.** No next command anywhere: Inbox drops `status`'s `next`, the hold's `next` is never read, orphans lose `→ minifactory run` (`view/pages.rs:237-284`, `status.rs:59-76`, `:296-297`).
2. **Blocks supervision.** No phase view of a running mission and nothing during a merge: `live.rs:85-170` has the phases, the view does not use them; a merge shows `merge to do` (`view/pages.rs:451`).
3. **Blocks supervision.** Alerts, draft initiatives and risks wait on the human with no act: `note acknowledge/close/accept`, `initiative activate/done/abandon` are gates DEC-0028 already allows to add (`view/app.rs:1069-1081`).
4. **Blocks supervision.** A steward's draft initiative cannot be judged in the view: its gathered notes (`Initiative.links`) are not shown (`view/ticket_draw.rs:985-1010`).
5. **Misleading.** "N running" ignores steward sessions while "Running now" lists them (`view/model.rs:253-258`, `view/pages.rs:651-667`).
6. **Misleading.** Accepting from the view loses `AGENTS.md`'s commit note, warnings and the unsent line (`view/act.rs:86-91`, `decision.rs:113-158`).
7. **Misleading.** "Notebooks" lists `notes` minus questions, while `notebook` is the legacy archive and suggests creating it (`notes.rs:594-595`, `notebook.rs:251`, `cli.rs:72-74`).
8. **Misleading.** `minifactory` alone prints the about text as an error reason, exit 2 (`main.rs:360-376`, `failure.rs:140-166`).
9. **Misleading.** A repository without `init` looks like an empty project in every command and in the view; nothing names the missing project drive, rules, exclusion or authority.
10. **Friction.** The live log disappears when a session ends; a past log is 4+ keys away; the session ticket has no round, mission link, drive or resume facts (`view/ticket.rs:553-588`, `view/ticket_draw.rs:149-176`).
11. **Friction.** Mission ticket lacks touches, decided decisions, hold reason, problem cause and event details (`view/ticket_draw.rs:81-147`, `:754-776`); the prototype had the first two.
12. **Friction.** `h` holds only queued missions and `x` abandons only from problem; `mission abandon` is missing (`view/app.rs:1033-1050`).
13. **Friction.** Merge round absent from cards and rows; fix round hidden behind other corner facts (`view/pages.rs:420-430`).
14. **Friction.** Rules, `rules check` and the steward schedule appear nowhere.
15. **Friction.** No filter by alert level, severity or priority, nor by mission or initiative (`view/views.rs:72-139`).
16. **Friction.** A digit is ignored while a ticket is open (`view/app.rs:940-945`); "Running now" is not selectable.
17. **Cosmetic.** Drive ticket shows `lifetime`; drive binding not shown (`view/ticket_draw.rs:255`).
18. **Cosmetic.** Home "done" counts abandoned; initiative says "merged" for `Done` (`view/model.rs:120`, `view/ticket_draw.rs:1004`).
19. **Cosmetic.** Stale words: NEEDS YOU, four sections, read-only, four-section `view` help, four-role `instructions` help, `init` help (`view/model.rs:1-19`, `view.rs:1-2`, `cli.rs:27`, `:113`, `:143`, `help.rs:20`).
20. **Cosmetic.** `view --all` keeps DEC-0041's look and its `--json` omits `done`.

## Proposed structure

A sketch that keeps the prototype's logic (shell, boards and lists, tickets over the page, acts that show their command and wait for `y`) and follows the model's kinds. Not a decision; names need one.

```
Minifactory
  project ▾                    selector, as today; a line under it when the project
                               lacks init, a project drive or an authority, or has unsent writes
  Home              1          counts (sessions running, steward included), Needs you,
                               Running now (selectable: Enter opens the session)
  Inbox        N    2          status, in its order, each row with its kind glyph
                               (◆ mission, ? question, ! alert, ▲ initiative, ◇ decision)
                               and its next command on the selected row
Workshop
  Initiatives       3          + ticket tab Gathers (Initiative.links), Notes, Drive
  Missions          4          + card corner shows merge round; ticket: Touches, Decided,
                               Why stopped (hold reason, next, last verdict), Phases
  Sessions          5          + steward sessions as a pill; ticket: round, mission,
                               drive, resumed, question
  Runs              (new)      or a Phases tab on Missions: live.rs's phase list for each
                               mission in run, with checks and merge as phases
Ledger
  Drives            6          + binding (mission, initiative, session) and caps
  Notes             7          the six types and questions, as `notes` lists them;
                               pills for level, severity, priority; tabs Alerts, Open, ...
  Decisions         8
  Rules             (new)      rules.toml as rows, what `rules check` would do, the
                               steward's `every` and when it is next due; read-only
  Settings          0
```

- Questions either join Notes (as `notes` reads them) with a Questions tab, or keep their page and Notebooks is renamed Notes and says it excludes them. The name Notebooks goes either way, since `notebook` is the archive.
- Acts added under DEC-0028's last consequence, each showing its command and waiting for `y`: `k` acknowledge and `c` close an alert, `A` accept a risk, `v` activate a draft initiative, `D` done and `X` abandon an initiative, `X` abandon an open mission with no live session. Keys are placeholders; `d` and `x` are already taken (DEC-0061).
- A selected row with no act shows its next command on the key line, copyable: `run`, `orchestrate`, `merge` stay outside the view, but the view names them.
- The Live tab keeps the last ended session's log, marked ended, until another session of the mission starts.
- `minifactory` with no subcommand: print the help (exit 0), or open the view on a terminal and print `status` otherwise. Either needs a decision; today's output is a usage error with a wrong reason.

## Not verified

- Whether the decision ticket's text shows what superseded it.
- Whether `review.md` and `fix-brief-N.md` reach the mission drive, which would decide whether the Drive tab can show a problem's cause.
- That drive folders show as untracked in a repository without `init`.
- The view on a live `orchestrate` run: this audit read the code and ran the view only on empty repositories.
