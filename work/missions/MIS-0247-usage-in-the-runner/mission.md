+++
id = "MIS-0247"
title = "Usage: the runner writes each session's usage records and the account they were drawn on"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0112", "DEC-0111", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0112-every-usage-is-recorded-in-tokens-with-its-billing-and-valued-from-a-price-table.md",
  "work/missions/MIS-0242-the-runner-wires-the-otlp-receiver/mission.md"
]
touches = [
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-events/**",
  "Cargo.lock"
]
drives = []
+++

## Objective

MIS-0242 wires the OTLP receiver into the runner and writes the session's sums. With DEC-0112 the runner must instead stamp every record with the job's account, provider, job and mission, pass the account's default billing to the adapter, and add an `extra` record for any metered charge the launcher knows (none for local sessions; a `cloud` job writes one duration record flagged `reported_nothing`, DEC-0113). A session that reports nothing writes one zero record flagged as such. This is folded into MIS-0242's work: it needs MIS-0242 merged, MIS-0245 and MIS-0246.

## Scope

**Out of scope.**
- The `cloud` launcher: MIS-0248.

## Milestones

Each milestone is a commit, tests first.

1. **Stamp and send, tests first.** Records carry account and billing default; the zero record; the spool receives them.

## Checklist

- [ ] A fake agent session on a `subscription` account writes records with that account and `billing_source = "account"`, shown by a CLI test.
- [ ] A fake agent that exports nothing leaves one zero record flagged `reported_nothing`, shown by a test.
- [ ] The server's session total after the run equals the sum of the records, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0242, MIS-0245, MIS-0246. Read their reports.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
