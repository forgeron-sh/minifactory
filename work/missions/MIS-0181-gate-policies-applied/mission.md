+++
id = "MIS-0181"
title = "Settings: gate policies `human`, `veto <delay>` and `auto` applied to the merge gate"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0074", "DEC-0010", "DEC-0013", "DEC-0029", "DEC-0064", "DEC-0082", "DEC-0083"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0074-factory-settings-gate-policies-and-preferences.md",
  "work/decisions/DEC-0010-human-gates-have-one-actor.md",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/run.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/settings.rs",
  "crates/minifactory-model/src/settings/**",
  "crates/minifactory-model/src/gate.rs",
  "crates/minifactory-model/src/gate/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/settings/**",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/delivery.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/sweep.rs",
  "crates/minifactory-model/src/sweep/tests.rs",
  "crates/minifactory-model/src/schedule/tests.rs",
  "crates/minifactory-model/src/schedule/job/tests.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/orchestrate/queue/tests.rs",
  "work/missions/MIS-0181-gate-policies-applied/report.md",
]
drives = []
+++

## Objective

This mission delivers the gate policies on the merge. It is one slice of the feature below, first written as one mission, MIS-0128, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0180, MIS-0158, MIS-0178 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The factory's settings are spread over `agent.toml`, constants in code and decisions, and every gate needs the human every time. After this mission the factory's Settings are one record in the store, changed by the human only, whose changes are events: the model and effort of each role (author, coder, reviewer, fixer, product, bench, triage, inspection), the flow's numbers (fix rounds before the human, merge method, gating workflow, pull request label, sessions at once, the inspection interval, the `triage` switch and `triage_batch`, monthly budget and its warning, transcript retention), and a policy per gate. One function decides, for a gate, its actor and a time, whether it passes now, waits, or passes at a deadline unless refused; every existing gate calls it. Accepting a decision, cutting a release and accepting a risk stay `human` whatever is written. `agent.toml` keeps only how to launch an agent on this machine. The Settings page under Factory shows the three blocks, Enter on a gate gives it the next policy, Enter on a role the next model, and Enter on a fixed gate says it is fixed.

## Scope

**Out of scope.**
- The record, its command and `run` reading models from it: MIS-0180.
- The page: MIS-0182.
- The gates whose records do not exist yet (triage a ticket, freeze and cut a release, start a trial): their missions call the policy function; this mission lists them in the record so Settings shows them.
- The budget warning's display on Cost: MIS-0139.
- Moving into Settings the gating workflow MIS-0127 reads from `server.toml` is in scope: milestone 1 reads it from Settings and drops the `server.toml` key.

**Accepted risks.**
- A `veto` deadline is read by the server's sweep (MIS-0251), so a passage can be up to one sweep interval (60 s by default) after its deadline; it is recorded with the time it became due.

## Milestones

Each milestone is a commit, tests first.

1. **The gates.** Start a delivery, accept a decision, validate a mission, merge on a valid review and the human gate before the merge call the policy function; `veto` and `auto` pass with the actor recorded as the policy.

## Checklist

- [ ] With `gate.merge-on-valid-review = auto`, a valid verdict merges without the human; with `human`, it waits at `human`; with `veto 1h`, it merges once an hour has passed on the test clock and not before, and a refusal within the hour holds it, shown by orchestrator tests with the GitHub fake.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0128; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0126 (start a delivery) and MIS-0127 (the merge and the human gate). The role `optimizer` of DEC-0073 is named `inspection` (DEC-0091).
- Exists, reuse: `require_human` in `actor.rs`, the store's record and event pattern of `decision.rs`, the Preferences page MIS-0123 left for drawing patterns.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
