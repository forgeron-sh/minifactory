# Report MIS-0204

## What was built

The Architecture is now an entity of its own, `ARC-0001` (one per project), and an accepted decision changes it through a delta, the way it changes the Product.

**Model (milestone 1).** `architecture.rs` holds the six entry kinds as one `Content` enum: components (`CMP`, with paths and dependencies on other components), conventions (`CNV`, with source, enforcer, paths, the count of reviews that found it broken, and an optional rule key and polarity), pitfalls (`TRP`, with the paths they are about and their origin), libraries (`LIB`, with a ring `adopt`, `trial`, `assess` or `hold`), tools (`TOOL`) and third parties (`TPA`). Entries use the knowledge format of DEC-0089 (`Entry`, citations, ended instead of deleted, versions) and `Architecture::applying` is pure like the Product's. `Convention::wants_a_lint` is true when review is the only enforcer and the broken count reaches three, which the check of MIS-0205 reads. A decision carries `architecture_delta` next to `delta`.

**Store, delta and import (milestone 2).** The server applies both deltas in the write that accepts the decision, under one `syncId`, and a stale entry in either sends the decision back to draft. The protocol, the CLI cache and the readers know the new kind. `decision propose` and `redraft` read `--add`, `--change` and `--end` for both: the `entry` tag of the JSON, or the prefix of the entry, says which. `architecture::claude_md::conventions_from` reads the bullets under `## Code rules` of a `CLAUDE.md` into add drafts with source `CLAUDE.md`.

## Choices

- Per DEC-0109 no stored rows are migrated: `TRP` notes are not turned into pitfalls here, and the note family stays until MIS-0207 removes it. The import of `CLAUDE.md` is a function that returns drafts, not a command, so a decision (or MIS-0205) applies it once. It numbers from a start given by the caller and sets the enforcer to review, since which rule a lint holds is for a decision to say.
- Entry ids of the Architecture and the Product share no counter, and the CLI tells them apart by prefix. Pitfalls use `TRP`, which is also the old trap note prefix: they live in different namespaces (`ARC-0001` entries, not entities).
- Opposite-rule detection is left to MIS-0205, as the mission says; this slice only stores the rule key and polarity.
- Walking `src/` for `mod` files (components derived from code) is MIS-0205's.
- Touches were widened in `mission.md` for the exhaustive matches a new entity kind forces (readers, search, cache, events source) and the recorded-event schema.

- The `CLAUDE.md` import is a function that returns drafts and nothing applies it yet: no command or decision calls it. The mission's line is proved on text by model tests; applying it once is a decision carrying those drafts, which MIS-0205 or the human writes.
- `Convention.broken` has no write path yet: a change draft sets it, and nothing counts reviews. `wants_a_lint` waits for the check of MIS-0205.
- A component's dependencies must exist and be current when it is added or changed.

## Checklist

- A decision of kind architecture with a delta applies it to `ARC-0001` in the accepting write, a stale entry sends it back, and a refused entry refuses the whole acceptance: server tests `accepting_adds_an_entry_to_the_architecture_in_the_decisions_commit`, `one_decision_changes_the_product_and_the_architecture_together`, `a_stale_change_returns_the_decision_to_draft_and_writes_nothing`, `a_refused_entry_refuses_the_whole_acceptance`; CLI test `an_architecture_entry_is_drafted_by_its_tag_and_applied_on_acceptance`.
- Each code rule of `CLAUDE.md` exists as a convention with source `CLAUDE.md`: model tests `each_bullet_of_the_code_rules_becomes_one_convention`, `the_conventions_name_claude_md_as_their_source_and_count_from_the_start_given` (on a copy) and `every_code_rule_of_this_repository_is_imported` (on the real file).
- Local gates: `cargo fmt`, tests of the model, protocol, server and CLI crates. All pass except the six server `warehouse` tests and the CLI `every_builtin_view_answers_on_an_empty_warehouse`, which need the `duckdb` binary this container lacks. Clippy and the rest are left to the CI.
