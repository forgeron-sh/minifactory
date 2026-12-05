# MIS-0246 report

The `claude-code` usage records now tell, for each span, whether a subscription covered it. The mission was refreshed against main and set `ready` first (context and touches now list the usage module, the adapter and `catalog/prices.toml`).

## What the export says

Read on 2026-12-05: https://code.claude.com/docs/en/monitoring-usage and https://code.claude.com/docs/en/fast-mode.

- The `api_request` event carries `speed`, `"fast"` or `"normal"`. This is the only marker of billing in the export. The adapter now keeps it in the event's data.
- Fast mode on a subscription plan is paid from usage credits only, "even if you have remaining usage on your plan", and is not part of the plan's rate limits. A fast request is therefore `metered`, `billing_source = "reported"`, on a subscription account as on an API-key one.
- The export carries nothing for a standard request that went past the plan's allowance. Following the mission note, such a request stays under the account's default billing with `billing_source = "account"`. Nothing is inferred. If Claude Code later exports that, it is one more marker in `usage_of`.
- An API-key account is `metered` by its account billing, so all of its records are metered.

## Change

`usage_of` groups requests by model and speed instead of model alone. A fast group is `speed = fast`, `metered`, `reported`. Others take the span's billing with `account`. A request with no `speed` (an older Claude Code) is standard. `catalog/prices.toml` gains `claude-haiku-5-5` at the public price for prompts up to 100,000 tokens (input 0.10, output 0.50, cache read 0.01, 5m write 0.125, 1h write 0.20 per million tokens, pricing page read on 2026-12-05). The page prices a request over 100,000 prompt tokens at 5 times that, and a record does not carry each request's prompt length, so a Haiku record with such requests is valued below its worth. The file's comment says so. Splitting by prompt length would need the adapter to bucket requests, a separate slice if wanted.

The exports in the tests are hand-built from the documented attributes: no recording of a session with fast mode on a subscription account was available.

## Checklist

- Subscription account with no marker gives one `subscription` record with `account` source: `a_subscription_session_with_no_marker_is_one_subscription_record_from_the_account` (`crates/minifactory-events/tests/usage_billing.rs`).
- Standard and fast mixed gives two records, the fast one metered, fast and reported: `fast_requests_are_a_metered_record_apart_from_the_standard_ones`.
- API-key account gives only metered records: `an_api_key_account_gives_only_metered_records`.
- Token sums equal the export's for every kind: `the_records_sum_to_the_tokens_of_the_export_for_every_kind`.
- `cargo fmt` clean. `cargo test -p minifactory-events -p minifactory-model`: model 867 passed, `claude_code` 11 passed, `usage_billing` 4 passed, `scrub` 7 passed. The tests that need the `duckdb` CLI (alert, compact, ingest, query, transcript, one in write) fail here with `NoDuckDb`, as they do on main in this environment, and are left to CI. Clippy is left to CI.
