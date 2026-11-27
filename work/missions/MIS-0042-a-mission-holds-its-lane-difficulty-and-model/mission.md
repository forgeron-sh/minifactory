+++
id = "MIS-0042"
title = "mission: lane, difficulty and model in the store's mission, filled by run into the agent's command, with a [models] table in agent.toml for the other roles"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0008", "DEC-0013", "DEC-0021", "DEC-0029"]
context = ["CLAUDE.md", "work/decisions/DEC-0029-a-mission-holds-its-lane-difficulty-and-model.md", "work/decisions/DEC-0008-model-chosen-by-the-author.md", "work/FLOW.md", "work/notebook/NB-0119-orchestrate-passes-no-lane-and-forwards-no-pid-int.md", "crates/minifactory-model/src/entity.rs", "crates/minifactory-cli/src/plan.rs", "crates/minifactory-cli/src/run.rs"]
touches = ["crates/minifactory-model/src/entity.rs", "crates/minifactory-model/src/entity/tests.rs", "crates/minifactory-model/src/lib.rs", "crates/minifactory-cli/src/plan.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/tests/cli/common.rs", "crates/minifactory-cli/tests/cli/create.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs"]
drives = []
+++

## Objective

DEC-0029 puts a mission's `lane`, `difficulty` and `model` in the store. Today they exist only in the front matter of this repository's `mission.md` files. `run` takes the lane from `--lane`, and no session can be given a model. `orchestrate` passes no lane, so a prompt that uses `{lane}` stops it at the first launch (NB-0119, lane part).

After this mission:
- `mission new` requires the three fields in its plan, and `show` prints them;
- `run` fills `{lane}`, `{difficulty}` and `{model}` from the mission, in the prompt and in the arguments of `command`;
- `{model}` is the mission's model for the coder and for the fixer of rounds 1 and 2, and comes from a new `[models]` table of `agent.toml` for the author, the reviewer and the fixer of round 3;
- `orchestrate` carries a mission through sessions whose command carries its lane and the model of each role, with no change to `orchestrate.rs`.

## Scope

**Out of scope.**
- Changing a mission's three fields after creation, at `ready` or later: DEC-0029 fixes them. No new `MissionEvent` variant.
- A `--model` flag on `run` or `orchestrate`: DEC-0029.
- Any model name, vendor or default mapping in code: the mapping is the human's `[models]` (DEC-0008, DEC-0029).
- Showing the three fields in `inbox`, `board`, `list` or `view`: DEC-0029 asks only for `show`.
- The pid-only INT of NB-0119: fixed by MIS-0036.
- Editing NB-0119 or `work/FLOW.md`: the orchestrator's bookkeeping does it.
- Any change to `crates/minifactory-store/`: the store writes and reads the snapshot through serde, with no field list of its own.

**Accepted risks.**
- An older CLI that writes an event on a mission with the fields drops them from the snapshot it writes: DEC-0029 does not support mixing CLI versions on one store.
- A mission created before this change, in a queue under `orchestrate`, whose prompt uses a placeholder it lacks, stops at its first launch with `run`'s refusal printed: DEC-0029, and only stores of tests and early users hold such missions.
- A `{word}` in an argument of `command` that is no placeholder is now refused where it was passed through: DEC-0029.

**Review focus.**
- A snapshot written before the fields reads back and writes back unchanged: milestone 1.
- The program, the first element of `command`, is never filled: milestone 3.
- `--lane` against a mission's own lane, equal and different: milestone 3.
- `{model}` per role and round: the fixer of rounds 1 and 2 gets the mission's model, the fixer of round 3 gets `[models]`: milestones 3 and 4.
- A `[models]` entry for `coder`, an unknown role, a partial difficulty table, and a bad model name: milestone 4.

## Milestones

1. **The three types and the mission's fields in the model, tests first.** `minifactory-model` exports `Lane` (`Light`, `Full`, written `light`, `full`), `Difficulty` (`Low`, `Medium`, `High`, written `low`, `medium`, `high`) and `ModelName`, each with `as_str`, `Display` and `FromStr`, following `Role` in `crates/minifactory-model/src/role.rs` (exists). `ModelName` is 1 to 64 characters among ASCII letters, digits, `.`, `_`, `-`, `:` and `/`, starting with a letter or a digit; its error type uses thiserror and names the input. Its serde form is the string and goes through the same check, so a snapshot holding a bad name does not deserialize. `Mission` in `crates/minifactory-model/src/entity.rs` gains `lane: Option<Lane>`, `difficulty: Option<Difficulty>` and `model: Option<ModelName>`, each `#[serde(default, skip_serializing_if = "Option::is_none")]` as `drive` already is; `Mission::new` sets none. Unit tests in `entity/tests.rs`: each value of `Lane` and `Difficulty` parses from its word and back, and an unknown word is refused; `ModelName` accepts `sonnet`, `opus`, `claude-sonnet-4-5`, `vendor/model:1.0` and a 64-character name; it refuses the empty string, a 65-character name, `-opus`, `.opus`, `son net`, `{model}` and `sonnet\n`; a mission snapshot serialized to JSON before the fields existed (written literally in the test) deserializes with the three fields at none and serializes back to the same bytes; a mission with the three fields round-trips through JSON. Leaves the plan to milestone 2.

2. **The plan requires the three fields, and `show` prints them, tests first.** The plan of `mission new` (`crates/minifactory-cli/src/plan.rs`, exists) gains three required top-level keys, `lane`, `difficulty` and `model`, parsed into the types of milestone 1; `Plan::mission` sets them on the mission. A plan without one of them, or with a value that does not parse, is refused before any identifier is allocated, with the failure naming the key, and nothing is written. `PLAN_FORMAT` and the doc comment of `MissionCommand::New` in `cli.rs` name the three keys. `minifactory show <MIS-ID>` prints, after the touches line that `touches` in `read.rs` prints today, one line `lane: <lane>, difficulty: <difficulty>, model: <model>`, each `none` when absent; its JSON gains the keys `lane`, `difficulty` and `model`, `null` when absent. `plan_text` in `tests/cli/common.rs` writes `lane = "full"`, `difficulty = "medium"` and `model = "sonnet"`; the hand-written plan of `create.rs` (the empty-milestone case) gets the three keys so it still proves its own refusal. Tests through the binary in `create.rs`: a mission created with the three fields shows them; a plan missing each key in turn is refused naming it, and `list missions` stays empty; a plan with `lane = "fast"` and one with `model = "-x"` are refused. A unit test in `read.rs` shows the `none` line and the `null` keys for a mission built by `Mission::new`. Leaves `run` to milestone 3.

3. **`run` fills the lane, the difficulty and the coder's model from the mission, tests first.** `Lane` in `run.rs` is replaced by the model's `Lane`; `cli.rs` imports it from `minifactory_model`. `render` knows `{mission}`, `{role}`, `{lane}`, `{difficulty}` and `{model}`. `plan` renders the prompt and every element of `command` after the first; the first element, the program, is copied as it is, so a mission's data never chooses what runs. Values: `{lane}` is the mission's lane, else `--lane`; `{difficulty}` is the mission's difficulty; `{model}` for the `coder`, and for the `fixer` while the mission's round is below `MAX_FIX_ROUNDS` (rounds 1 and 2), is the mission's model. `--lane` is refused when the mission has a lane and the flag differs, with a failure that names both and the fix `minifactory run <MIS-ID> <role>` without `--lane`; equal, it is accepted. A placeholder with no value is refused naming it: `{lane}` keeps today's fix (`--lane light|full`); `{difficulty}` and the mission's `{model}` say the mission has none. A prompt or argument that uses none of the three needs none of them, as today. Unit tests in `run/tests.rs` per case above, with the mission built by `Mission::new` for the case without fields. Tests through the binary in `tests/cli/run.rs` with `--dry-run`: the arguments carry the mission's lane and model when `command` is `["/bin/sh", "<agent>", "--model", "{model}"]`; the program stays unfilled when it is written `{model}`; `--lane light` on a `full` mission is refused and nothing is launched. Existing tests that pass `--lane light` to a `full` mission are changed to a mission whose lane is `light`. Leaves the `{model}` of the author, the reviewer and the round-3 fixer to milestone 4.

4. **`[models]` in `agent.toml` gives the author, the reviewer and the round-3 fixer their model, and `orchestrate` carries both, tests first.** `AgentConfig::parse` accepts an optional `[models]` table and still refuses any other unknown key. Its keys are `author`, `reviewer` and `fixer`; each value is a model name, or a table with exactly the keys `low`, `medium` and `high`, each a model name. Refused, naming the key: `coder` (the failure says the coder runs on the mission's model), any other key, a table missing one difficulty or holding another key, a value that is not a valid model name, a value that is neither a string nor a table. `{model}` for the author, the reviewer and the fixer of round `MAX_FIX_ROUNDS` is the entry of its role: a string as it is, a table by the mission's difficulty. It is refused naming the role when the role has no entry, and naming the difficulty when the entry is a table and the mission has none. `CONFIG_FORMAT` names `[models]` and the two new placeholders. Unit tests in `run/tests.rs` per case above. A test through the binary in `tests/cli/orchestrate.rs`: with `command` passing `{lane}` and `{model}` to the fake agent, which logs them, `[models]` set to `reviewer = { low = "r-low", medium = "r-medium", high = "r-high" }` and `fixer = "f-model"`, and the reviewer's verdicts `notvalid` three times then `valid`, `orchestrate MIS-0001` merges the mission after launching the coder with `full` and `sonnet`, each reviewer with `full` and `r-medium`, the fixers of rounds 1 and 2 with `full` and `sonnet`, and the fixer of round 3 with `full` and `f-model`. If this needs a change to `crates/minifactory-cli/src/orchestrate.rs`, stop and say so in the report.

## Checklist

- [ ] `Lane`, `Difficulty` and `ModelName` parse each listed valid word and refuse each listed invalid one (milestone 1's list), shown by unit tests in `entity/tests.rs` that fail before the change.
- [ ] A mission snapshot in JSON without `lane`, `difficulty` and `model` deserializes with none of them and serializes back to the same bytes, and a mission with all three round-trips, shown by unit tests in `entity/tests.rs`.
- [ ] A snapshot whose `model` is `-opus` does not deserialize, shown by a unit test.
- [ ] `mission new` with a plan holding the three fields creates a mission that `show` prints with the line `lane: full, difficulty: medium, model: sonnet` and the JSON keys `lane`, `difficulty` and `model`, shown by a test through the binary.
- [ ] `mission new` with a plan missing `lane`, missing `difficulty`, missing `model`, with `lane = "fast"` or with `model = "-x"` is refused naming the key, and `list missions` is still empty after it, shown by tests through the binary.
- [ ] `show` of a mission whose fields are none prints `lane: none, difficulty: none, model: none` and `null` in JSON, shown by a unit test in `read.rs`, since a new plan cannot omit them.
- [ ] `run --dry-run` fills `{lane}`, `{difficulty}` and the coder's `{model}` from the mission, in the prompt and in each argument of `command` after the program, shown by a test through the binary.
- [ ] A `{model}` written as the program of `command` is printed unfilled by `run --dry-run`, shown by a test through the binary.
- [ ] `run --lane light` on a mission whose lane is `full` is refused naming both lanes, and the agent is not launched; `run --lane full` on it is accepted, shown by tests through the binary.
- [ ] On a mission built with no lane, `run --lane light` fills `{lane}` with `light`, and without `--lane` a prompt using `{lane}` is refused with today's fix, shown by unit tests in `run/tests.rs`.
- [ ] `{model}` for the fixer is the mission's model at rounds 1 and 2 and the `[models]` entry at round 3, shown by unit tests in `run/tests.rs`.
- [ ] `{difficulty}` on a mission without one, and the coder's `{model}` on a mission without one, are refused naming the placeholder, shown by unit tests in `run/tests.rs`.
- [ ] A prompt and a command that use none of `{lane}`, `{difficulty}` and `{model}` still launch on a mission without the three fields, shown by a unit test in `run/tests.rs`.
- [ ] `agent.toml` with `[models]` entries for `author`, `reviewer` and `fixer`, as a string or as a full `low`/`medium`/`high` table, parses; a `coder` entry, an unknown role, a table missing `high`, a table with a fourth key, a value `-x` and a value `3` are each refused naming the key, shown by unit tests in `run/tests.rs`.
- [ ] `{model}` for the reviewer is the table's entry for the mission's difficulty, for the round-3 fixer and the author the string entry; with no entry for the role, or a table entry and a mission without difficulty, `run` refuses naming the role or the difficulty, shown by unit tests in `run/tests.rs`.
- [ ] `orchestrate MIS-0001` with the verdicts `notvalid` three times then `valid` merges the mission after launching the coder and the fixers of rounds 1 and 2 with `full` and `sonnet`, each reviewer with `full` and `r-medium`, and the round-3 fixer with `full` and `f-model`, read from the fake agent's log, shown by a test through the binary in `tests/cli/orchestrate.rs`.
- [ ] `crates/minifactory-cli/src/orchestrate.rs` and `crates/minifactory-store/` are unchanged, shown by `git diff --stat` against the mission's base.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- DEC-0029 is the design: read it before milestone 1. DEC-0008 and `work/FLOW.md` say why the coder's model is the mission's and the other roles' come from configuration. NB-0119 is the note this mission settles (lane part only).
- `crates/minifactory-model/src/entity.rs`: `Mission`'s `drive` and `touches` show the optional-field pattern that keeps old snapshots byte-identical; follow it.
- `crates/minifactory-cli/src/plan.rs`: `PlanFile` has `deny_unknown_fields`; the three keys are added to it, not read beside it.
- `crates/minifactory-cli/src/run.rs`: `render`, `plan`, `AgentConfig::parse` and `ConfigIssue` exist; reuse them. `plan` today takes the lane as an argument: it now needs the mission's fields, so its signature changes. Pass the mission's snapshot or the three values, your choice; say which in the report.
- Author's choices:
  - The program is never filled, so the data of a mission cannot pick the binary that runs (DEC-0029).
  - `--lane` stays for missions created before this change; a different lane is refused rather than preferred, since the human validated the mission's.
  - `[models]` has no `coder` entry, since a second source for the coder's model would let the two disagree.
  - The CLI launches a `fixer` for every round (`turn` in `run.rs`), while `work/FLOW.md` speaks of resuming the coder for rounds 1 and 2. DEC-0029 gives those rounds the mission's model and leaves the session question open: do not change which role `turn` launches.
  - The fixture plan uses `full`, `medium` and `sonnet` because most CLI tests already pass `--lane full`.
- `orchestrate` launches `minifactory run <MIS-ID> <role>` in `start_session` (`orchestrate.rs`, exists): `run` reads the mission itself, which is why `orchestrate.rs` needs no change. The fake agent of `tests/cli/orchestrate.rs` logs its role with `stamp`; extend it to log its arguments for milestone 4.
- The `{role}` placeholder is now also filled in `command`'s arguments, as are `{mission}` and the three new ones.
- Stop conditions: if a store test or a file under `crates/minifactory-store/` must change, stop and say so in the report. If an exhaustive match on a project enum outside `touches` breaks, stop and say so.
