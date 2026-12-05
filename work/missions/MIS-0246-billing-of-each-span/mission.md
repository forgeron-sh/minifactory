+++
id = "MIS-0246"
title = "Usage: the `claude-code` adapter says, for each span, whether a subscription covered it, with fast mode and extra usage as metered spans"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0112", "DEC-0090", "DEC-0087"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0112-every-usage-is-recorded-in-tokens-with-its-billing-and-valued-from-a-price-table.md",
  "work/missions/MIS-0245-usage-records-prices-and-valuation/mission.md",
  "work/decisions/DEC-0113-claude-cloud-is-claude-code-started-with-cloud-and-the-session-reports-itself.md",
  "crates/minifactory-events/src/usage.rs",
  "crates/minifactory-events/src/claude_code_source.rs"
]
touches = [
  "crates/minifactory-events/**",
  "catalog/prices.toml",
  "crates/minifactory-model/src/usage.rs",
  "crates/minifactory-model/src/usage/**",
  "crates/minifactory-cli/src/events.rs",
  "crates/minifactory-cli/src/events/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock"
]
drives = []
+++

## Objective

The `claude-code` adapter of MIS-0202 sums tokens. This mission makes it emit one usage record per span of one model, speed and billing, using what Claude Code's OpenTelemetry export says about fast mode and usage past the plan's allowance, and the account's default billing when it says nothing, marked `billing_source = "account"`. It needs MIS-0245 merged first.

## Scope

**Out of scope.**
- Other agents: each has its own adapter slice when it is added.
- Wiring it into the runner: MIS-0242.

## Milestones

Each milestone is a commit, tests first.

1. **Spans and billing, tests first.** Replay recorded exports: standard on subscription, fast mode, past the allowance, API key; each gives the right records.

## Checklist

- [ ] A recorded export of a session on a subscription account with no marker gives one `subscription` record with `billing_source = "account"`, shown by a replay test.
- [ ] A recorded export mixing standard and fast-mode requests gives two records, the fast one `metered` with `speed = "fast"` and `billing_source = "reported"`, shown by a replay test.
- [ ] A recorded export of a session on an API-key account gives only `metered` records, shown by a replay test.
- [ ] The sum of tokens over the records equals the sum over the export's events for every kind, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0245. Read Claude Code's current OpenTelemetry and billing documentation for which attributes mark fast mode and extra usage, and cite the pages and the date in the report; do not rely on memory.
- If the export does not distinguish a span, record it under the account default and say so in the report; do not infer.
- Real recordings may need a Claude Code account; if none is available, hand-built exports that follow the documentation are acceptable, said as such in the report.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
