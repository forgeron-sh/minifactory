# MIS-0254 report

Each research kind now has its own staleness period in the Settings record. `Settings.research` holds a `Periods` (benchmark 90, survey 180, study 365, watch 30 days by default), and `Setting::ResearchPeriod(kind, days)` changes one, by the human only and at least 1 day. The key `research.period.<kind>` is read by `research_period_kind`, which refuses any other key and names the four allowed ones.

The server gets `Project::research_staleness(id, now, changed)`. It reads the project's periods on every call and applies them to the entry, so a change takes effect on the next read and nothing is stored. No server read of staleness existed before, so this is the one the sweep and the page will call. The key-to-setting wiring of `minifactory settings set` belongs to MIS-0239, which is not merged: it can call `research_period_kind` and build `Setting::ResearchPeriod`.

## Checklist

- No record gives the defaults: `cargo test -p minifactory-model settings` (`with_no_record_the_research_periods_are_the_defaults`).
- A watch period of 7 makes a watch checked 10 days ago stale and one checked 5 days ago current: `cargo test -p minifactory-server --test server research` (`a_research_period_in_settings_decides_staleness_on_the_next_read`, fixed clock).
- A period of 0 and the key `research.period.poem` are refused naming the bound and the allowed keys: `a_research_period_of_zero_is_refused_naming_the_bound`, `an_unknown_research_period_key_is_refused_naming_the_allowed_keys`.
- An agent role is refused: `an_agent_does_not_change_a_research_period` (model) and `an_agent_cannot_set_a_research_period` (server).
- Local gates: fmt, model settings tests and server research tests pass; clippy and the full suite are left to CI.

## Outside the touches

Two files outside the touches had to change, and are reported here instead of stopping, since the change is mechanical: `crates/minifactory-cli/src/view/factory.rs` (the exhaustive `said` match gains the new setting) and `crates/minifactory-model/src/lib.rs` (the re-export of `research_period_kind`, for MIS-0239).

## Readers of staleness

Before this mission nothing in the server or the CLI called `Research::staleness` or `stale_among`; only the model tests used `Periods::default()`. `Project::research_staleness` is therefore the first server read and takes the project's periods. The pages that show the mark (MIS-0138) will call it.
