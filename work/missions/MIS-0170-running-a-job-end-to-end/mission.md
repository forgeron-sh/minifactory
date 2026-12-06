+++
id = "MIS-0170"
title = "Runners: a claimed job runs as a session with its job token, saves its drives, heartbeats, finishes and returns its lease on stop"
status = "ready"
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
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-server/migrations/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/Cargo.toml",
  "docs/getting-started.md",
  "work/missions/MIS-0170-running-a-job-end-to-end/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/src/**",
  "crates/minifactory-server/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers running a job end to end. It is one slice of the feature below, first written as one mission, MIS-0152, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0169, MIS-0167, MIS-0182 merged first.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0151 the server hands out jobs, but nothing claims them. After this mission a machine is set up once in `machine.toml` (DEC-0103): its name, the projects it serves with a priority each, and pools of runners, each with a kind, a named agent tool, its models, its number of slots and whether it builds. `minifactory machine setup` writes the file by asking; `minifactory machine show` prints it with each pool's free and busy slots. `minifactory runner start` registers the machine with each project's server, claims jobs for free slots of `local` pools, weighting projects by priority, runs each session as `run` does today in a worktree of the mission's branch with the job's token, renews leases, sends drive saves and the session's end, and returns every lease when stopped. The server records machines and pools, and the view's Settings shows them.

## Scope

**Out of scope.**
- The machine file and named agents: MIS-0168.
- Claiming across projects by priority: MIS-0169.
- `cloud` and `container` pools: MIS-0168 refuses `cloud` by name after the spike's no-go; `container` is left to a later mission. `machine.toml` accepts only `local` here and refuses the others by name.
- Git-refs projects: `runner start` serves server projects only, and git-refs projects no longer exist (DEC-0109). There is no `orchestrate` command (DEC-0110): the server dispatches and `runner start` runs.

**Accepted risks.**
- A runner killed with SIGKILL returns no lease: its jobs wait for the 5-minute expiry of MIS-0151. Bounded by the lease.

**Review focus.**
- A session started with the human's stored token instead of the job token: milestone 1.
- Stopping the runner leaving a lease held or a process running (DEC-0097): milestone 1.

## Milestones

1. **Running a job, end to end.** For a claimed job, the runner launches the agent with the job's model and effort (the `{model}` of the prompt template is the job's) and, from this mission, reads no model from `agent.toml`: the `[models]` table is removed from its format and its parser, and a file that still holds one is refused naming Settings. The runner prepares the mission's worktree from the GitHub branch, launches the named agent with the job's token in `MINIFACTORY_TOKEN` and the role marker, renews the lease every 60 s with tokens, minutes and cost when the agent reports them, sends drive saves when writing stops (DEC-0020) and ends the job with the session's end and log. SIGINT and SIGTERM stop claiming, let running sessions end unless sent twice, return every lease and end every child process (DEC-0097). Settings in the view lists machines with their pools and busy slots.

## Checklist

- [ ] The agent a runner launches receives the model and effort of its job, shown by a CLI test with a fake agent that records its arguments; an `agent.toml` holding a `[models]` table is refused naming `minifactory settings`, shown by a test.
- [ ] A pool of 2 slots facing 10 queued jobs never runs more than 2 sessions at once, shown by a CLI test against an in-process server with a fake agent that sleeps.
- [ ] The launched agent's environment holds the job token in `MINIFACTORY_TOKEN` and not the stored human token, shown by a CLI test with a fake agent that prints its environment.
- [ ] A fake agent that writes a drive file, stops writing for 5 s, then exits 0 gives a drive save on the server and a job `done` with the session's end and log, shown by a CLI test.
- [ ] SIGTERM to `runner start` with one session running returns its lease after the session ends; a second SIGTERM ends the session now and returns the lease; in both cases no child process remains, shown by CLI tests.
- [ ] `machine show` prints each pool with its free and busy slots read from the server, and the view's Settings lists the machine, shown by a CLI test and a view test.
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

## Since DEC-0111 and DEC-0112

A claimed job runs on the pool that matched it, under that pool's account, and its usage is recorded per DEC-0112 (MIS-0247). The `cloud` kind comes with MIS-0248, not here.
