+++
id = "MIS-0141"
title = "The Bench: a decision pipeline (frame, research, options, try, workshop, recommend, decide) run by the `bench` agent, with feedback from the view, the CLI or the human's own Claude, ending in a proposed decision with its delta"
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
]
drives = []
+++

## Objective

A choice of library, behaviour or way of working is made in a conversation and lost with it. After this mission a bench (`BEN`) holds its kind (`tech`, `product`, `process`), who asked and what for, the problem, constraints taken from decisions and the Architecture, and weighted criteria. The `bench` agent runs seven stages: frame; research (candidates dropped with reasons, findings written as research); options; try (one session per option on the same small task in a throwaway worktree or a sketch, measured by the same script); workshop, a human gate in a loop where the human answers in the view, with `minifactory bench feedback <BEN-ID> "<text>"`, or from their own Claude with `minifactory bench workshop <BEN-ID>`, each round recorded (who, where, what, what it changed); recommend, with confidence and evidence; decide, where `minifactory bench choose` by the human writes a proposed decision whose gain, risk and size come from the measures and whose delta drafts the libraries, tools, conventions, features or terms implied. States: `asked`, `researching`, `trying`, `workshop`, `recommended`, `decided`, `dropped`. It is in the Inbox while it waits on the human. The Bench page under Discovery has its board, views and the tabs Pipeline, Problem, Options.

## Scope

**Out of scope.**
- Comparing benches across projects. Launching benches automatically from tickets: a human or the product role or the steward asks.

**Accepted risks.**
- The try stage's measures are only as good as the script the frame names. Bounded: the script is stored with the bench and shown in Options.

**Review focus.**
- `bench choose` by an agent, or the workshop answering for the human: milestone 3.
- A throwaway worktree left after the try stage: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The bench, its stages and states, rounds, criteria weights, recommendation.
2. **The pipeline.** `bench {new,show,list,drop}`, the agent's skill and stage runs through `agents bench run`, throwaway worktrees for tries, research entries written.
3. **The workshop and the decision.** `feedback`, `workshop` (pull the bench, push the human's answers through the CLI as the human's), rounds; `choose` writes the decision with its delta.
4. **The view.** The Bench page, the record's tabs, `a` answers in workshop, `v` and `x` when recommended, Inbox rows.

## Checklist

- [ ] A bench walks from `asked` to `recommended` with the fake agent, writing one research entry and one try record per option, and leaves no worktree, shown by a test.
- [ ] `bench feedback` records a round with who, where `cli`, the text and what it changed, and sends the bench back to `trying`, shown by a test.
- [ ] `bench workshop` prints the bench's state and accepts the human's answers as human actor; run with an agent role marker it is refused, shown by tests.
- [ ] `bench choose` by the human on a recommended bench writes a proposed decision whose delta adds the chosen library; by an agent it is refused, shown by tests.
- [ ] The Bench board has columns asked, research, try, workshop, recommended, decided and the four views of DEC-0084, shown by a draw test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0131 (agents), MIS-0133 (decisions with deltas), MIS-0136 (libraries, tools, conventions), MIS-0137 (research) and MIS-0138 (sketches).
- `forgeron-sh/bench` is outside this session's repositories; the method is in DEC-0075, do not look for its code.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
