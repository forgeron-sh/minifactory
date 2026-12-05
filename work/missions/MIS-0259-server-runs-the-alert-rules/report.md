# MIS-0259 report

## What was built, milestone 1

The server evaluates the alert rules of a project over the events it appends. The rules are the files of `<project>/rules/alerts/*.toml`, read again at each evaluation, so an edit takes effect without a restart. `server/src/alerts.rs` reads them one file at a time and runs `minifactory_events::alert::evaluate`, whose state file (keyed by rule and group) is what writes an alert once for the same cause.

An evaluation runs on its own thread, after an append that accepted at least one event (the `events` route and the checks flow). It opens its own DuckDB connection and its own writer (`alerts`), and never takes the lock appends take. Asks that arrive while one runs make one more evaluation, not one each.

A rule file that does not parse is one line in `AlertRun::unreadable` and on stderr (said once while it stays the same); the other rules run.

## Differences from the mission text

- The rules directory is the fixed place `<project>/rules/alerts`, not a field of a project config: the server has no per-project config that reaches the warehouse, and `server.toml` has no home for it that is not a larger change. A setting can be added when there is a second place to look.
- The rules are read at each evaluation rather than watched for change, which is the same effect with no watcher.
- No file outside the touches was edited, apart from the mission's own `status` (`ready`) and this report.

## After the review

Fixed: a coalesced extra pass reads the clock again, and a panic in an evaluation no longer leaves the phase running. Left: the slow-append test is timing based (a two billion row scan).

## Checklist

- One alert for a batch, none for the same cause again: `cargo test -p minifactory-server a_batch_matching_a_rule_writes_one_alert_and_the_same_cause_again_none` (ok).
- A rule that does not parse is reported and the rest run: `a_rule_file_that_does_not_parse_is_reported_and_the_others_run` (ok).
- Appending does not wait for a slow evaluation: `appending_does_not_wait_for_a_slow_evaluation` makes the rule's query scan two billion rows; the append returns while the evaluation still runs (ok). `an_append_evaluates_the_rules_without_waiting_for_them` covers the background path.
- `cargo fmt` and `cargo test -p minifactory-server`: 173 passed, 0 failed (with `duckdb` 2.0.1 on `PATH`).

## Tests removed

None.
