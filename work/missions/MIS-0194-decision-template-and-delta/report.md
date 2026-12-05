# Report MIS-0194

## What was built

A decision can now carry the template of DEC-0068 and a delta on the Product, and the server applies the delta in the write that accepts the decision.

**Model (milestone 1).**
- `knowledge`: citations (path, symbol, range with a short content hash), provenance (`Author`: decision or mission), `End`, versioned `Entry`, and the generic `Draft` (`add`, `change`, `end`, each naming the version it was written on). The Architecture and Research reuse it with their own entry kinds.
- `product`: identity, terms (`TRM-NNNN`) and features (`FEAT-NNNN`) with their closed status list, and the pure `Product::applying(decision, delta)`. A stale version, an existing or missing entry, an ended entry and malformed content each have their own refusal.
- `decision`: `DecisionKind`, `Size` (`XS` to `XL`, anything else does not parse) and `Template`. A decision with a template and an empty `gain`, `risk`, `decided`, `review_if` or `from` is refused by `validate`; a delta without a template is refused.
- `DecisionStatus::Draft` and the events `Returned` (written by the server only, refused on the append path) and `Redrafted`.
- The Product is one entity kind, `PRD-0001`, so that its entries change in the same transaction as the decision.

**Server and CLI (milestone 2).**
- `writer.rs`: accepting a decision with a delta loads the Product, applies the delta and writes the decision and the Product under one `syncId`. If an entry moved since the draft was written, the server writes `Returned` with the reason instead, and the decision is `draft`. Any other refusal of the delta refuses the whole write. Superseding writes nothing to the Product.
- `decision propose` takes the template (`--kind --decided --gain --risk --size --review-if --from`, given whole or not at all, `--size-means` optional) and the delta (`--add JSON`, `--change ENTRY VERSION JSON`, `--end ENTRY VERSION`). `decision redraft` rewrites a draft. `decision accept` fails with the reason and the fix when the decision came back to draft.

## Checklist

- Missing `gain`, `risk` or `size`, or a size outside `XS` to `XL`: model tests `a_decision_without_gain_risk_or_size_is_refused` and `a_size_outside_xs_to_xl_does_not_parse`; server test `a_decision_missing_its_gain_is_refused_at_write`; CLI tests `a_template_given_in_part_names_what_is_missing` and `a_size_outside_xs_to_xl_is_refused`.
- One commit for `FEAT-0001` added and `TRM-0002` changed, each naming the decision: server test `accepting_writes_the_added_and_changed_entries_in_one_commit` (the Product and the decision share the `syncId`, `wrote` is the accepting decision).
- Two drafts on version 1 of `FEAT-0003`: server test `the_second_of_two_drafts_on_one_version_returns_to_draft` and CLI test `accepting_applies_the_delta_and_a_stale_draft_returns_to_draft`.
- Superseding leaves the entries alone: server test `superseding_a_decision_leaves_its_entries_alone`.
- Local gates (project rule): `cargo fmt`, tests of `minifactory-model`, `minifactory-protocol`, `minifactory-server` and `minifactory-cli`. Clippy and the rest are left to the CI.

## Things to know

- Outside the listed touches, and now listed in the mission: adding an entity kind forces an arm in every exhaustive match on kinds (CLI readers, `note.rs`, `search.rs`, the events crate) and a recorded-event schema (`schemas/dev.minifactory.product.recorded.v1.json`); `flow.rs` names the `draft` state of a decision.
- `draft` is also a mission state, so the glyph lookup by name in `ui.rs` keeps reading `draft` as a mission's; a decision in draft shows with the mission mark there.
- A delta's `change` keeps the feature's status: where a feature is in its life is MIS-0195's.
- Failures not caused by this change: three server `warehouse` tests, one `minifactory-events` alert test and `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, which need the `duckdb` binary that this container does not have.
- Not done here, as the mission says: the Decision and Delta tabs and the Product page (MIS-0197), `product check` (MIS-0196), citations written from the CLI (the delta carries them in the model and the server; the CLI options give none yet).
