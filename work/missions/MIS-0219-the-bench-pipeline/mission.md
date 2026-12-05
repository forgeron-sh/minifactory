+++
id = "MIS-0219"
title = "Bench: the bench entity and its pipeline run by the `bench` agent, with feedback"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0075", "DEC-0068", "DEC-0071", "DEC-0072", "DEC-0092", "DEC-0010", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0075-the-bench-is-a-decision-pipeline-with-a-workshop.md",
  "work/decisions/DEC-0068-a-decision-says-what-we-gain-and-risk-and-carries-a-delta.md",
  "crates/minifactory-cli/src/agents.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/bench.rs",
  "crates/minifactory-model/src/bench/**",
  "crates/minifactory-model/src/agent.rs",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/bench.rs",
  "crates/minifactory-cli/src/bench/**",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/agents/**",
  "crates/minifactory-cli/src/worktree.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  ".claude/skills/run-bench/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/src/client/cache.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-events/src/cli_source.rs",
  "crates/minifactory-model/schemas/dev.minifactory.bench.recorded.v1.json",
  "crates/minifactory-model/src/agent/tests.rs",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/tests.rs",
  "crates/minifactory-model/src/defect/tests.rs",
  "crates/minifactory-model/src/event/registry.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/id/tests.rs",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/stored.rs",
]
drives = []
+++

## Objective

This mission delivers the entity and its pipeline. It is one slice of the feature below, first written as one mission, MIS-0141, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0189, MIS-0206 merged first.

The feature as a whole, of which this slice does only its own milestones:

> A choice of library, behaviour or way of working is made in a conversation and lost with it. After this mission a bench (`BEN`) holds its kind (`tech`, `product`, `process`), who asked and what for, the problem, constraints taken from decisions and the Architecture, and weighted criteria. The `bench` agent runs seven stages: frame; research (candidates dropped with reasons, findings written as research); options; try (one session per option on the same small task in a throwaway worktree or a sketch, measured by the same script); workshop, a human gate in a loop where the human answers in the view, with `minifactory bench feedback <BEN-ID> "<text>"`, or from their own Claude with `minifactory bench workshop <BEN-ID>`, each round recorded (who, where, what, what it changed); recommend, with confidence and evidence; decide, where `minifactory bench choose` by the human writes a proposed decision whose gain, risk and size come from the measures and whose delta drafts the libraries, tools, conventions, features or terms implied. States: `asked`, `researching`, `trying`, `workshop`, `recommended`, `decided`, `dropped`. It is in the Inbox while it waits on the human. The Bench page under Discovery has its board, views and the tabs Pipeline, Problem, Options.

## Scope

**Out of scope.**
- The workshop and the decision: MIS-0220.
- The page: MIS-0221.
- Comparing benches across projects. Launching benches automatically from tickets: a human or the product role or the steward asks.

**Accepted risks.**
- The try stage's measures are only as good as the script the frame names. Bounded: the script is stored with the bench and shown in Options.

**Review focus.**
- A throwaway worktree left after the try stage: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The bench, its stages and states, rounds, criteria weights, recommendation.
2. **The pipeline.** `bench {new,show,list,drop}`, the agent's skill and stage runs through `agents bench run`, throwaway worktrees for tries, research entries written.

## Checklist

- [ ] A bench walks from `asked` to `recommended` with the fake agent, writing one research entry and one try record per option, and leaves no worktree, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0141; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0131 (agents), MIS-0133 (decisions with deltas), MIS-0136 (libraries, tools, conventions), MIS-0137 (research) and MIS-0138 (sketches).
- `forgeron-sh/bench` is outside this session's repositories; the method is in DEC-0075, do not look for its code.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
