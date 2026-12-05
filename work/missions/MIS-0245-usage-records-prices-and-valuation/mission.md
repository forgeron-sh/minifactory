+++
id = "MIS-0245"
title = "Usage: the usage record with its billing, the price table, and valuation as a pure function"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0112", "DEC-0087", "DEC-0090", "DEC-0109"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0112-every-usage-is-recorded-in-tokens-with-its-billing-and-valued-from-a-price-table.md",
  "work/decisions/DEC-0087-telemetry-exact-counts-first-classified-signals-second.md",
  "work/missions/MIS-0202-otlp-receiver-and-session-cost/mission.md",
  "crates/minifactory-model/src/session.rs",
  "work/missions/MIS-0202-the-claude-code-source-and-session-cost/report.md",
  "work/missions/MIS-0175-events-sent-from-a-spool/report.md"
]
touches = [
  "crates/minifactory-model/src/usage.rs",
  "crates/minifactory-model/src/usage/**",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/event/registry.rs",
  "crates/minifactory-model/schemas/**",
  "catalog/prices.toml",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-events/**",
  "Cargo.lock"
]
drives = []
+++

## Objective

MIS-0202 gives each session one model, tokens in and out, and cached input. This mission replaces that with the usage record of DEC-0112: per model, billing and speed, with input, output, cache read, cache write (5 minutes and 1 hour), `reported_cost`, `extra` charges and `billing_source`. It adds the price table `catalog/prices.toml` with rows kept by `effective_from`, and the valuation as a pure function of a record and the table (`value`, `spend`, `unpriced`). The server stores usage records as events and exposes warehouse views of tokens, value and spend by session, model, billing and day. It needs MIS-0202 and MIS-0175 merged first.

## Scope

**Out of scope.**
- Telling subscription from metered inside a session: MIS-0246.
- The pages: MIS-0213 and MIS-0214.
- Wiring the runner: MIS-0242.

## Milestones

Each milestone is a commit, tests first.

1. **Record, prices and valuation, tests first.** The model types, the price table loader, `value`, `spend` and `unpriced` as pure functions.
2. **Storage and views.** Usage as an event kind of the warehouse, a session's totals as a view of its records, the session record's sums kept as that view.

## Checklist

- [ ] A record of a model with a price row in force at its date has `value` equal to tokens times price per kind, including 5-minute and 1-hour cache writes, shown by unit tests with fixed numbers.
- [ ] The same record valued after a second price row is added with a later `effective_from` still uses the earlier row, shown by a test.
- [ ] A record of a model with no price is `unpriced`, counts its tokens, and has no value, shown by a test; adding the row values it on the next read.
- [ ] `spend` equals `value` for `metered` and zero for `subscription`, and the total never converts one into the other, shown by tests.
- [ ] A session of two records, one `subscription` and one `metered` fast-mode, gives per-billing sums and a valued total equal to the sum, shown by a server view test.
- [ ] The session sums of MIS-0202 (model, tokens, cached input) equal the sums of the session's usage records, shown by the existing test adapted, with the adaptation named in the report.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0202 (PR 138) and MIS-0175 merged. Read the reports of both.
- Valuation is never stored: a view computes it, so a corrected price revalues the past (DEC-0112).
- Ship prices only for models whose current price you can cite from the provider's pricing page; name the page and date in the report. An empty row is better than a guessed one.
- No common unit: there is no field that mixes tokens of subscription with money.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
