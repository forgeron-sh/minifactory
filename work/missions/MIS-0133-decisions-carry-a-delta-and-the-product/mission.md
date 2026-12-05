+++
id = "MIS-0133"
title = "Decisions get the template (gain, risk, size, review_if, from) and a delta applied on acceptance; the Product (identity, glossary, features) as cited current state with `product check` in the checks; the Decisions and Product pages"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0068", "DEC-0069", "DEC-0089", "DEC-0066", "DEC-0010", "DEC-0076", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-a-decision-says-what-we-gain-and-risk-and-carries-a-delta.md",
  "work/decisions/DEC-0069-the-product-is-a-current-state-in-the-store.md",
  "work/decisions/DEC-0089-knowledge-cites-the-code-and-is-checked-at-every-change.md",
  "crates/minifactory-cli/src/decision.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/decision.rs",
  "crates/minifactory-model/src/decision/**",
  "crates/minifactory-model/src/knowledge.rs",
  "crates/minifactory-model/src/knowledge/**",
  "crates/minifactory-model/src/product.rs",
  "crates/minifactory-model/src/product/**",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/decision/**",
  "crates/minifactory-cli/src/product.rs",
  "crates/minifactory-cli/src/product/**",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  ".minifactory/checks.toml",
]
drives = []
+++

## Objective

A decision of a project Minifactory runs is a text, and nothing in the store says what the product is now. After this mission a decision holds `kind`, what is decided, `gain`, `risk`, `size` with its meaning, `review_if`, `from`, optional prose, and a **delta** of drafts of entries (`+`, `~`, `-`), each naming the version of the entry it was written on. Accepting the decision applies its delta in the same write; if another accepted decision changed an entry since, acceptance is refused and the decision returns to draft. Superseding undoes nothing. The **Product** lives in the store: one Identity, Terms (`TRM`) and Features (`FEAT`, `proposed → building → live → deprecated → removed`). Every entry carries citations (paths, symbols, or `path:start-end` with a short content hash), provenance (who wrote it, who last confirmed it) and, instead of deletion, an end (DEC-0089 item 1). A mission declares a product delta on features; the merge applies it, `building` while it runs, `live` with its outcome checks when it merges. `minifactory product check` reports a live feature with no outcome check, an unused term, a feature naming no decision, a cited path or symbol gone, a cited range whose hash changed, and two terms with one name; it runs as a step of the checks (one CI job, DEC-0099). A question may close to a term or a feature. The Decisions page shows kind, size and what each authorizes, a decision opens on the tabs Decision and Delta, and the Product page under Knowledge has Identity, Glossary and Features, opening on Features.

## Scope

**Out of scope.**
- The Architecture's entries and `architecture check`: MIS-0136. The delta format is shared; this mission defines it for Product entries and leaves the entry kinds open for that mission to add.
- `minifactory context` and injection into sessions: MIS-0140.
- This repository's own decisions keep their format (DEC-0068, DEC-0001).

**Accepted risks.**
- The content hash of a cited range is over the text of those lines, so a reformat changes it. Accepted: the check then asks for a confirmation, which is cheap, rather than missing a change.

**Review focus.**
- Two decisions with deltas on the same feature accepted in turn: milestone 2.
- A mission adding a feature (DEC-0068: a mission never adds an entry): milestone 3.
- A cited path renamed in git counted as gone: milestone 4.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The decision template fields with their closed lists; the delta and its versioned drafts; the Product's identity, terms and features with citations, provenance and ends; the pure application of a delta with the version check.
2. **Acceptance in the store.** Accepting a decision applies its delta in one write, refuses on a stale version and returns the decision to draft; superseding writes nothing back; `minifactory decision` gains the template fields and `delta {add,change,end}`.
3. **Missions and the Product's life.** A mission's product delta (changes and ends of features only); `building` while the mission runs, `live` with outcome checks at the merge; `minifactory product {show,term,feature}` reads; question closing destinations `term` and `feature`.
4. **`product check`.** The six reports, as a job of `.minifactory/checks.toml` that fails the run; renames git records count as moves, not as gone paths.
5. **The view.** Decisions list with kind, size and what each authorizes; Decision and Delta tabs (delta grouped by page); `v` accepts and applies, `x` rejects; the Product page with three sections as tabs; proposed decisions in the Inbox with kind and size.

## Checklist

- [ ] A decision missing `gain`, `risk` or `size`, or with a size outside `XS` to `XL`, is refused at write, shown by tests.
- [ ] Accepting a decision whose delta adds `FEAT-0001` and changes `TRM-0002` writes both in the same store commit, each naming the decision, shown by a store test that reads the commit.
- [ ] Two proposed decisions drafted on version 1 of `FEAT-0003`: accepting the first succeeds, accepting the second is refused and leaves it `draft`, shown by a test.
- [ ] Superseding a decision leaves its entries unchanged, shown by a test.
- [ ] A mission delta that adds a feature is refused at write; one that changes a feature moves it to `building` when the mission runs and `live` at the merge with its outcome check named, shown by orchestrator tests.
- [ ] `product check` reports, each in one line naming the entry: a live feature with no outcome check, a term no feature uses, a feature with no decision, a cited path that is gone, a range whose hash changed, and two terms with one name; it reports nothing on a clean fixture and does not report a path git records as renamed, shown by tests.
- [ ] An ended entry leaves `product show` and stays readable with `--ended`, shown by a test.
- [ ] `product check` runs in this repository's CI as a step of its single job (DEC-0099), shown by the checks file and a linked run.
- [ ] The Decision tab shows gain, risk, size and review_if before the prose; the Delta tab groups drafts by page; the Product page opens on Features, shown by draw tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0126 (plan decisions), MIS-0129 and MIS-0132 (ticket and question destinations). Parallel with MIS-0134 and MIS-0135, which do not touch these modules.
- Author's choice: one `knowledge` module in the model holds citations, provenance, ends and the delta, so the Architecture (MIS-0136) and Research (MIS-0137) reuse it.
- A mission is longer than one to two agent days if milestone 5 is not reached by the end of the first day: stop after milestone 4 and say so; the author will split the view out.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
