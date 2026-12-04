+++
id = "DEC-0029"
title = "A mission holds its lane, difficulty and model from its creation; run fills them into the agent's command, and agent.toml maps the other roles to a model"
status = "accepted"
amended_by = ["DEC-0074", "DEC-0085"]
kind = "architecture"
+++

## Context

The author writes `lane`, `difficulty` and `model` for each mission (DEC-0008, `work/FLOW.md`). Today they live only in the front matter of `mission.md` in this repository. The store's `Mission` (`crates/minifactory-model/src/entity.rs`) has none of them, and the plan that `mission new` reads (`crates/minifactory-cli/src/plan.rs`) has no key for them.

So `run` takes the lane from the human, as `--lane`, and the model nowhere. `orchestrate` launches `minifactory run <MIS-ID> <role>` with no lane: a prompt template that uses `{lane}` stops it at the first launch (NB-0119). No session can be given a model at all, so the mapping of `work/FLOW.md` (the coder on the mission's model, the reviewer on `opus` for a `high` mission, the round-3 fixer on `opus`) is applied by hand.

NB-0119 also records that an INT sent to the orchestrator's pid alone did not reach the session. MIS-0036 fixed that part (8edca45), under DEC-0026.

## Choice

**Where the fields live.** `Mission` gains three fields: `lane` (`light` or `full`), `difficulty` (`low`, `medium` or `high`) and `model` (a model name). The model crate defines the three types. A model name is 1 to 64 characters among ASCII letters, digits, `.`, `_`, `-`, `:` and `/`, and starts with a letter or a digit. It goes into a command line, where a leading `-` would read as an option (NB-0012), and into a prompt, where a space or a brace would break the line.

**Who sets them, and when.**
- The author writes the three in the plan of `mission new`. All three are required in a new plan: a plan without one is refused, and nothing is written.
- The human validates them with the rest of the mission at `mission ready`. `ready` takes no new argument.
- They never change afterwards, as the body and the touches never do. No event changes them. A mission that needs another lane or model is a new mission.
- `minifactory show <MIS-ID>` prints them on one line, so the human sees what they validate.

**Missions in older stores.** The three fields are optional in the snapshot. A snapshot written before has none, reads back with none, and is written back byte for byte the same. There is no migration and no change to the store crate. A mission without a field behaves as follows:
- its lane is the `--lane` given to `run`, as today;
- a prompt that uses a placeholder it lacks is refused by `run`, which names the placeholder;
- under `orchestrate`, that refusal is a launch that started no session, a stop like any other.

**How `run` uses them.** `orchestrate` passes nothing new: the `run` it launches reads the mission.
- `run` fills `{lane}`, `{difficulty}` and `{model}` from the mission. It fills them in the prompt and in every argument of `command` after the program. The program itself is never filled, so a mission's data never chooses what runs.
- `--lane` stays, for a mission without a lane. It is refused when it differs from the mission's lane, since the human validated that one.
- `{model}` depends on the role and the round. `work/FLOW.md` says the mission's model is the coder's, rounds 1 and 2 are the coder's work, and round 3 runs on a stronger model. The CLI launches a `fixer` session for every round (`turn` in `run.rs`), not a resumed coder. So:
  - for the `coder`, and for the `fixer` of rounds 1 and 2, `{model}` is the mission's model;
  - for the `fixer` of the last round (`MAX_FIX_ROUNDS`, 3), the `reviewer` and the `author`, it comes from `agent.toml`.

**The mapping stays configuration.** `agent.toml` (DEC-0013) gains an optional `[models]` table, with one entry per role among `author`, `reviewer` and `fixer`. An entry is either one model name for every difficulty, or a table with exactly `low`, `medium` and `high`. A `coder` entry is refused, since the coder's model is the mission's. The `fixer` entry serves the last round only. The current mapping of `work/FLOW.md` is written there by the human, not in code:

```toml
[models]
reviewer = { low = "sonnet", medium = "sonnet", high = "opus" }
fixer = "opus"
```

**What stays out.**
- No model name, vendor or default mapping is written in code.
- No `--model` flag on `run` or `orchestrate`. No change to a mission's fields at `ready` or later.
- The pid-only INT of NB-0119 is already fixed by MIS-0036. This decision does not reopen it.
- The view and the inbox do not show the three fields.

## Consequences

- One mission implements this decision: the model's fields, the plan and `show`, then `run`'s placeholders and `[models]`, with an end-to-end test through `orchestrate`. The lane part of NB-0119 is settled by that mission.
- The snapshot format of a mission gains three optional keys. An older CLI reads such a mission and ignores the keys, since the model's snapshots do not deny unknown fields. But the snapshot it writes after an event drops them, so it no longer matches what its history replays to (the store's `Mismatch`). Mixing CLI versions on one store is not supported; this is accepted for one person or a small team on one version.
- A plan file written before this decision is refused by `mission new` until it names the three fields. The refusal says which key is missing.
- A placeholder in an argument of `command` that is not `{mission}`, `{role}`, `{lane}`, `{difficulty}` or `{model}` is now refused, as it already is in the prompt.
- `work/FLOW.md` and DEC-0021 speak of resuming the coder session for rounds 1 and 2; the CLI launches a fresh `fixer` session instead. This decision gives those rounds the coder's model and leaves the session question open.
- A draft whose lane or model the human disagrees with cannot be changed or abandoned today. That gap predates this decision (NB-0034) and is not settled here.
