# MIS-0206 report

## What was done

This slice adds the research entry (`RES`) to the model and wires it through the protocol, the server and the exhaustive matches of the CLI and the events crate. `Research` holds a title, a finding, a kind (`benchmark`, `survey`, `study`, `watch`), sources (a web page, a path, or another entity), its author, when it was last checked, what it feeds and a history of replaced findings.

Staleness is never stored. `Research::staleness(now, periods, changed)` answers `Current` or `Stale` with the reason: a changed source (a cited path, a directory containing a changed path, a renamed path by its old name, or a cited entity) or an age past the period of its kind. `Periods::default()` makes a watch the shortest (30 days). `stale_among` is the shared function that tells which of the cited research is stale, for MIS-0138 to show the mark.

The recheck is the `Rechecked` event: it replaces the finding and the sources, sets the check time, and pushes the old finding to the history. The server accepts it from any role, and `RES` is a stored kind of the protocol.

## Checklist

- Watch past its period stale, benchmark with a changed cited path stale, survey within its period current, with a fixed clock: `cargo test -p minifactory-model research::` (`a_watch_past_its_period_is_stale_and_a_survey_within_its_period_is_current`, `a_benchmark_whose_cited_path_changed_is_stale_within_its_period`, `a_cited_path_that_was_renamed_is_a_changed_source`).
- Recheck with the fake agent keeps the old finding and sets current: `a_recheck_sets_current_and_keeps_the_old_finding_in_history` (model) and `a_recheck_by_a_fake_agent_keeps_the_old_finding_and_sets_it_current` (server, `cargo test -p minifactory-server --test server research`).
- Checks: fmt, model and server tests, clippy on both crates pass locally; the rest is left to CI.

## Left for follow-up slices

- The CLI `research {list,show,new,recheck}` commands. `recheck` has no queue to launch a session on yet (see `agents steward run`), so it waits with the queue; `list` and `show` already work through the generic `list` and `show` since `Research` is a `Shown` kind.
- The periods as Settings (they are `Periods::default()` for now) and the reading of what changed since a check from the code's history.
- The knowledge-base format (`Entry`, citations, end) is not used: DEC-0071 makes research an entity of its own, and its sources carry what a citation would.
- `RES` and `WAT` notes are not migrated: no stored rows exist before release 1 (DEC-0109).
