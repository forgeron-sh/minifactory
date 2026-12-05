+++
id = "DEC-0112"
title = "Every session records its usage in tokens by model and kind, each tagged as covered by a subscription or billed per use; a price table values it; the dashboard first shows the valued total"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0073 and MIS-0202 give each session one model, tokens in and out, and cached input. On 2026-12-05 the human asked for more:

- A full report of token usage per session: input, output, cache read and cache write.
- A price table, to say what each session cost.
- To tell what is covered by a subscription (real cost zero) from what is billed per use (real spend), including inside one session: a subscription session that also uses fast mode, or runs past its allowance, pays part of its tokens per use.
- No common unit between the two. The first dashboard shows the total valued cost; the distinction is stored now and shown later.

## Choice

**The usage record.** A session has many usage records, not one. One record is the tokens of one model, in one billing, at one speed:

| Field | Meaning |
| --- | --- |
| `session`, `job`, `mission`, `at` | whose usage, and when (the end of the span it covers) |
| `account`, `provider`, `model` | from the job's runner and the agent's report |
| `input`, `output`, `cache_read`, `cache_write` | token counts, exact, as the agent reports them; `cache_write` keeps the 5-minute and 1-hour parts apart when reported |
| `speed` | `standard` or `fast`, when the agent says |
| `billing` | `subscription` or `metered` |
| `reported_cost` | the agent's own figure when it gives one, kept to compare with the valued cost, never used as the cost |
| `extra` | other metered charges of the span, such as a Managed Agents session-hour, with their unit and quantity |

A mixed session is therefore several records. The session's usage is the sum of its records, never stored as a total.

**Where `billing` comes from.** The account's `billing` (DEC-0111) is the default. An adapter overrides it for a span when its source says the span was not covered: fast mode, extra usage past the allowance, a model outside the plan. When the source says nothing, the default stands, and the record is marked `billing_source = "account"` rather than `"reported"`, so a later reader knows which was a guess. Which events carry that information is read from the agent's current documentation by the adapter's slice, never from memory.

**The price table.** `catalog/prices.toml` (DEC-0111) has one row per model and period: provider, model, `effective_from`, and prices per million tokens for `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h`, plus a `fast_multiplier` and per-unit prices for `extra`, with the currency. Rows are kept, not replaced, so a past session is valued at the price of its day.

**Valuation.**

- `value = tokens x price of the row in force at the record's date`, a pure function of the record and the table, in the model crate. It is computed when read (a warehouse view), never stored, so adding or correcting a price revalues the past.
- A record whose model has no price is `unpriced`: its tokens count, its value is absent, and Cost lists it.
- `value` is the list-price worth of the usage whatever its billing. `spend` is `value` when `billing = "metered"` and zero when `"subscription"`. Nothing converts a subscription into money, and no common unit is invented: tokens stay tokens, spend stays money.

**What is shown.**

- First: the valued total (`value` over all records) in Cost, by day, operation, model and delivery (DEC-0080). It is what the factory is worth to run, whoever pays.
- Stored and queryable from the start, shown later: tokens and value split by `billing`, `spend`, the share of a session on subscription, the share of fast mode. The warehouse views carry them; the pages do not draw them yet.
- The budget of a project (DEC-0102, DEC-0080) is checked against the valued total until the human says to check `spend`. A setting for that is a later decision.

**Reporting.** Usage is an event kind of the warehouse (DEC-0090), written by the runner's receiver (MIS-0242) and sent through the spool, so it reaches the project's server like any event. A session whose agent reports nothing records one zero record and says so; its tokens are not estimated.

## Consequences

- MIS-0202's session record (model, tokens, cached input) becomes the sum of usage records. DEC-0073's "every session records its model, its tokens in and out, and its cached input" is widened to the table above.
- A change of price is a data change and rewrites no history. A provider or model with different token kinds adds fields to the usage record in the model crate, once.
- Any agent can fill the same record. An agent that reports no cache numbers leaves them zero.
- The cost of `cloud` sessions (DEC-0111) is their tokens plus an `extra` record for the session-hours.
- Amends DEC-0073 (what a session records), DEC-0087 (what the telemetry counts), DEC-0090 (a usage event kind) and DEC-0080 (Cost reads valued usage).
