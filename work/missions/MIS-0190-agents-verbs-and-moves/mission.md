+++
id = "MIS-0190"
title = "Agents: `status`, `history`, `instructions` and `agents file`, the old commands moved"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0092", "DEC-0091", "DEC-0051", "DEC-0010", "DEC-0011"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0092-minifactory-agents-lists-and-runs-every-agent.md",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/run.rs",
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
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

This mission delivers the verbs and the moves. It is one slice of the feature below, first written as one mission, MIS-0131, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0188, MIS-0189 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Mission roles launch through `minifactory run <MIS-ID>`, the steward has its own path, and `minifactory agents` writes `AGENTS.md`. After this mission every agent is declared once (name, kind `mission` or `factory`, what starts it, its skill, its reads and writes), and `minifactory agents list` prints one line per agent with its kind, trigger, model and last run. `minifactory agents <name> {run,instructions,status,history,--help}` work the same for each: `run` launches a factory agent on the project root from `agent.toml`, logged as a session, writing records only, and refuses a mission agent naming `minifactory run <MIS-ID>`. The former `minifactory agents` becomes `minifactory agents file` with its `--check`, and a bare `minifactory agents` with the old flags fails naming it. `minifactory instructions <ROLE>` stays as an alias for one release. The agents are `author`, `coder`, `reviewer`, `fixer`, `inspection`, `steward`, `product`, `bench`; `inspection`, `product` and `bench` are declared with their triggers and have no skill yet, and their `run` says so.

## Scope

**Out of scope.**
- The declaration and `agents list`: MIS-0188.
- `run` for factory agents: MIS-0189.
- The inspection's skill and runs: MIS-0143. The product role's work: MIS-0138. The bench's stages: MIS-0141.
- The view beyond naming agents as `list` names them in the Sessions list and Settings › Agents.

**Accepted risks.**
- A factory agent runs in the project root with the human's working tree. Accepted by DEC-0092: it writes only records, and the session's instructions say so.

**Review focus.**
- CI or a script calling the old `minifactory agents --check`: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The verbs and the moves.** `instructions`, `status` (running, last run, what starts it next), `history` (past sessions and what each wrote); `agents file`; the `instructions` alias; this repository's CI updated to `agents file --check`.

## Checklist

- [ ] `agents steward status` says "in N missions" from the Settings interval and the merged count, shown by a test.
- [ ] `agents steward history` lists its sessions newest first with the records each wrote, shown by a test.
- [ ] `agents file --check` behaves as the former `agents --check` on a stale and a fresh `AGENTS.md`, and bare `agents --check` fails naming `minifactory agents file`, shown by tests.
- [ ] `instructions coder` and `agents coder instructions` print the same text, shown by a test.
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
