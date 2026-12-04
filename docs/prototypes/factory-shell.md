# The factory's next shape: notes on `factory-shell.py`

`factory-shell.py` is `view-shell.py` with the product side added, on fake data. `view-shell.py` stays the accepted reference for the view (DEC-0060 to DEC-0062). Nothing here is decided: each part below needs its own decision before it is built.

Run it with `python3 docs/prototypes/factory-shell.py` (`--plain` for Unicode only, `--ascii` for ASCII).

## The hierarchy

```
Initiative ─► Pitch ─► Delivery ─► Mission ─► Ticket
 strategy      proposal  deliverable  execution  unit of work
 INI           PIT       DLV          MIS        DEF DBT RSK ALR TSK REQ
```

- An **initiative** is the result aimed at over a period: a measure, a target, the current value and its history, a status (`active`, `achieved`, `dropped`). It sits under Product. A human creates it and moves its status; an agent may update the current value from a measure the CLI runs. Linear's initiative, the outcome at the top of an Opportunity Solution Tree.
- A **pitch** is a proposal from the shaping track. It never holds missions.
- A **delivery** is what DEC-0048 called an initiative: missions under one goal, with a drive and notes of its scope. Its `origin` is a pitch (the bet created it), the steward (tickets it gathered, DEC-0051) or a human. `draft` → `active` → `done` or `abandoned`; activation is the bet, a human gate. It sits under Build. DEC-0063 proposes the rename.
- A **mission** declares the tickets it `closes`.
- A **ticket** is work to do, of one type: bug (DEF), debt (DBT), risk (RSK), incident (ALR), task (TSK) or request (REQ). Its status is `triage`, `backlog`, `shaping`, `planned`, `in progress`, `done` or `won't do`. Only `triage`, `backlog` and `won't do` are set by hand: `shaping` comes from a linked pitch, the others from the mission that closes it.

## The model in families

| Family | Entities | Nature | Where |
| --- | --- | --- | --- |
| Rules | Decision | written once; a status moves | store |
| Knowledge | Note: trap, note, research, watch | written once; `active` or `obsolete` | store |
| Questions | Question | routed, then answered or assumed | store |
| Signals | Signal, cost | measured, never written by hand | store |
| Current state | Product map: identity, features, concepts. Stack: architecture, tech | one entry per thing, always "true now" | store |
| Work | Initiative, Pitch, Delivery, Mission, Ticket, Release, Workspace, Bench, Check run | a life cycle | store |

A ticket is not a note. A note says what is known and stays true or goes obsolete; a ticket says what is to be done and ends closed by a mission or refused. Mixing them, as DEC-0046 does with defects and debt, gives notes a life cycle they do not have and leaves work without a status a board can show.

The code and what runs against it (tests, checks, outcome checks) stay in the tree. A session gets a local, read-only view of the store in `.minifactory/`, built for its role and mission (the Context tab of a session).

**Why the product map is in the store and not in the tree.** The product has one truth, not one per branch; what a branch proposes is the delta its mission carries. A release freezes the map, which answers "what did v0.4 do". A map in the tree would also tie it to git for good, and a hosted store is on the horizon.

**Why the map changes only through deltas.** A description of "what is true now" rots silently: most repositories carry stale references to code (Tan, Wagner and Treude), and 23% of AI configuration files do (Treude and Baltes). A mission declares `+`, `~` or `-` on features, the reviewer checks it, the merge applies it, and `map check` refuses a live feature without an outcome check or a concept no feature uses.

**Why the map is not loaded whole.** Context files do not raise agents' success rates and cost over 20% more (the ETH study of AGENTS.md). A session is given identity, its mission and the decisions marked to inject; the features, concepts and notes linked to its paths are on disk; the rest is a command away.

## The flow

```
Sources ──► Triage ──► Shaping ──► Bet ──────► Delivery ─► Missions ─► Outcome review ─► Release
 users,      tickets    pitch,      a human     active      coder,      optional,          a human
 issues,     accepted   workspaces, activates   DLV         reviewer    human              cuts it
 agents      or not     research    it
```

- **Sources.** A GitHub issue, a user's feedback, a review finding, an incident or an agent writes a ticket in `triage`. The Inbox shows them; a human accepts one into the backlog (`v`) or refuses it with a reason (`x`).
- **Two paths from the backlog.** Product work goes to shaping: a pitch links the requests it answers. Technical work does not need a pitch: the steward gathers tickets into a draft delivery, or a human writes a mission that closes one (`l`).
- **Shaping** holds ideation and conception. A pitch carries the problem, the appetite (what it is worth, not what it costs), a sketch, rabbit holes, no-gos, the map delta it proposes, its research notes and its workspaces. A human bets on a shaped pitch: the bet creates a delivery, or adds the pitch to an active one; the author then writes its missions. This is Shape Up's betting table.
- **Workspaces** are where the product is built before the code: prototypes and concepts. A workspace is a drive of the `workspace` scope, with a kind, a status (`active`, `in review`, `settled`, `archived`) and variants. Agents of the shaping track write it; a human chooses a variant; a mission links it as a resource, so its coder reads it in `.minifactory/workspaces/`; the outcome review compares the result with the chosen variant. For a terminal product, the chosen variant is a text frame, which becomes the outcome check itself.
- **Outcome** is what a mission shows it did: terminal frames, screenshots, a benchmark, each pinned to a commit. Evidence at an older commit stays readable and does not count (Blume's rule). The **Outcome review** is an optional human step between the review and the merge. It runs when something asks for it: the mission (`outcome_review = "visual"`), its pitch, a project setting that sends every mission there, or an agent that asks for a human. Otherwise the mission goes from a valid review to the merge as today.
- **Release** gathers deliveries and missions. Its bump and the skeleton of its notes are computed from the map deltas of its missions, as Changesets computes them from intent recorded with the work; its Fixed list comes from the tickets its missions close. Frozen, its unfinished missions slip to the next release (Linear's default). A candidate's outcome checks run on its exact commit. Cutting it is a human gate; the factory then makes the tag and the GitHub release, which is a view, never the source.

## Stack and the Bench

The product and the technical side are apart. The Map says what the product does and for whom; the Stack says what it is made with: the architecture, the tech radar, and the Bench.

A **bench** answers "which technology for this problem?" before anyone builds on one, as `forgeron-sh/bench` does for its own stack. The human, the product role or the steward states the problem. Its constraints come from the decisions and the tech radar, its criteria are weighted (`must`, `high`, `low`). Research drops the candidates that break a constraint, each with its reason. A spike session per surviving candidate does the same small task in a throwaway worktree, measured by the same script: lines, binary size, build time, tests passed. The bench recommends, with its confidence; a human chooses (`minifactory bench choose`), and the choice is written as a proposed decision and tech radar entries. A bench is technical and ends in a decision written in the MADR format; a workspace is product and ends in a chosen variant.

Its states: `asked`, `researching`, `spiking`, `recommended` (in the Inbox), `decided`, `dropped`.

## Signals and the optimizer

Signals are about the factory, not the code.

- **Rates**: the share of the human's messages to agents that carry a correction, a steering remark or a sign of frustration, over 30 days, against the 30 days before (Blume's "Signal rates"). Each rate shows its sample and its percentile across the projects of the factory. Under 50 messages, a rate is shown but not compared: a delta on a small sample is noise.
- **Measured by the CLI**: minutes per mission, review rounds, check time, refusals. These need no agent: the CLI's log has them.
- **Cost**: per mission, per role and per delivery against its appetite. A delivery that spends past its appetite asks the human whether to go on, as Shape Up's circuit breaker does.
- **Clusters**: signals with one cause. Three signals from two sessions make a cluster ask for an improvement (Blume's threshold). Two kinds come for free from the context record: a review finding that breaks a decision the session was given is "rule ignored"; one that breaks a decision it was not given is "context missing".
- **The optimizer** is an agent role run every N missions. It reads the telemetry, the clusters and the transcripts of the sessions the CLI launched, and proposes changes. Each proposal states what is measured now, the expected gain, the cost, the payback in missions, its confidence and a trial with a criterion. An idea under the bar is not proposed, only counted: the aim is time that pays for itself, not a microsecond. A human starts the trial or dismisses it with a reason the next run reads; after the trial, the human keeps or reverts it on what was measured.

## Checks

The agents run in Claude's cloud sessions; a small server runs the orchestrator and builds nothing. GitHub Actions no longer gates anything, so the checks run where an agent already is: in the reviewer's session, on the merged result (DEC-0064 proposes it).

- `.minifactory/checks.toml` (DEC-0023) grows from an ordered list into jobs. A job runs side by side with the others unless it `needs` one; `if` skips it when its condition is false (`changed('Cargo.lock')`, `mission.outcome_review`); a `matrix` runs it once per value. One container runs them all, so `build` is paid once and `test` and `doc` reuse it.
- The reviewer merges the base into the branch and runs `minifactory checks --record`. The CLI, not the agent, writes the result on `refs/minifactory/checks/<commit>`. The orchestrator moves the base only when a passing result exists for that exact commit; a run at an older commit is stale and does not count.
- A failure goes back to the coder as a fix round, with a brief the reviewer writes from the output (`write-fix-brief`), as a merge conflict does (DEC-0042). Nothing waits in the Inbox.

The Checks page lists the runs, newest first, each with a strip of its jobs. A run opens on its graph, drawn as GitHub Actions draws a workflow: a column per stage, a line from what a job needs to the job, a skipped job greyed with its condition. Logs shows each job's output, Brief what the reviewer made of a failure, `checks.toml` the file. A mission has a Checks tab with its own runs.

## Questions

A question is its own family, not a note: it has a recipient and an end. It goes first to an agent that can answer it (the author of the mission, or the product role), then to the human. Its states are `open`, `answered` and `assumed`. A non-blocking question shows what the agent assumes if nobody answers (Blume's "If unanswered", DEC-0049); an assumed answer can still be contradicted (`c`), which reopens the work that relied on it. Closing a question says what the answer became: nothing beyond the session, a decision, a note or a ticket.

## Gates

Each project sets a policy per gate: `human` (a human acts), `veto 2h` (it passes unless a human refuses within two hours) or `auto`. The policy is in Settings; Enter cycles it. Activating a delivery (the bet), accepting a decision and cutting a release stay `human`; a policy never changes who the actor of a gate is (DEC-0010), only whether that actor must act.

## The sidebar

Five sections and Settings:

- **Product**: Map, Initiatives, Shaping, Workspaces.
- **Stack**: Architecture, Tech, Bench.
- **Build**: Tickets (one page per type under it), Deliveries, Missions, Releases.
- **Factory**: Sessions, Checks, Signals, Drives.
- **Ledger**: Decisions, Questions, Notebook.

Tab and Shift-Tab move between the sections of a page; `<` moves to the sidebar and back. The digits jump: 1 Home, 2 Inbox, 3 Map, 4 Shaping, 5 Tickets, 6 Missions, 7 Releases, 8 Sessions, 9 Signals, 0 Settings.

## Smaller additions

- A decision carries "review it if": the condition that would make it wrong. Rules outlive the failures that caused them (*Lessons Outlive Their Failures*).
- `stack check`, on Architecture and Tech, reports a component whose path is gone, a radar entry no decision backs, and a dependency the radar does not list.

## Sources

- Blume documentation: concepts, evidence, outcome review, improvements, requests. https://blume.codes/docs
- Blacksmith Proof: running a change and posting its recordings to the pull request. https://docs.blacksmith.sh/proof/overview.md
- Gloaguen et al., *Evaluating AGENTS.md*, arXiv 2602.11988.
- Treude and Baltes, *Context Rot in AI-Assisted Software Development*, arXiv 2606.09090.
- *Lessons Outlive Their Failures: A Case Study of Rules for AI Coding Agents*, arXiv 2610.32578.
- Tan, Wagner and Treude, outdated code references in documentation, Empirical Software Engineering 29(1), 2024.
- OpenSpec: specs as the current truth, changes as deltas. https://github.com/Fission-AI/OpenSpec
- Kiro steering files: product, tech and structure. https://kiro.dev/docs/steering/
- Shape Up: shaping, appetite, betting. https://basecamp.com/shapeup
- Thoughtworks Technology Radar: adopt, trial, assess, hold. https://www.thoughtworks.com/radar/faq
- Linear Releases. https://linear.app/docs/releases
- Linear Initiatives. https://linear.app/docs/initiatives
- Teresa Torres, Opportunity Solution Trees. https://www.producttalk.org/opportunity-solution-trees/
- MADR: Markdown Architectural Decision Records. https://adr.github.io/madr/
- Changesets. https://github.com/changesets/changesets
