# Plan: missions for DEC-0063 to DEC-0092

Twenty-three missions, MIS-0123 to MIS-0145, implement the decisions accepted on 2026-12-04. Each is a vertical slice (model, store, CLI, view, tests) sized for one to two agent-days and one pull request; its milestones are commits. All are `draft` until the human validates them.

## Before the first wave

- **PR #100 is merged first.** Its missions run to MIS-0122 and its code (notes, initiatives, lanes, the view of its own view decision, the steward) is what these missions migrate. Every mission here is written against `main` after that merge. A mission whose base lacks MIS-0122 stops.
- **PR #100's decisions are renumbered** (DEC-0093 and up, in another thread). Two of them contradict accepted decisions here, and a renumbered decision would look newer than the ones that replace it:
  - "A commit is tested in full once" has the reviewer rerun tests and the orchestrator merge locally. DEC-0064 and DEC-0085 replace both.
  - "The view follows today's model" keeps a Notes page, a Project page on `0` and Settings on `,`. DEC-0067, DEC-0074, DEC-0076 and DEC-0082 replace those parts.

  Which parts of them stand is the human's call (only a human changes a decision's status). The missions follow DEC-0063 to DEC-0092 where they disagree.

## Waves

A wave starts when the missions it depends on are merged. Missions in one wave touch different modules. Every mission still adds a line to a few shared files (`crates/minifactory-cli/src/cli.rs`, `crates/minifactory-model/src/lib.rs`, `id.rs`, the view's page table), and the second to merge rebases on the first; no two missions in a wave change the same function.

| Wave | Missions in parallel | Main modules |
| --- | --- | --- |
| 1 | MIS-0123 factory shell | `cli/view` only |
| | MIS-0124 no lanes, mission check | model `entity`, `flow`, `rule`; cli `plan`, `run`, `check`; skills; CI |
| | MIS-0125 event warehouse, `cli` source | model `event`; new crate `minifactory-events`; cli `events` |
| 2 | MIS-0126 deliveries and initiatives | model `initiative`, `delivery`; store; cli `delivery`, `initiative`; view pages |
| | MIS-0127 a mission goes through a pull request | model `flow`, `github`; cli `orchestrate`, `merge`, `run`, `github` |
| 3 | MIS-0128 factory Settings and gate policies | model `settings`, `gate`; cli `settings`, `actor`; view Settings |
| | MIS-0130 Checks page, `checks` source | `cli/view` checks; `minifactory-events` source |
| 4 | MIS-0129 tickets | model `ticket`, `note`; cli `ticket`, `mission`, `rules`; view Tickets |
| | MIS-0131 `agents` namespace | model `agent`; cli `agents`, `run`, `instructions` |
| 5 | MIS-0132 questions are tickets | model and cli `question`; view Questions |
| | MIS-0134 review pipeline | model and cli `review`; review skills |
| | MIS-0135 agent tool, transcript and git sources | `minifactory-events`; cli `run` receiver |
| 6 | MIS-0133 decisions with deltas, the Product | model `decision`, `knowledge`, `product`; view Decisions, Product |
| 7 | MIS-0136 Architecture and pitfalls | model `architecture`, `trap`; cli `architecture`; view |
| | MIS-0142 releases | model and cli `release`; view Releases |
| 8 | MIS-0137 research, end of notes | model `research`, note removal; view Research |
| 9 | MIS-0138 shaping: pitches and sketches | model `pitch`, `sketch`, `drive`; view Shaping, Sketches |
| | MIS-0140 context brief and injection | model `context`; cli `context`, `run` |
| 10 | MIS-0139 Production, Health, Cost | `minifactory-events` views; view pages |
| | MIS-0141 the Bench | model and cli `bench`; view Bench |
| 11 | MIS-0143 friction, mailbox, inspection | model `friction`, `inspection`; cli `report`, `inspection` |
| 12 | MIS-0144 classified signals, clusters | model `signal`, `cluster` |
| 13 | MIS-0145 replay set, improvements | model `replay`, `improvement`; cli `replay` |

MIS-0125 (warehouse) depends on nothing else and can run beside any wave until MIS-0135 needs it.

## Dependencies

| Mission | Needs |
| --- | --- |
| MIS-0123 | PR #100 |
| MIS-0124 | PR #100 |
| MIS-0125 | PR #100 |
| MIS-0126 | MIS-0123 |
| MIS-0127 | MIS-0124 |
| MIS-0128 | MIS-0126, MIS-0127 |
| MIS-0129 | MIS-0126, MIS-0127, MIS-0128 |
| MIS-0130 | MIS-0123, MIS-0125, MIS-0127 |
| MIS-0131 | MIS-0127, MIS-0128 |
| MIS-0132 | MIS-0128, MIS-0129 |
| MIS-0133 | MIS-0126, MIS-0129, MIS-0132 |
| MIS-0134 | MIS-0124, MIS-0127, MIS-0129 |
| MIS-0135 | MIS-0125, MIS-0131 |
| MIS-0136 | MIS-0133 |
| MIS-0137 | MIS-0129, MIS-0131, MIS-0132, MIS-0136 |
| MIS-0138 | MIS-0126, MIS-0129, MIS-0131, MIS-0133, MIS-0137 |
| MIS-0139 | MIS-0130, MIS-0134, MIS-0135, MIS-0138 |
| MIS-0140 | MIS-0133, MIS-0134, MIS-0136, MIS-0137 |
| MIS-0141 | MIS-0131, MIS-0133, MIS-0136, MIS-0137, MIS-0138 |
| MIS-0142 | MIS-0127, MIS-0128, MIS-0129, MIS-0133 |
| MIS-0143 | MIS-0125, MIS-0131, MIS-0134, MIS-0139 |
| MIS-0144 | MIS-0135, MIS-0139, MIS-0140, MIS-0143 |
| MIS-0145 | MIS-0128, MIS-0139, MIS-0143, MIS-0144 |

## What PR #100's code becomes

| Code after PR #100 | Becomes | Mission |
| --- | --- | --- |
| `initiative` in model, store (`activate_initiative`), CLI and the Initiatives page | delivery (`DLV`), plus a new strategic initiative | MIS-0126 |
| the steward proposing initiatives | the steward proposing draft deliveries | MIS-0126, launched as a factory agent by MIS-0131 |
| notes `DEF`, `DBT`, `RSK`, `ALR`, `NTE` | tickets; `NTE` as project drive files | MIS-0129 |
| notes `QST` | `QST` tickets with a route | MIS-0132 |
| notes `TRP` | Architecture pitfalls | MIS-0136 |
| notes `RES`, `WAT`; the note family and `minifactory notes` | research entries; removed | MIS-0137 |
| rules selecting notes (DEC-0050) | rules selecting tickets, pitfalls, research | MIS-0129, MIS-0137 |
| `Lane`, `--lane`, `{lane}`, the full-lane review, FLOW.md lanes | removed | MIS-0124 (view pills in MIS-0123) |
| the local merge and `checks.toml` on the merged result | the pull request, checked by GitHub Actions | MIS-0127 |
| the reviewer rerunning tests | the reviewer reads; then the pipeline | MIS-0124, MIS-0134 |
| Workshop and Ledger, Notes page, Project page on `0`, Settings on `,` | DEC-0076's sidebar, Preferences; the Project page's facts in the warning line and Settings › Agents | MIS-0123, MIS-0128 |
| `minifactory agents` (writes `AGENTS.md`), `minifactory instructions` | `agents file`, `agents <name> instructions` | MIS-0131 |
| `agent.toml`'s role-to-model map | factory Settings | MIS-0128 |
| drive scope `initiative` | scope `delivery`; new scope `sketch` | MIS-0126, MIS-0138 |

## Decisions covered

| Decision | Missions |
| --- | --- |
| DEC-0063 delivery and initiative | MIS-0126 |
| DEC-0064 pull request | MIS-0127 |
| DEC-0065 tickets | MIS-0129 |
| DEC-0066 questions | MIS-0132 |
| DEC-0067 notes retired | MIS-0129, MIS-0136, MIS-0137 |
| DEC-0068 decision template and delta | MIS-0126 (plan), MIS-0133, MIS-0138 (bet) |
| DEC-0069 Product | MIS-0133, MIS-0140 |
| DEC-0070 Architecture | MIS-0136, MIS-0140 |
| DEC-0071 Research | MIS-0137 |
| DEC-0072 pitches and sketches | MIS-0138 |
| DEC-0073 Health and Cost | MIS-0139, MIS-0144, MIS-0145 |
| DEC-0074 Settings and gates | MIS-0128 (Preferences in MIS-0123) |
| DEC-0075 Bench | MIS-0141 |
| DEC-0076 sidebar | MIS-0123, then each page's mission |
| DEC-0077 releases | MIS-0142 |
| DEC-0078 Checks page | MIS-0130 |
| DEC-0079 Production and Health | MIS-0139, MIS-0143, MIS-0144 |
| DEC-0080 Cost | MIS-0139 |
| DEC-0081 boards, sections, frames | MIS-0123, then each page's mission |
| DEC-0082 prototype, keys, acts | MIS-0123, then each page's mission |
| DEC-0083 Inbox | MIS-0123, then each kind's mission |
| DEC-0084 tabs and saved views | MIS-0123, then each page's mission |
| DEC-0085 no lanes | MIS-0124, MIS-0123 |
| DEC-0086 review pipeline | MIS-0124 (stage 2), MIS-0134, MIS-0139 (measures) |
| DEC-0087 telemetry | MIS-0125, MIS-0135, MIS-0144 |
| DEC-0088 optimizer and replay | MIS-0145 |
| DEC-0089 living knowledge | MIS-0133, MIS-0136, MIS-0140 |
| DEC-0090 warehouse | MIS-0125, MIS-0130, MIS-0135, MIS-0143 |
| DEC-0091 friction and inspection | MIS-0143 |
| DEC-0092 `agents` namespace | MIS-0131 |

## Choices made while cutting

- The missions carry no `lane` (DEC-0085), and the author's step of listing every test a mission makes false is left to each mission's first milestone and its report: the code they change does not exist on `main` until PR #100 merges.
- The warehouse is a new crate, `minifactory-events`: it is neither the model (no I/O) nor the store (DEC-0090 keeps it out of the refs).
- GitHub is reached through `gh api` behind one interface with a fake for tests (MIS-0127), as DEC-0090 already does for the `checks` source.
- Knowledge entries share one base (citations, provenance, end, delta) built with the Product in MIS-0133, so the Architecture and Research reuse it.
- Some `context` entries name a file an earlier mission creates (`github.rs`, `knowledge.rs`, `delivery.rs`, `minifactory-events/src/lib.rs`). They exist once the missions listed under Needs are merged.
