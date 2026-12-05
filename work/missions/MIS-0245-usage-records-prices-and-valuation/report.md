# MIS-0245 report

The usage record, the price table and valuation are delivered in two milestones. Nothing in the runner or the pages uses them yet (MIS-0242, MIS-0213).

## What was built

`minifactory-model::usage` holds the `UsageRecord` of DEC-0112: session, job, mission, `at_ms`, account, provider, model, `speed`, `billing`, `billing_source`, the five token counts (input, output, cache read, cache write 5 minutes and 1 hour), `reported_cost_micros` and `extra` charges in thousandths of a unit. `PriceTable` reads `catalog/prices.toml`, keeps every row, and picks for a record the latest row whose `effective_from` is not after the record's UTC day. `value`, `spend` and `unpriced` are pure functions of a record and the table. `Totals` sums tokens, value and spend, with subscription and metered kept apart and a count of unpriced records. Money is millionths of the table's currency, integers.

Rules chosen where the decision was silent:
- A fast record with no `fast_multiplier` on its row, or a record with an extra charge whose unit has no price, is wholly unpriced. A part guessed would read as a total.
- A subscription record has a spend of zero even when unpriced, since nothing is paid. A metered unpriced record has no spend.
- A record dated before a model's first row is unpriced.
- The agent's `cache_creation_tokens` go to `cache_write_5m`, the default lifetime, because Claude Code does not split them.

`usage.recorded.v1` is a new registered event type with its schema. `minifactory-events::usage` makes records from the `claude-code` request events (one per model) and turns a record into an event whose id depends only on the span it covers, so a resent span is stored once. The server (`minifactory-server::usage`) reads the records back from the warehouse and gives `usage_view` (by session, model, billing or day), valued at read time, and `session_usage`, the session sums as a view of the records.

## Prices and their source

`catalog/prices.toml` has rows for `claude-fable-5-2`, `claude-opus-5-5` and `claude-sonnet-5-5`, plus the Managed Agents `session_hour` at $0.08. Source: https://platform.claude.com/docs/en/about-claude/pricing, read on 2026-12-05. The page gives no date from which a price holds, so each row starts on the day it was read; records before 2026-12-05 are unpriced until a row with an earlier date is added. Fast mode is 2x on Fable 5.2 and Opus 5.5 per the page. Haiku 5.5 is left out: its price depends on each request's prompt length, which a record does not carry. Other models are left out because their API ids were not known to this session.

## Checklist

- Value is tokens times price per kind, including both cache writes: `a_record_is_worth_its_tokens_times_the_price_of_each_kind`.
- A later row does not revalue earlier records: `a_later_price_row_does_not_revalue_a_record_before_it`.
- Unpriced counts its tokens, has no value, and a new row values it on the next read: `a_model_with_no_price_is_unpriced_and_a_new_row_values_it_on_the_next_read`, and in the server `a_price_added_later_values_what_was_unpriced_without_rewriting_a_record`.
- Spend: `spend_is_the_value_when_metered_and_zero_under_a_subscription`, `an_unpriced_metered_record_has_no_spend_but_a_subscription_one_is_zero`. No field mixes tokens and money.
- A session of a subscription record and a metered fast one gives per-billing sums and a total equal to their sum: server test `a_session_of_a_subscription_span_and_a_metered_fast_span_has_each_and_a_total`.
- The session sums equal the sums of the records: `a_session_cost_is_the_sum_of_its_records_with_the_busiest_model` (model), `the_requests_of_a_session_become_one_usage_record_per_model_that_sums_to_its_cost` (events), `a_span_sent_twice_is_held_once_and_the_session_sums_are_those_of_its_records` (server). The existing test `a_session_cost_is_the_sum_of_its_requests` is unchanged and still passes: `cost_of` now builds records and sums them with `session_cost`. The adaptation is in the code, not in the test. `SessionCost` stays as the session record's shape.
- `cargo fmt` and `cargo test -p minifactory-model -p minifactory-events -p minifactory-server` pass with the `duckdb` 2.0.1 CLI on `PATH` (model 847 unit tests, server 108). Clippy and the other crates are left to CI.

## Left for other slices

- The runner does not call `usage_of` or send usage events yet: MIS-0242. It needs a `Span` (account, provider, billing from DEC-0111).
- Telling subscription from metered inside a session, and fast mode: MIS-0246. Until then `billing_source` is always `account` and `speed` is `standard`.
- No HTTP route or protocol message serves the views; they are a library API of the server for MIS-0213. `minifactory-protocol` was not touched.
