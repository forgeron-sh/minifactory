# MIS-0225 report

## What was built, milestone 1

`minifactory report --kind <kind> --observed <text>` writes one event of the `report` source, with `--workaround`, `--cost`, `--evidence` and `--suspected-cause` as options. The kinds are DEC-0091's closed list (`context-missing`, `instruction-unclear`, `instruction-conflict`, `tool-slow`, `tool-failed`, `tool-missing`, `search-cost`, `environment`, `other`), held by `ReportKind` in the new `minifactory-model::friction`. The event type `dev.minifactory.report.v1` is registered with its schema, and the five free-text fields are content for the retention horizon (DEC-0090).

The command reads `MINIFACTORY_SESSION` and `MINIFACTORY_ROLE` into the envelope, scrubs the data like every event, and goes through the spool when a server is named, else to the local warehouse. A failure to write is printed as a warning (`report not written: ...`) and the exit code stays 0. An unknown kind is refused by the argument parser with the list of kinds.

Every skill under `.claude/skills/` and every file under `crates/minifactory-cli/instructions/` ends with a `## Debrief` section: the five fields, "nothing to report" valid, the line on `minifactory report`, and the kinds.

## Differences from the mission text

- The mission text calls `observed`, `workaround`, `cost`, `evidence` and `suspected-cause` the kinds. DEC-0091 is the authority: they are the fields, and the kinds are the nine of its list.
- Only `observed` is required; the other fields are optional so that a report costs no work.
- Touches refreshed by the mission author step (the coordinator asked for it): `cli.rs`, `main.rs`, `help.rs` (the command is in a help circle, which a test requires) and `events.rs` (its `Places`, `host`, `now_ms` and the `send` module are now `pub(crate)` so `report` reuses them rather than copying them). The CLI change is otherwise one new module and one registered command, to ease the rebase on MIS-0147's second PR.
- The instructions set moves to 3.1.0 (VERSION, CHANGELOG, and the version test of `instructions.rs`), so reports say which debrief they answered. The three files were added to touches for it.
- The report event has no `mission` attribute: the CLI does not know the session's mission without the server.

## Checklist

- Unknown kind refused, valid kind writes an event, unwritable warehouse exits 0: `an_unknown_kind_is_refused_and_writes_nothing`, `a_valid_report_writes_one_event_of_the_report_source`, `an_unwritable_warehouse_prints_why_and_exits_zero` (`cargo test -p minifactory-cli --test report`, 3 passed).
- Every skill and instructions file ends with the debrief: `each_ends_with_the_debrief_in_its_five_fields` (`cargo test -p minifactory-cli --test debrief`, 2 passed).
- Model: `cargo test -p minifactory-model`, 775 passed, including the registry test that every type has a schema.
- Binary unit tests of `help` and `instructions` pass. `events::tests::every_builtin_view_answers_on_an_empty_warehouse` fails here and on main, for lack of the `duckdb` binary; CI has it.
- Not run here: clippy, the workspace suite, deny and the product checks, left to CI.

## Dependencies

None added.
