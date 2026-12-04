# The factory's next shape: notes on `factory-shell.py`

`factory-shell.py` is `view-shell.py` with the product side added, on fake data. `view-shell.py` is the accepted reference for the view (DEC-0060 to DEC-0062) until DEC-0082, if accepted, puts this prototype in its place. Nothing here is decided. The parts below are proposed in DEC-0063 to DEC-0092: the hierarchy (0063), the pull request flow (0064), tickets (0065), questions (0066), the end of notes (0067), decisions (0068), the Product (0069), the Architecture (0070), research (0071), shaping and sketches (0072), health and cost (0073), settings and gates (0074), the bench (0075), the sidebar (0076), releases (0077), the checks page (0078), Production and Health (0079), the presentation of Cost (0080) boards everywhere (0081), this prototype as the reference with its keys (0082), the Inbox (0083), the tabs and saved views of every page (0084), missions without lanes (0085), the review as finders and verifiers, with the mission check as a job of the checks (0086), telemetry with measured precision under each rate (0087), improvements judged on replays (0088), knowledge that cites the code and is marked stale when it changes (0089), one local warehouse of raw events (0090), the agents' reports, the mailbox and the inspection (0091), and `minifactory agents` (0092).

Run it with `python3 docs/prototypes/factory-shell.py` (`--plain` for Unicode only, `--ascii` for ASCII).

## The hierarchy

```
Initiative ─► Pitch ─► Delivery ─► Mission ─► Ticket
 strategy      proposal  deliverable  execution  unit of work
 INI           PIT       DLV          MIS        DEF DBT RSK ALR TSK REQ QST
```

- An **initiative** is the result aimed at over a period: a measure, a target, the current value and its history, a status: `draft` → `planned` → `active` → `review` → `achieved`, or `dropped`. Anyone writes a draft; only an accepted decision plans it; a human starts it; at the end of its period a session writes its review (measure against target, the deliveries that served it, their cost) and the human closes it. It sits in the top group of the sidebar, under the Inbox; an agent may update the current value from a measure the CLI runs. Linear's initiative, the outcome at the top of an Opportunity Solution Tree.
- A **pitch** is a proposal from the shaping track. It never holds missions.
- A **delivery** is what DEC-0048 called an initiative: missions under one goal, with a drive of its scope. Its `origin` is a pitch (the bet created it), the steward (tickets it gathered, DEC-0051) or a human. `draft` → `planned` → `active` → `review` → `done`, or `abandoned`, with the initiative's glyphs; only an accepted decision plans it (the bet on its pitches, or `plan DLV-x`), the human starts it, and a review sets its goal against what merged before it is done. It sits under Build. DEC-0063 proposes the rename.
- A **mission** declares the tickets it `closes`.
- A **ticket** is work to do, of one type: bug (DEF), debt (DBT), risk (RSK), incident (ALR), task (TSK), request (REQ) or question (QST). Its status is `triage`, `backlog`, `shaping`, `planned`, `in progress`, `done` or `won't do`. Only `triage`, `backlog` and `won't do` are set by hand: `shaping` comes from a linked pitch, the others from the mission that closes it.

## The model in families

| Family | Entities | Nature | Where |
| --- | --- | --- | --- |
| Current state | Product: identity, glossary, features. Architecture: components, conventions, pitfalls, libraries, tools, third parties | one entry per thing, always "true now" | store |
| Why | Decision | written once; a status moves; its delta writes the current state | store |
| Evidence | Research | dated, with its sources; `current` or `stale` | store |
| Telemetry | Signal, time, cost | measured, never written by hand | store |
| Work | Initiative, Pitch, Delivery, Mission, Ticket (questions included), Release, Sketch, Bench, Check run | a life cycle | store |

There are no notes any more. What a note held has a home that says what it is: a trap is a pitfall of the Architecture, tied to its paths; research and watch are Research; work to do is a ticket; a free note is a file in the drive of its scope. Each piece belongs to what it concerns, so a check can tell when it goes stale.

A question is a ticket, not a family of its own: a session that asks lacked what it needed, and filling that gap is work. Its route, its answer and where the answer goes are below.

The code and what runs against it (tests, checks, outcome checks) stay in the tree. A session gets a local, read-only view of the store in `.minifactory/`, built for its role and mission (the Context tab of a session).

**Why the product is in the store and not in the tree.** The product has one truth, not one per branch; what a branch proposes is the delta its mission carries. A release freezes the product, which answers "what did v0.4 do". A product in the tree would also tie it to git for good, and a hosted store is on the horizon.

**Why the product changes only through deltas.** A description of "what is true now" rots silently: most repositories carry stale references to code (Tan, Wagner and Treude), and 23% of AI configuration files do (Treude and Baltes). A mission declares `+`, `~` or `-` on features, the reviewer checks it, the merge applies it, and `product check` refuses a live feature without an outcome check or a term of the glossary no feature uses.

**Why the product has a glossary.** An agent reads each word of the product in its everyday sense. A term says what a word means here and what it does not ("Word: a run between two Unicode word boundaries; not a run between spaces"), so the coder and the reviewer judge the code against the same meaning. It is injected into the sessions whose paths use it.

**Why the product is not loaded whole.** Context files do not raise agents' success rates and cost over 20% more (the ETH study of AGENTS.md). A session is given identity, its mission and the decisions marked to inject; the features, glossary terms, conventions and pitfalls linked to its paths are on disk; the rest is a command away.

## The flow

```
Sources ──► Triage ──► Shaping ──► Bet ──────► Delivery ─► Missions ─► Human ─────────► Release
 users,      tickets    pitch,      a human     active      coder,      optional:          a human
 issues,     accepted   sketches,   activates   DLV         checks,     outcome review     cuts it
 agents      or not     research    it                      reviewer    or validation
```

- **Sources.** A GitHub issue, a user's feedback, a review finding, an incident or an agent writes a ticket in `triage`. The Inbox shows them; a human accepts one into the backlog (`v`) or refuses it with a reason (`x`).
- **Two paths from the backlog.** Product work goes to shaping: a pitch links the requests it answers. Technical work does not need a pitch: the steward gathers tickets into a draft delivery, or a human writes a mission that closes one (`l`).
- **Shaping** holds ideation and conception. A pitch carries the problem, the appetite (what it is worth, not what it costs), a solution, rabbit holes, no-gos, the product delta it proposes, its research and its sketches. A human bets on a shaped pitch by accepting the decision it proposes: the bet creates a delivery, or adds the pitch to an active one; the author then writes its missions. This is Shape Up's betting table.
- **Sketches** are the space where a question is thought through before the code: prototypes, which run, mockups and text frames to compare, drawings. A sketch is a drive of the `sketch` scope, with a kind (`prototype`, `mockup`, `drawing`), a status (`active`, `in review`, `settled`, `archived`) and variants. Agents of the shaping track or a bench write it; a human chooses a variant; a mission links it as a resource, so its coder reads it in `.minifactory/sketches/`; the outcome review compares the result with the chosen variant. For a terminal product, the chosen variant is a text frame, which becomes the outcome check itself.
- **Outcome** is what a mission shows it did: terminal frames, screenshots, a benchmark, each pinned to a commit. Evidence at an older commit stays readable and does not count (Blume's rule).
- **Human** is the human gate between a valid review and the merge, whatever it asks: an outcome review, where the human compares the evidence with the chosen variant, or a plain validation. It runs when something asks for it: the mission (`outcome_review = "visual"`), its pitch, the project's gate policy (every mission, or every change to some paths), or an agent that asks for a human. Otherwise a valid review merges the pull request at once. `v` approves and merges, `c` sends the mission back with what to change.
- **Release** gathers deliveries and missions. Its bump and the skeleton of its notes are computed from the product deltas of its missions, as Changesets computes them from intent recorded with the work; its Fixed list comes from the tickets its missions close. Frozen, its unfinished missions slip to the next release (Linear's default). A candidate's outcome checks run on its exact commit. Cutting it is a human gate; the factory then makes the tag and the GitHub release, which is a view, never the source.

## Knowledge

Knowledge is what the factory knows and keeps true: the Product (identity, glossary, features: what it does and for whom), the Architecture (components; conventions, how the code is written here; pitfalls, what breaks if you do not know it; libraries and tools, each with its radar ring; third parties: what it is made with, how, and what it depends on), and the Decisions that trace why both are as they are. It is the first section of the sidebar, after the top group, because every role reads it before it works. `product check` and `architecture check` keep the two current pages honest.

## The Bench

A **bench** is an agentic pipeline for a rational decision: a problem goes in, a recommended solution comes out, whether the problem is technical (which library), product (which behaviour) or process. The human, the product role or the steward states it. Its stages:

1. **Frame**: the problem, its constraints, taken from the decisions and the architecture, and its weighted criteria (`must`, `high`, `low`).
2. **Research**: candidates gathered, those that break a constraint dropped with their reason.
3. **Options**: the survivors, side by side.
4. **Try**: a session per option does the same small task in a throwaway worktree or a sketch, measured by the same script.
5. **Workshop**: a human gate in a loop. The bench shows what it found; the human answers in the view (`a`), with `minifactory bench feedback`, or from their own Claude with `minifactory bench workshop BEN-x`, which pulls the bench and pushes back what they said. Each round records who spoke, where, what was said and what it changed (a criterion, an option, a must). The bench tries again, and the loop runs until the human is satisfied.
6. **Recommend**: an option, with its confidence and the evidence.
7. **Decide**: a human chooses (`minifactory bench choose`); the choice is written as a proposed decision, and as architecture entries when it is technical.

Its states: `asked`, `researching`, `trying`, `workshop` (in the Inbox when it waits on the human), `recommended` (in the Inbox), `decided`, `dropped`. A bench ends in a decision; a sketch ends in a chosen variant, and a bench may open one to show its options.

## Production, Health and the inspection

Production says how fast the factory produces; Health, how well it works with you and what to improve. Production has two sections:

- **Overview**: the line of stations (queue, coding, checks, review, your gate, merged) over 30 days, each with its median time and its yield at the first try, and the bottleneck; the first pass yield; output (missions merged a week) and lead time (hours from ready to merged); activity as GitHub's contribution graph, in the theme's colours; stoppages, what stopped a mission and the hours lost, with who answered the questions.
- **Time**: where a mission's time goes from ready to merged, phase by phase: queue, coder, checks, fix rounds, review, waiting on the human. One bar for the last 30 days, one bar a mission on a common scale, so a mission that waits on a person stands out from one that works.

Health has four: Overview (the signals: the rates, the measures, by role), Mailbox (the groups of signals and of the agents' own reports), Inspections (the service book) and Improvements (what the inspection proposes).

- **Rates**: the share of the human's messages to agents that carry a correction, a steering remark, a repetition or a sign of frustration, each with its precision measured on the human's monthly sample (DEC-0087), over 30 days, against the 30 days before (Blume's "Signal rates"). Each rate shows its sample and its percentile across the projects of the factory. Under 50 messages, a rate is shown but not compared: a delta on a small sample is noise.
- **Measured by the CLI**: minutes per mission, review rounds, check time, refusals. These need no agent: the CLI's log has them.
- **By role**: the rates split by the role of the session the message went to, so the role to fix first stands out.
- **Mailbox**: every signal lands here (measured, felt, and reported by an agent with `minifactory report`, DEC-0091), grouped by cause. A report is checked against the events: corroborated, contradicted or uncheckable. Three signals from two sessions make a cluster ask for an improvement (Blume's threshold). Two kinds come for free from the context record: a review finding that breaks a decision the session was given is "rule ignored"; one that breaks a decision it was not given is "context missing".
- **Inspections**: the inspection agent (`minifactory agents inspection run`, DEC-0091 and DEC-0092) runs every 50 missions or on demand. Each report gives every checkpoint green, orange or red against the last one, what it sorted from the mailbox and what it made of it.
- **The inspection** reads the events, the mailbox and the transcripts of the sessions the CLI launched, and proposes changes. Each proposal states what is measured now, the expected gain, the cost, the payback in missions, its confidence and a trial with a criterion. An idea under the bar is not proposed, only counted: the aim is time that pays for itself, not a microsecond. A human starts the trial or dismisses it with a reason the next run reads; after the trial, the human keeps or reverts it on what was measured.

## Checks

The repository is public, so GitHub's runners are free, and the factory uses GitHub officially. A mission's flow becomes: in progress, **checks**, in review, **human** when a gate asks for one, merged (DEC-0064 proposes it).

- When the coder is done, minifactory pushes the branch and opens a pull request. It writes the title and body from the mission and the coder's report: milestones, closed tickets, product delta, fix rounds. The PR tab of a mission shows it.
- GitHub Actions runs the project's workflow on the merged result (`refs/pull/N/merge`). Jobs run side by side unless one `needs` another; `if` skips a job; a `matrix` runs it once per value.
- A failure goes back to the coder as a fix round. No agent reads it first: the fix item carries the failing job's log, and the coder reads it.
- The reviewer starts only when the checks pass at the pull request's head. A valid verdict makes minifactory merge the pull request, or wait for the human gate first; a conflict goes back to the coder (DEC-0042).

The Checks page lists the workflow runs, newest first, each with a strip of its jobs and what it led to. A run opens on its graph, drawn as GitHub Actions draws a workflow: a column per stage, a line from what a job needs to the job, a skipped job greyed with its condition. Logs shows each job's output, Sent back what the coder got, `ci.yml` the workflow. A mission has a PR tab and a Checks tab.

## Cost

Cost is a page of its own, in sections with titles in capitals as Health's. On top, four figures without frames: the budget used first (the share spent, the amounts spent and left, a bar spent in colour and left in grey, and where this pace ends the month), then spent against last month, the average cost of a merged mission over the last 12, and the share of input read from the cache. Then the spend a day over 30 days, against its average. Then the month by operation (coder, reviewer, fixer, author, steward, bench spikes, inspection, product) as a Gantt of shares: the names on the left, each block starting where the one above ends, its share written in it. Under it, by model (with the sessions each ran) and each delivery against the appetite its pitch set. A delivery past its appetite asks the human whether to go on, as Shape Up's circuit breaker does. Last, the missions that cost the most this month.

## Questions

A question is a ticket of type `QST`. It goes first to an agent that can answer it from the record (the author of the mission, or the product role), then to the human. It is blocking or not (DEC-0049); a non-blocking one shows what the agent assumes if nobody answers (Blume's "If unanswered"), and an assumed answer can still be contradicted (`c`), which reopens the work that relied on it. Closing it says where the answer goes, so the next session does not ask again: local to the mission, a decision, a term or a feature of the Product, a convention or a pitfall of the Architecture, or a ticket.

Health counts the questions per mission, split by who answered. An agent that answered from the record means the knowledge existed and was not injected: an injection problem the inspection can act on. Only the human could answer: the knowledge was missing.

## Decisions

A decision is the trace of a choice that matters, written to be read fast and in plain words:

- what is decided, in one or two sentences;
- **we gain**, **we risk**;
- a **size**, `XS` to `XL`, with what it means ("1 mission");
- "review it if": the condition that would make it wrong;
- its kind: `product`, `architecture` or `process`.

It carries a **delta**: drafts of the entries it writes in the Product and the Architecture (`+`, `~`, `-`). Accepting it applies the delta; the entries it adds are `proposed`, and a merged mission turns them `live`, with its evidence. A mission never adds an entry. A delta names the version of each entry it was written on; if another decision changed that entry first, accepting is refused and the decision goes back to draft. Superseding a decision undoes nothing: the new one carries the inverse delta.

Not every change is a decision: the aim is to trace the moves that matter. Some moves need one. A bet is one: only an accepted decision authorizes a bet on a pitch, so `b` on a shaped pitch writes a proposed decision, and accepting it is the bet. A bench ends in one, and so does a question whose answer binds future work.

## Research

Research is what was learnt outside the code: a benchmark, a survey, a study, or a watch kept current. It has its finding, its sources, when it was last checked, and what it feeds: pitches, benches, sketches, decisions, a library or a tool. It goes `stale` after a period, or when a source changes; `r` asks a session to check it again. It sits under Discovery, beside the Bench that produces much of it.

## Gates

Each project sets a policy per gate: `human` (a human acts), `veto 2h` (it passes unless a human refuses within two hours) or `auto`. The policy is in the factory's Settings; Enter cycles it. Accepting a decision (and so a bet) and cutting a release stay `human`; a policy never changes who the actor of a gate is (DEC-0010), only whether that actor must act.

## The sidebar

Home and Inbox on top; then, after a blank row, Initiatives, Decisions and Tickets, what steers everything else; then four sections, then Preferences. Initiatives come first because everything under them serves one: triage, shaping and deliveries are judged by the result an initiative aims at. Decisions follow because they authorize the moves that matter (a plan, a bet) and write the Product and the Architecture. Tickets sit above the sections because they feed both sides: a request goes to shaping, debt or a risk to a delivery the steward gathers.

- **Knowledge**: Product, Architecture.
- **Discovery**: Shaping, Research, Sketches, Bench.
- **Build**: Deliveries, Missions, Checks, Releases.
- **Factory**: Production, Health, Cost, Sessions, Drives, Settings.

Settings are the factory's: the model and effort of each role, the flow (fix rounds, merge method, gating workflow, sessions at once, the steward's and the inspection's cadence, the monthly budget) and the gate policies. Preferences are the person's: theme, motion, backdrop. They are apart because a setting changes what the factory does for everyone, a preference only how one person sees it.

A drive's files show as an editor's window: one frame around the explorer and the file, the file's name in its border, where it was saved at the bottom.

Tab and Shift-Tab move between the sections of a page; `<` moves to the sidebar and back. The digits jump: 1 Home, 2 Inbox, 3 Initiatives, 4 Tickets, 5 Product, 6 Shaping, 7 Missions, 8 Production, 9 Health, 0 Cost.

## Smaller additions

- Every record that moves through states has a board as well as a list (`t`): Initiatives, Tickets and each ticket type, Missions, Sessions, Shaping, Sketches, Bench, Deliveries, Releases. A column is a state; a state off the board (dropped, abandoned, archived) shows in a list view.

- A decision carries "review it if": the condition that would make it wrong. Rules outlive the failures that caused them (*Lessons Outlive Their Failures*).
- `architecture check` reports a component whose path is gone, a library or tool no decision backs, and a convention only reviews enforce that they keep finding broken, since a lint would save those findings.
- A convention names where it comes from (a decision, CLAUDE.md) and what enforces it: a lint, a check, or only the review. It is injected into the sessions whose paths it covers, as a glossary term is. A tool says where it runs: on the human's machine, in the checks, in the sessions.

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
