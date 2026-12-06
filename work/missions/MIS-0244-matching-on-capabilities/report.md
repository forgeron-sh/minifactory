# MIS-0244 report

A job now states what it needs beyond the tool, the model and the build, a runner's offer lists its pools, and the server grants a lease only on a pool that meets every need and whose account has a free slot.

## What was built

**Model.** `schedule/job/pool.rs` holds `Pool`, `Account`, `Billing`, `Isolation`, `Pick` and `missing`. `Needs` gained `fallback`, `isolation`, `billing` and `tags`, all omitted when empty so a job stored by MIS-0166 still parses. `Offer` gained `pools`. `Pool::meets` is the pure rule: it returns how far down the model's fallbacks the pool had to go, or none. A model need matches by id, alias or class through the catalog, and a name the catalog does not know matches only by exact name. `Offer::pick` keeps the pools that meet and have a free account slot, then prefers the earliest model of the fallbacks and then the account with the most free slots. An offer with no pools is matched as in MIS-0166 and meets only a job with no new need. `missing` says in one line what no registered pool offers (model, tag, agent, billing, isolation, build, or "no single pool meets the needs together").

**Settings.** The needs come from Settings per role: `billing.<role>`, `isolation.<role>`, `fallback.<role>` and `tags.<role>` (new `Setting` variants and `AgentSetting` fields, CLI keys that `settings show` lists). The role's model is still the mission's own model when Settings names none. A mission has no field for these needs, so none comes from the mission.

**Server.** Migration 9 adds `jobs.account` and a `pools` table. A claim registers its pools (by runner token and pool name), then checks every queued job against all registered pools and writes one inbox entry `unmeetable:<job>` for a job none could ever meet, which `INSERT OR IGNORE` keeps to one. Nothing is said while no pool is registered. The claim counts the leased jobs of each account across all runners, applies `pick`, and stores the account on the lease. A lapsed lease frees the slot through the existing expiry.

## Choices to know about

- An account is identified by its name alone, across machines and providers.
- A claim from a runner that offers only a fallback model can take a job while a pool offering the first model exists but did not claim. The preference for the first model holds among the pools of one claim only.
- A registered pool is never forgotten (`pools.seen` is kept but unused), so a pool of a runner that is gone still counts as able to meet a job and can hold back its inbox entry. Expiring pools is a follow-up.
- The catalog is the bundled one. A project's override files in the data directory (DEC-0111) are not read yet.
- Building the offer from `machine.toml` is MIS-0169's, with the runner; no CLI code builds pools yet.

## Touches widened

Under Ely's authorization of 2026-12-05 (message cmsg_01AQRAMNgk9Rom14CVokWNoANdfQr4mJZSt6VnnuDPtsL1): `crates/minifactory-model/src/settings.rs`, `crates/minifactory-cli/src/settings.rs` and `crates/minifactory-cli/src/view/factory.rs` (new Setting variants, keys and the exhaustive match), `crates/minifactory-server/migrations/project/0009-pools.sql`, `crates/minifactory-server/tests/server/import.rs` (schema constant 8 to 9), and `crates/minifactory-model/src/schedule.rs` (re-exports).

Main did not compile its tests (checked on a clean `origin/main`), the merge of MIS-0187 and the review route having met, and CI of this PR failed on it. Three test-only fixes: `route: None` in `crates/minifactory-model/src/change/runs.rs`, and in `crates/minifactory-server/tests/server` the three new `CodeBackend` methods in `ticket_follow.rs` and the dropped argument of `checks_flow::refresh` in `checks.rs`.

## Tests removed

None. Three existing literals gained the new fields: `Needs` and `Offer` in the model's `job/tests.rs` and `Offer` in the server's `tests/server/jobs.rs` helper `offer`.

## Checklist

- Model, billing and tag: `jobs::jobs_needing_a_model_a_billing_and_a_tag_go_to_the_runner_that_offers_each`, with the model tests `a_pool_meets_a_model_by_id_alias_or_class_and_each_other_need`.
- Fallback: `jobs::a_job_whose_first_model_nobody_offers_goes_to_a_pool_offering_its_fallback` and `the_fallback_is_tried_in_order_and_the_first_model_ranks_first`.
- Account slots: `jobs::two_runners_on_one_account_hold_no_more_leases_than_its_slots` (five jobs, two leases, a lapsed lease gives its slot back).
- Inbox once: `jobs::a_job_no_registered_pool_could_meet_makes_one_inbox_entry_naming_what_is_missing`.
- No new need: the thirteen earlier `jobs::` tests pass unchanged; `an_offer_without_pools_meets_only_a_job_with_no_new_need`.
- Local gates: `cargo fmt`; `cargo test -p minifactory-model` 898 passed; `cargo test -p minifactory-server jobs::` 14 passed; clippy of model and server clean. Sixteen server tests of the warehouse and query routes fail here only because the `duckdb` binary is not installed; CI installs it.
