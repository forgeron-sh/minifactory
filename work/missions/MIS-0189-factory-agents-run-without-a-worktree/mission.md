+++
id = "MIS-0189"
title = "Agents: `agents <name> run` for factory agents on the project root, with no worktree or branch"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0092", "DEC-0091", "DEC-0051", "DEC-0010", "DEC-0011"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0092-minifactory-agents-lists-and-runs-every-agent.md",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/instructions.rs",
]
touches = [
  "crates/minifactory-model/src/role.rs",
  "crates/minifactory-model/src/role/**",
  "crates/minifactory-model/src/agent.rs",
  "crates/minifactory-model/src/agent/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/agents/**",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/tests/cli/agents.rs",
]
drives = []
+++

## Objective

This mission delivers `run` for factory agents. It is one slice of the feature below, first written as one mission, MIS-0131, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0188 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Mission roles launch through `minifactory run <MIS-ID>`, the steward has its own path, and `minifactory agents` writes `AGENTS.md`. After this mission every agent is declared once (name, kind `mission` or `factory`, what starts it, its skill, its reads and writes), and `minifactory agents list` prints one line per agent with its kind, trigger, model and last run. `minifactory agents <name> {run,instructions,status,history,--help}` work the same for each: `run` launches a factory agent on the project root from `agent.toml`, logged as a session, writing records only, and refuses a mission agent naming `minifactory run <MIS-ID>`. The former `minifactory agents` becomes `minifactory agents file` with its `--check`, and a bare `minifactory agents` with the old flags fails naming it. `minifactory instructions <ROLE>` stays as an alias for one release. The agents are `author`, `coder`, `reviewer`, `fixer`, `inspection`, `steward`, `product`, `bench`; `inspection`, `product` and `bench` are declared with their triggers and have no skill yet, and their `run` says so.

## Scope

**Out of scope.**
- The declaration and `agents list`: MIS-0188.
- The verbs and the moves: MIS-0190.
- The inspection's skill and runs: MIS-0143. The product role's work: MIS-0138. The bench's stages: MIS-0141.
- The view beyond naming agents as `list` names them in the Sessions list and Settings › Agents.

**Accepted risks.**
- A factory agent runs in the project root with the human's working tree. Accepted by DEC-0092: it writes only records, and the session's instructions say so.

**Review focus.**
- A factory agent's session leaving a worktree or a branch: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **`run` for factory agents.** The verb `agents <name> run`: a mission agent refused with the command to use, an agent with no skill saying so, and a factory agent with a skill asking for a job on the project root (DEC-0110: nothing runs on this machine, so the job is the server's to queue and a runner's to execute). Until the queue exists (MIS-0166, MIS-0167) the request is refused with "queue not available yet", as `run` is. The runner that executes such a job on the project root, with no worktree or branch, is MIS-0170's.

## Checklist

- [ ] `agents coder run` fails naming `minifactory run <MIS-ID>`, `agents inspection run` says it has no skill yet, and `agents steward run` says the queue is not available yet and writes nothing, each shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0131; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0127 (`run` and the orchestrator after the pull request flow) and MIS-0128 (models in Settings).
- Exists, reuse: `agents.rs` (the `AGENTS.md` writer), `instructions.rs`, the steward launch of PR #100.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.

## Since DEC-0110

`run` never executes on the machine it is typed on, and neither does `agents <name> run`. The local session machinery this mission was to reuse is gone with MIS-0147's third pull request. Starting a factory agent's session on the project root is the runner's work (MIS-0170); this slice delivers the verb and its refusals.
