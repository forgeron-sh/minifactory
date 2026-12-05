+++
id = "MIS-0165"
title = "Queue: `next_step` moved from `orchestrate.rs` to the model, unchanged in behaviour"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0102", "DEC-0104", "DEC-0109", "DEC-0021", "DEC-0064", "DEC-0074", "DEC-0080"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "crates/minifactory-cli/src/orchestrate.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the move of `next_step` to `minifactory-model`. It is one slice of the feature below, first written as one mission, MIS-0151, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0157, MIS-0158 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Today `minifactory orchestrate` decides, on the human's machine, which session a mission needs next (`next_step` in `orchestrate.rs`, which MIS-0127 extended with `checks` and `human`), while the server drives the pull request (MIS-0127). After this mission that decision lives in `minifactory-model` as a pure function, and the server calls it natively after each write to create the job it calls for: one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews it; an expired lease puts the job back. No runner exists yet: MIS-0152 builds it, and this mission tests the queue through the protocol.

## Scope

**Out of scope.**
- Jobs, claims, leases and the budget stop: MIS-0166.
- `orchestrate` on the queue, end to end: MIS-0167.
- The runner process and `machine.toml`: MIS-0152.
- Cloud runners and the MCP endpoint: MIS-0153.
- Changing the flow itself: the moved function gives the same steps as `next_step` does today.
- The code backend and the merge: MIS-0127.

**Accepted risks.**
- Until MIS-0152, jobs are claimed only by tests and by `orchestrate`, which claims the jobs it launches so that two humans running it do not launch the same session.

## Milestones

1. **The next step in the model, tests first.** `next_step` and the types it needs move from `orchestrate.rs` to a `schedule` module of `minifactory-model`, with no change of behaviour; `orchestrate` calls it there. Its tests move with it and pass unchanged.

## Checklist

- [ ] `next_step` gives the same step as before for every case of its existing tests, now in `minifactory-model`, shown by `cargo test -p minifactory-model`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0151; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the report of MIS-0146 first, once merged.
- Why `orchestrate.rs`: `next_step` (line 86 when this mission was written) is the decision to move; it is pure. Move it, do not rewrite it.
- MIS-0147 and MIS-0127 must be merged first: they change `orchestrate.rs` and the flow this mission moves. MIS-0128 too: the budget is read from its Settings. If any is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id.
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/orchestrate/tests.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report).
