+++
id = "MIS-0180"
title = "Settings: one factory Settings record (models, effort, the flow's numbers, gate policies, budget) and `minifactory settings`"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0074", "DEC-0010", "DEC-0013", "DEC-0029", "DEC-0064", "DEC-0082", "DEC-0083"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0074-factory-settings-gate-policies-and-preferences.md",
  "work/decisions/DEC-0010-human-gates-have-one-actor.md",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/settings.rs",
  "crates/minifactory-model/src/settings/**",
  "crates/minifactory-model/src/gate.rs",
  "crates/minifactory-model/src/gate/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "work/missions/MIS-0180-*/**",
]
drives = []
+++

## Objective

This mission delivers the record, its command and `run` reading models from it. It is one slice of the feature below, first written as one mission, MIS-0128, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0147 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The factory's settings are spread over `agent.toml`, constants in code and decisions, and every gate needs the human every time. After this mission the factory's Settings are one record in the store, changed by the human only, whose changes are events: the model and effort of each role (author, coder, reviewer, fixer, product, bench, steward, inspection), the flow's numbers (fix rounds before the human, merge method, gating workflow, pull request label, sessions at once, steward and inspection intervals, monthly budget and its warning, transcript retention), and a policy per gate. One function decides, for a gate, its actor and a time, whether it passes now, waits, or passes at a deadline unless refused; every existing gate calls it. Accepting a decision, cutting a release and accepting a risk stay `human` whatever is written. `agent.toml` keeps only how to launch an agent on this machine. The Settings page under Factory shows the three blocks, Enter on a gate gives it the next policy, Enter on a role the next model, and Enter on a fixed gate says it is fixed.

## Scope

**Out of scope.**
- The gate policies on the merge: MIS-0181.
- The page: MIS-0182.
- The gates whose records do not exist yet (triage a ticket, freeze and cut a release, start a trial): their missions call the policy function; this mission lists them in the record so Settings shows them.
- The budget warning's display on Cost: MIS-0139.
- Moving into Settings the gating workflow MIS-0127 reads from `server.toml` is in scope: milestone 1 reads it from Settings and drops the `server.toml` key.

**Accepted risks.**
- A `veto` deadline is checked when the orchestrator or a command next reads the gate, not by a timer. Accepted: nothing waits on the minute, and the passage is recorded with the time it became due.

**Review focus.**
- A policy that changes the actor of a gate (DEC-0010): milestone 1.
- A fixed gate written as `auto` in a hand-edited record: milestone 2.
- An agent writing a setting: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The settings record with defaults equal to today's behaviour, the gate list of DEC-0074, the three fixed gates, and the pure policy function.
2. **The store and the CLI.** The record and its events; `minifactory settings {show,set}`, human only; a fixed gate set to anything but `human` is refused; reading `agent.toml`'s role-to-model map once into the record when the record is absent, then ignoring it.

## Checklist

- [ ] Each gate of DEC-0074's list resolves to `human` on a store with no settings record, shown by a model test over the list.
- [ ] `settings set gate.accept-decision auto`, `gate.cut-release auto` and `gate.accept-risk veto 1d` are refused naming the fixed gate, and a store record holding one of them is read as `human`, shown by tests.
- [ ] `settings set` by each agent role is refused with the gate failure, shown by a test per role.
- [ ] Deferred: `run` takes the role's model from Settings; a model still in `agent.toml` and absent from Settings is read once into Settings.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0128; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0126 (start a delivery) and MIS-0127 (the merge and the human gate). The role `optimizer` of DEC-0073 is named `inspection` (DEC-0091).
- Exists, reuse: `require_human` in `actor.rs`, the store's record and event pattern of `decision.rs`, the Preferences page MIS-0123 left for drawing patterns.

## Refreshed against main (2026-12-05)

This slice is cut again, so that it does not touch the CLI MIS-0147 rewrites:

- Done here: milestone 1 (the model: `settings.rs`, `gate.rs`) and the server half of milestone 2. Settings is not a numbered entity: a project has one record, so it has no `EntityKind` and no counter. It is a table of events, `settings_events`, behind the command `change_settings` and the query `settings` (HTTP `/p/<slug>/change_settings` and `/p/<slug>/settings`, and the two MCP tools).
- Deferred to a later slice, once MIS-0147 PR 2 is merged: `minifactory settings {show,set}`, `run` taking a role's model from Settings, reading `agent.toml`'s role-to-model map once into the record, and the gating workflow read from Settings instead of `server.toml`. The checklist lines for `run` and the CLI move with them.
- Deferred: announcing a settings change as a delta on the sync WebSocket. A change takes a `syncId` and is announced empty, as an allocation is.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
