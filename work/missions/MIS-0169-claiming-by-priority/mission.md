+++
id = "MIS-0169"
title = "Runners: `runner start` claims for several projects by weighted priority within its pools' free slots"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0103", "DEC-0102", "DEC-0104", "DEC-0013", "DEC-0097", "DEC-0045"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0103-a-machine-declares-its-projects-their-priority-and-its-runners.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-cli/src/machine.rs",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/view/settings.rs",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/Cargo.toml",
  "docs/getting-started.md",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/src/**",
  "crates/minifactory-server/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers claiming across projects by priority. It is one slice of the feature below, first written as one mission, MIS-0152, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0168, MIS-0166 merged first.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0151 the server hands out jobs, but nothing claims them. After this mission a machine is set up once in `machine.toml` (DEC-0103): its name, the projects it serves with a priority each, and pools of runners, each with a kind, a named agent tool, its models, its number of slots and whether it builds. `minifactory machine setup` writes the file by asking; `minifactory machine show` prints it with each pool's free and busy slots. `minifactory runner start` registers the machine with each project's server, claims jobs for free slots of `local` pools, weighting projects by priority, runs each session as `run` does today in a worktree of the mission's branch with the job's token, renews leases, sends drive saves and the session's end, and returns every lease when stopped. The server records machines and pools, and the view's Settings shows them.

## Scope

**Out of scope.**
- The machine file and named agents: MIS-0168.
- Running a job end to end: MIS-0170.
- `cloud` and `container` pools: MIS-0168 refuses `cloud` by name after the spike's no-go; `container` is left to a later mission. `machine.toml` accepts only `local` here and refuses the others by name.
- Git-refs projects: `runner start` serves server projects only, and git-refs projects no longer exist (DEC-0109).

**Accepted risks.**
- A runner killed with SIGKILL returns no lease: its jobs wait for the 5-minute expiry of MIS-0151. Bounded by the lease.

**Review focus.**
- More sessions running than a pool's slots after a quick series of claims: milestone 1.
- A project of priority 10 starved by one of priority 1, or the reverse: milestone 1.

## Milestones

1. **Claiming by priority, tests first.** For each free slot, the runner asks the projects the pool may serve in a weighted order: among projects with work, one of priority p is asked p times for each time one of priority 1 is asked, and the highest priority is asked first. It never holds more leases in a pool than its slots. The server records the machine, its pools and their slots on registration and each heartbeat.

## Checklist

- [ ] With two projects of priorities 10 and 1 both holding work and one free slot, over 110 claims the first is asked 100 times and the second 10, within one, shown by a unit test of the claiming order with a fixed seed.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0152; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the report of MIS-0151 first, once merged: it is not in `context` because it does not exist when this mission is written.
- Why `run.rs`: it holds the launch of an agent, its role marker, heartbeats and drive watching; the runner reuses them. Exists, reuse; the heartbeat for a server project renews the lease instead of writing a record in refs.
- Why `projects.rs`: the configuration directory and the TOML conventions of `projects.toml`; follow them for `machine.toml`.
- Author's choices: priorities are integers from 1 to 100 and the weighting is proportional, as DEC-0103 says; a pool names an agent of `agent.toml` rather than embedding a command, so one agent configuration serves several pools and the existing file stays the one place where a command is written.
- Tests made false: none expected. Searches run: `git grep -n "CONFIG_FORMAT" crates/` and `git grep -n "\"command\" | \"resume\"" crates/` for the parser of `agent.toml`; if the error text of `CONFIG_FORMAT` is asserted by an existing test, that test changes to name the `[agents.<name>]` form, and the report names it.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.

## Since DEC-0111

The runner's offer lists pools with their account, models, isolation, tags and free slots (MIS-0244). This mission waits for MIS-0244 and builds its claims on that offer.
