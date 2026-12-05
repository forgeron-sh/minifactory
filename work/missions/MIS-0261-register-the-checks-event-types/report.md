# MIS-0261 report

## What was built, milestone 1

`dev.minifactory.checks.run.v1` and `dev.minifactory.checks.job.v1` are in the registry of `minifactory-model` with a JSON Schema each (`schemas/`). The server's `checks_flow.rs` now takes the two names from the registry constants `CHECKS_RUN` and `CHECKS_JOB` instead of its own strings, so an emitted type cannot drift from the registry. The `checks://server` source is kept. Events already stored keep their shape, as DEC-0109 asks for no migration, and the names did not change, so the old events still match the new schemas.

## Differences from the mission text

- The repository has no JSON Schema validator and the mission adds no dependency. The server test checks the stored `data` against the registered schema with a small checker of what these schemas use (`required`, `type`, `enum`, and no key outside `properties`).
- The two new schema files were outside the touches, which CI refused. Ely authorized widening the touches (message of 2026-12-05 21:43 UTC, "J'autorise"), so `mission.md` now lists `crates/minifactory-model/schemas/dev.minifactory.checks.*.v1.json`. `registry.rs` is named by `event/**`. No exhaustive match forced anything else.

## Tests removed

None.

## Checklist

- The registry test passes with the two new types: `cargo test -p minifactory-model` gives 863 passed. `every_registered_type_has_a_schema_and_a_version` covers them, and `the_checks_run_and_job_types_are_registered` checks the names and that an event of a `minifactory://` source with the run type validates.
- A checks run written by the server validates against its schema: `the_events_of_a_run_are_registered_and_match_their_schemas` (`cargo test -p minifactory-server --test server checks`, 20 passed, with the `duckdb` CLI on the `PATH`). `a_run_with_four_jobs_enters_the_warehouse_as_five_events_once` still passes.
- `cargo fmt` done. Clippy and the full suite are left to CI.
