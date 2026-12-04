# The factory's next shape: notes on `factory-shell.py`

`factory-shell.py` is `view-shell.py` with the product side added, on fake data. `view-shell.py` stays the accepted reference for the view (DEC-0060 to DEC-0062). Nothing here is decided: each part below needs its own decision before it is built.

Run it with `python3 docs/prototypes/factory-shell.py` (`--plain` for Unicode only, `--ascii` for ASCII).

## The model in three families

| Family | Entities | Nature | Where |
| --- | --- | --- | --- |
| History | Decision, Note, Signal | written once; a status moves, the text is replaced, never edited | store |
| Current state | Product map: identity, features, concepts. Stack: architecture, tech | one entry per thing, always "true now" | store |
| Work | Initiative, Pitch, Mission, Release, Workspace, Bench | a life cycle | store |

The code and what runs against it (tests, checks, outcome checks) stay in the tree. A session gets a local, read-only view of the store in `.minifactory/`, built for its role and mission (the Context tab of a session).

**Why the product map is in the store and not in the tree.** The product has one truth, not one per branch; what a branch proposes is the delta its mission carries. A release freezes the map, which answers "what did v0.4 do". A map in the tree would also tie it to git for good, and a hosted store is on the horizon.

**Why the map changes only through deltas.** A description of "what is true now" rots silently: most repositories carry stale references to code (Tan, Wagner and Treude), and 23% of AI configuration files do (Treude and Baltes). A mission declares `+`, `~` or `-` on features, the reviewer checks it, the merge applies it, and `map check` refuses a live feature without an outcome check or a concept no feature uses.

**Why the map is not loaded whole.** Context files do not raise agents' success rates and cost over 20% more (the ETH study of AGENTS.md). A session is given identity, its mission and the decisions marked to inject; the features, concepts and notes linked to its paths are on disk; the rest is a command away.

## The flow

```
Ideation ─► Conception ─► Planning ─► Integration ─► Outcome review ─► Release
 notes       workspaces    bet          missions        optional,          a human
 (IDA)       pitch         missions     coder,          human              cuts it
             research      written      reviewer
```

- **Shaping** holds ideation and conception. A pitch carries the problem, the appetite (what it is worth, not what it costs), a sketch, rabbit holes, no-gos, the map delta it proposes, its research notes and its workspaces. A human bets on a shaped pitch; the author then writes its missions. This is Shape Up's betting table.
- **Workspaces** are where the product is built before the code: prototypes, concepts, benchmarks. A workspace is a permanent drive with a kind, a status (`active`, `in review`, `settled`, `archived`) and variants. Agents of the shaping track write it; a human chooses a variant; a mission links it as a resource, so its coder reads it in `.minifactory/workspaces/`; the outcome review compares the result with the chosen variant. For a terminal product, the chosen variant is a text frame, which becomes the outcome check itself.
- **Outcome** is what a mission shows it did: terminal frames, screenshots, a benchmark, each pinned to a commit. Evidence at an older commit stays readable and does not count (Blume's rule). The **Outcome review** is an optional human step between the review and the merge. It runs when something asks for it: the mission (`outcome_review = "visual"`), its pitch, a project setting that sends every mission there, or an agent that asks for a human. Otherwise the mission goes from a valid review to the merge as today.
- **Release** gathers initiatives and missions. Its bump and the skeleton of its notes are computed from the map deltas of its missions, as Changesets computes them from intent recorded with the work. Frozen, its unfinished missions slip to the next release (Linear's default). A candidate's outcome checks run on its exact commit. Cutting it is a human gate; the factory then makes the tag and the GitHub release, which is a view, never the source.

## Stack and the Bench

The product and the technical side are apart. The Map says what the product does and for whom; the Stack says what it is made with: the architecture, the tech radar, and the Bench.

A **bench** answers "which technology for this problem?" before anyone builds on one, as `forgeron-sh/bench` does for its own stack. The human, the product role or the steward states the problem. Its constraints come from the decisions and the tech radar, its criteria are weighted (`must`, `high`, `low`). Research drops the candidates that break a constraint, each with its reason. A spike session per surviving candidate does the same small task in a throwaway worktree, measured by the same script: lines, binary size, build time, tests passed. The bench recommends, with its confidence; a human chooses (`minifactory bench choose`), and the choice is written as a proposed decision and tech radar entries. A bench is technical and ends in a decision; a workspace is product and ends in a chosen variant.

Its states: `asked`, `researching`, `spiking`, `recommended` (in the Inbox), `decided`, `dropped`.

## Signals and the optimizer

Signals are about the factory, not the code.

- **Rates**: the share of the human's messages to agents that carry a correction, a steering remark or a sign of frustration, over 30 days, against the 30 days before (Blume's "Signal rates").
- **Measured by the CLI**: minutes per mission, review rounds, check time, refusals. These need no agent: the CLI's log has them.
- **Clusters**: signals with one cause. Three signals from two sessions make a cluster ask for an improvement (Blume's threshold). Two kinds come for free from the context record: a review finding that breaks a decision the session was given is "rule ignored"; one that breaks a decision it was not given is "context missing".
- **The optimizer** is an agent role run every N missions. It reads the telemetry, the clusters and the transcripts of the sessions the CLI launched, and proposes changes. Each proposal states what is measured now, the expected gain, the cost, the payback in missions, its confidence and a trial with a criterion. An idea under the bar is not proposed, only counted: the aim is time that pays for itself, not a microsecond. A human starts the trial or dismisses it with a reason the next run reads; after the trial, the human keeps or reverts it on what was measured.

## Notes hold every written record

Decisions and questions are two types of note, beside defects, debt, risks, traps, ideas, research and watch. Notes is one page with all of them; under it in the sidebar, each type has its own page, and a decision or a question keeps its own ticket. One place answers "what has been written down about this", whatever its type.

The sidebar has five sections: Product (map, shaping, workspaces, releases), Stack (architecture, tech, bench), Build (initiatives, missions), Factory (sessions, signals, drives) and Ledger (notes).

## Smaller additions

- A non-blocking question shows what the agent assumes if nobody answers (Blume's "If unanswered", DEC-0049).
- A decision carries "review it if": the condition that would make it wrong. Rules outlive the failures that caused them (*Lessons Outlive Their Failures*).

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
- Changesets. https://github.com/changesets/changesets
