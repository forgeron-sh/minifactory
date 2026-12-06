+++
id = "MIS-0278"
title = "Runners: the pools of a runner that has gone expire, and the Inbox entry they held back is released"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0111",
  "DEC-0102",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0244-matching-on-capabilities/report.md",
]
touches = [
  "crates/minifactory-server/**",
  "crates/minifactory-model/src/job.rs",
  "crates/minifactory-model/src/job/**",
  "crates/minifactory-model/src/sweep.rs",
  "crates/minifactory-model/src/sweep/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-model/src/settings.rs",
  "crates/minifactory-model/src/settings/**",
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/view/factory.rs",
]
drives = []
+++

## Objective

A registered pool is never forgotten: the pool of a runner that has gone still counts as able to meet a job and can hold back its Inbox entry (report of MIS-0244). After this mission a pool carries the time of its runner's last claim or heartbeat, the sweep of MIS-0251 drops pools unseen for the lease expiry plus a margin set in Settings, and a job that waited only for a dropped pool shows its Inbox entry again.

## Scope

**Out of scope.**
- The heartbeats on the runner side: MIS-0169 and MIS-0170.

**Accepted risks.**
- A runner paused for longer than the margin must register again; it does so on its next claim.

**Review focus.**
- A pool dropped while its runner still holds a lease: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Expiry in the sweep, tests first.**

## Checklist

- [ ] A pool unseen past the margin is dropped and one with a live lease is not, shown by a sweep test with a fake clock.
- [ ] A job that waited only for a dropped pool shows its Inbox entry, shown by a server test.
- [ ] A runner that claims again registers its pools again, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0244 and MIS-0251 are merged.
- Name the branch `claude/mis-0278-...` so CI runs `check mission`.
