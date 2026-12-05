+++
id = "MIS-0248"
title = "Runners: the `cloud` kind on Claude Managed Agents, with its session-hour charge as usage"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0111", "DEC-0112", "DEC-0103", "DEC-0102"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0111-a-machine-declares-accounts-and-capabilities-and-a-job-names-what-it-needs.md",
  "work/decisions/DEC-0112-every-usage-is-recorded-in-tokens-with-its-billing-and-valued-from-a-price-table.md",
  "work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md",
  "work/missions/MIS-0170-running-a-job-end-to-end/mission.md"
]
touches = [
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/machine.rs",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  "Cargo.toml",
  "Cargo.lock"
]
drives = []
+++

## Objective

DEC-0111 picks Claude Managed Agents for the `cloud` kind. This mission builds its launcher: start a session with the job's repository, branch and prompt and the job token held in the session's vault, follow its events, renew the lease while it lives, interrupt and archive it, and write its tokens and the `extra` session-hour charge as usage records. Then `kind = "cloud"` is accepted for a pool whose account is `metered` and provider `anthropic`. It needs MIS-0170, MIS-0244 and MIS-0247 merged, and Claude API credentials for an end-to-end run, which the human provides: if none exist when it starts, the mission builds against recorded API responses, keeps the kind refused, and says so in the report.

## Scope

**Out of scope.**
- Claude Code on the web: no-go per the spike.
- Other cloud providers.

## Milestones

Each milestone is a commit, tests first.

1. **The launcher against recorded responses, tests first.** Start, follow, interrupt, archive, and the usage it writes.
2. **The kind accepted.** Validation accepts `cloud` only with a metered Anthropic account; an end-to-end run when credentials exist.

## Checklist

- [ ] A fake Managed Agents server drives a job from claim to done, with the lease renewed during it and every lease returned at the end, shown by a CLI test.
- [ ] A killed runner interrupts and archives the remote session on stop, shown by a test.
- [ ] The usage written holds the session's tokens as `metered` records and one `extra` record of session-hours, shown by a test.
- [ ] `kind = "cloud"` on a `subscription` account is refused with the reason on one line, shown by a unit test.
- [ ] The job token never appears in the session's prompt or events, only in the vault entry, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0170, MIS-0244, MIS-0247. Read the spike report first, then the current Managed Agents documentation; cite the pages and the date. The API is a beta: pin the beta header in one place.
- Do not use the human's credentials unless the human gave a key for this mission.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
