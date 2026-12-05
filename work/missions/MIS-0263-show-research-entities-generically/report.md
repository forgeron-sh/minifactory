# MIS-0263 report

## What was done

The generic `show` of a `RES` entity now prints the research kind, the last check, the sources and the history of replaced findings itself. `research show` calls the same `read::show`, and the wrapper in `research.rs` is gone.

The detail lives in `research_detail` in `read.rs` and rides the existing detail hook of `shown`. One output change follows from that: the plain text uses the generic fact lines (`sources <name>`, `history finding <text>`) instead of the old `replaced <date> <finding>` line, and in JSON the research kind is `research_kind`. The old wrapper overwrote the generic `kind` (`research`) with the research kind (`benchmark`), which made `show` of research disagree with every other entity. The existing test now reads `research_kind`.

No file outside the touches changed, so no widening was needed.

The human form prints the detail text and not the fields, so the replaced findings are in that text as `replaced <date> <finding>` lines, proven by the unit test `the_human_detail_of_research_lists_the_replaced_findings`. The review found this gap and it was fixed in the one fix round.

## Checklist

- `show RES-0001` and `research show RES-0001` print the same text with sources and history: `show_and_research_show_print_the_same_sources_and_history` (`cargo test -p minifactory-cli --test cli research`: 6 passed, 0 failed).
- `cargo fmt` ran. `cargo test -p minifactory-cli --test cli`: 554 passed, 0 failed. The binary unit tests have one failure, `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, which needs the `duckdb` CLI missing here and is unrelated (already noted in the MIS-0252 report).
- Clippy and the full workspace run are left to CI, per the project method.

## Tests removed

None.
