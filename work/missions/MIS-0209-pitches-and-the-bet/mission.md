+++
id = "MIS-0209"
title = "Shaping: pitches with appetite and product delta, and a bet that is a decision creating or extending a delivery"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0072", "DEC-0068", "DEC-0063", "DEC-0065", "DEC-0047", "DEC-0014", "DEC-0092", "DEC-0076", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0072-shaping-pitches-and-sketches.md",
  "work/decisions/DEC-0068-a-decision-says-what-we-gain-and-risk-and-carries-a-delta.md",
  "crates/minifactory-model/src/delivery.rs",
  "crates/minifactory-model/src/drive.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/pitch.rs",
  "crates/minifactory-model/src/pitch/**",
  "crates/minifactory-model/src/sketch.rs",
  "crates/minifactory-model/src/sketch/**",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/**",
  "crates/minifactory-model/src/delivery.rs",
  "crates/minifactory-model/src/delivery/**",
  "crates/minifactory-model/src/decision.rs",
  "crates/minifactory-model/src/decision/**",
  "crates/minifactory-model/src/ticket.rs",
  "crates/minifactory-model/src/ticket/**",
  "crates/minifactory-model/src/agent.rs",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/pitch.rs",
  "crates/minifactory-cli/src/pitch/**",
  "crates/minifactory-cli/src/sketch.rs",
  "crates/minifactory-cli/src/sketch/**",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  ".claude/skills/shape-pitch/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/event/**",
  "crates/minifactory-model/src/id/**",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-events/src/cli_source.rs",
  "crates/minifactory-cli/src/client/cache.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/delivery.rs",
]
drives = []
+++

## Objective

This mission delivers pitches and the bet. It is one slice of the feature below, first written as one mission, MIS-0138, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0177, MIS-0194, MIS-0184 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Work starts at the mission; nothing holds the step where a problem is understood and a solution tried on paper. After this mission a **pitch** (`PIT`) holds the problem, the appetite, the solution, rabbit holes and no-gos, a proposed product delta, its research, sketches and the tickets it answers, and an optional initiative, with states `idea → exploring → shaped → bet | dropped`. `minifactory pitch bet` writes a proposed decision of kind `product` that authorizes the bet; accepting it is the bet: it creates a delivery with `origin = pitch`, or adds the pitch to an active delivery, and moves the requests the pitch answers from `shaping` along with it. A pitch never holds missions. A **sketch** (`SKT`) is a drive of the new scope `sketch` with a kind (`prototype`, `mockup`, `drawing`), variants side by side, states `active → in review → settled | archived`, and the variant a human chose; a mission links a sketch, whose files its coder reads under `.minifactory/sketches/`; an archived sketch's drive is cleaned by DEC-0014's gate. The `product` agent writes pitches and sketches and answers routed questions from pitches. The Shaping and Sketches pages under Discovery have their boards, views, tabs and acts (`b`, `x` on pitches; `v`, `l` on sketches), with shaped pitches and sketches in review in the Inbox.

## Scope

**Out of scope.**
- Sketches: MIS-0210.
- The agent and the pages: MIS-0211.
- The outcome review comparing a merged mission with the chosen variant: the human gate before the merge (MIS-0127) shows the variant; an automated comparison is not in this wave.
- Cost against appetite: MIS-0139.

**Accepted risks.**
- A sketch's `prototype` runs only when a human or session runs it; the CLI stores it. Accepted by DEC-0072.

**Review focus.**
- A bet accepted on a pitch that is not `shaped`: milestone 2.
- A bet adding a pitch to a delivery that is not `active`: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** Pitch and sketch, their states, the fifth drive scope.
2. **The bet.** `pitch bet` writes the decision; accepting it creates or extends the delivery and moves linked requests; `pitch {list,show,new,shape,drop}`.

## Checklist

- [ ] `pitch bet` on an `exploring` pitch is refused; on a `shaped` one it writes a proposed product decision naming the pitch, shown by tests.
- [ ] Accepting that decision with no target creates `DLV-n` with `origin = pitch` naming the pitch, and the pitch is `bet`; with `--into DLV-m` on an active delivery it adds the pitch; on a draft delivery it is refused, shown by tests.
- [ ] A request in `shaping` linked to the pitch follows the delivery once the bet is accepted, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0138; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0126, MIS-0129, MIS-0131, MIS-0133 (decisions with deltas, product delta of a pitch) and MIS-0137 (research links, stale mark).
- Exists, reuse: drive scopes and the cleaning gate in `drive.rs` (model and store).

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
