# MIS-0252 report

## What was done

`minifactory research` now has `new`, `list [--stale]` and `show RES-ID` on the client, in `crates/minifactory-cli/src/research.rs`.

`new` takes `--kind`, `--title`, `--finding` and sources given as `--web URL`, `--path PATH` or `--entry ID`, each repeatable. It writes as the actor of the caller, human or agent, and checks the kind and the model's rules before an identifier is allocated, so a refusal burns no number. An unknown kind is refused naming `benchmark, survey, study, watch`, and an entry with no source is refused with the model's own sentence. The steward may not write research, since DEC-0051 closes the list of what it writes.

`list` prints one line per entry: id, kind, age in days, `current` or `stale` with the reason (`older than 30 days`, or `source changed: PATH`), then the title. `--stale` keeps the stale ones. It uses `Periods::default()` and an empty `Changed`, so only age makes an entry stale until MIS-0254 and MIS-0255.

`show` is the generic `show` with a detail line and fields added for the kind, the last check, the sources and the history of replaced findings (JSON: `kind`, `checked`, `sources`, `history`).

## Checklist

Local gates are fmt and the touched crate's tests, per the project method. Clippy and the full workspace run are left to CI.

- `new` then `show` of a benchmark with a path source: `a_benchmark_is_written_and_shown_with_its_source` (`cargo test -p minifactory-cli --test cli research`).
- Unknown kind and no source refused, nothing written: `an_unknown_kind_is_refused_naming_the_allowed_ones_and_writes_nothing`, `research_with_no_source_is_refused_and_writes_nothing`.
- `list --stale` shows a 40 day old watch with `older than 30 days` and not a 40 day old survey: `stale_lists_a_watch_past_its_period_and_not_a_survey_within_its_own`. The clock is controlled by writing the check time relative to the real clock, since the binary has no clock override.
- `list` line with kind, age and staleness: `list_prints_the_kind_the_age_and_the_staleness_on_one_line`.
- The help test now lists `research` among the work commands. 5 new tests and the 12 help tests pass.

## Outputs

`cargo test -p minifactory-cli --test cli research` printed `running 5 tests`, five `ok` lines and `test result: ok. 5 passed; 0 failed`. `cargo test -p minifactory-cli --test cli -- help` printed `test result: ok. 12 passed`.

## Notes

One file outside the touches changed: `crates/minifactory-cli/src/read.rs`, one line, so that `show` of a research entry calls `research::detail`. The generic show is dispatched there and `shown.rs` has no hook for it, so the line could not live in an allowed file.

`cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` were not run locally, by the project method (CI runs them). The checklist line for them is proven by CI on this PR, not here.

`events::tests::every_builtin_view_answers_on_an_empty_warehouse` fails in this environment with and without this change (it fails on a stashed tree too), so it is not caused by this mission.
