+++
id = "MIS-0253"
title = "Research: `minifactory research recheck` asks the server to queue a recheck job, and the runner's session writes the `Rechecked` event"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0071", "DEC-0110", "DEC-0102"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0071-research-is-an-entity.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "work/missions/MIS-0206-research-entries-staleness-and-recheck/report.md",
  "crates/minifactory-model/src/research.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/research.rs",
  "crates/minifactory-model/src/research/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/research.rs",
  "crates/minifactory-cli/src/research/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = ["contract", "data"]
depends_on = ["MIS-0252", "MIS-0166", "MIS-0167"]
budget = 180
+++

## Objective

MIS-0206 gave `Research` a `Rechecked` event that replaces the finding and keeps the old one in its history. Nothing yet starts the agent that does the recheck. After this mission `minifactory research recheck RES-ID` only asks the server, as `run` does (DEC-0110): the server creates a job of a research role for the entry, a runner claims it and the session reads the sources, rewrites the finding and writes `Rechecked`. The command prints the job and where it waits, and starts nothing on the machine it is typed on.

## Scope

**Out of scope.**
- The queue, the dispatch and the runner: MIS-0166, MIS-0167, MIS-0170. This mission only adds the job kind to them.
- Choosing the model of the research session: the job takes the role's model from Settings (MIS-0166).

**Accepted risks.**
- A recheck that finds nothing changed still writes `Rechecked`, so the history shows it was looked at.

**Review focus.**
- A recheck job created twice for an entry already queued: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The job kind, tests first.** The model's next-step function and the server know a research job for one entry, created by the request and never by a write, with its needs (role, model, no build) and the instructions that say what the session reads and writes; a second request for an entry whose job is queued or leased answers with that job.
2. **The command.** `research recheck RES-ID` sends the request, prints the job and its place, and is refused for an unknown entry.

## Checklist

- [ ] `research recheck` on a stale entry creates one job and prints its id and where it waits, and on an entry that already has one queued or leased prints that job and creates none, shown by CLI tests against an in-process server.
- [ ] With a fake runner that claims the job and a fake agent that writes `Rechecked`, the entry is `current`, keeps its old finding in history, and the job is `done`, shown by a server test.
- [ ] The command starts no process on the machine, shown by a test that fails if one is spawned.
- [ ] `research recheck` on a missing entry is refused and creates no job, shown by a CLI test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0252, MIS-0166 and MIS-0167 merged: the job kind is added to the queue they build, and `run` is the model for the request.
- Stop if the queue's job needs a field that MIS-0166 did not make; say which.
