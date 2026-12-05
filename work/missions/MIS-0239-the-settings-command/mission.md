+++
id = "MIS-0239"
title = "Settings: `minifactory settings show` and `set` on the client, human only, with gate policies validated by the server"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0074", "DEC-0010", "DEC-0109", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0074-factory-settings-gate-policies-and-preferences.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "crates/minifactory-cli/src/actor.rs",
]
touches = [
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/settings/**",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0180 put the factory Settings record on the server with its gate policies, its three fixed gates and the policy function. After this mission `minifactory settings show` prints it and `minifactory settings set <key> <value>` changes it, for the human only; the models and effort of the roles are read from Settings by the CLI where it reads `agent.toml` today. A fixed gate set to anything but `human` is refused with the server's message.

## Scope

**Out of scope.**
- The Settings page: MIS-0182. The policies applied to the merge: MIS-0181.
- Reading `agent.toml` once into Settings when the record is absent: dropped by DEC-0109, since projects start from the record's defaults.

**Accepted risks.**
- An agent that removes its role marker could still type `settings set`; the server's token check (a job token cannot write a human record) is the guarantee.

**Review focus.**
- `set` by an agent role: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Show and set, tests first.** `settings show` prints every key with its value; `settings set` sends the change as a human step; unknown keys, values out of range and a fixed gate other than `human` are refused with the key, the value and the expected form on one line.
2. **Roles read Settings.** Where the CLI picks a role's model or effort, it reads the record; the model names in `agent.toml` are no longer read.

## Checklist

- [ ] `settings set gate.accept-decision auto`, `gate.cut-release auto` and `gate.accept-risk veto 1d` are refused naming the fixed gate, and a record with those keys edited on the server by hand still resolves them to `human`, shown by CLI and server tests.
- [ ] `settings set` with a runner token or a job token is refused, and with a human token succeeds, shown by CLI tests.
- [ ] A role's model written in Settings is the one `run`'s request carries, shown by a test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0180 and MIS-0147 merged.
- `git grep -n "opus\|sonnet\|haiku" crates/minifactory-cli/src` hits no model name outside tests and defaults read from Settings; list the hits in the report.
