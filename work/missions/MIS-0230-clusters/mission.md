+++
id = "MIS-0230"
title = "Signals: clusters with causes read from the record"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0087", "DEC-0073", "DEC-0079", "DEC-0090", "DEC-0091"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0087-telemetry-exact-counts-first-classified-signals-second.md",
  "work/decisions/DEC-0079-production-and-health.md",
  "docs/research/18-telemetry-and-knowledge-synthesis.md",
  "crates/minifactory-events/src/lib.rs",
]
touches = [
  "crates/minifactory-model/src/signal.rs",
  "crates/minifactory-model/src/signal/**",
  "crates/minifactory-model/src/cluster.rs",
  "crates/minifactory-model/src/cluster/**",
  "crates/minifactory-model/src/friction/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-events/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/signal.rs",
  "crates/minifactory-cli/src/signal/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = ["contract", "data"]
depends_on = ["MIS-0228", "MIS-0227", "MIS-0216"]
budget = 240
+++

## Objective

This mission delivers clusters. It is one slice of the feature below, first written as one mission, MIS-0144, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0228, MIS-0227, MIS-0216 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The transcripts are in the warehouse (MIS-0135) and nothing reads them. After this mission a judge session classifies each human message to an agent into zero or more of `correction`, `steering`, `repetition`, `frustration`, from the human's own text and the agent turn before it, under a versioned rubric written from 10 to 20 labelled examples of the project's sessions; no keyword list decides. Each classification is a record with name, value, source `judge`, reason and pointer, tagged with instructions version, model, CLI version and injected entries. Once a month a labelling task of 50 messages appears in the Inbox, one key per behaviour; Health shows each behaviour's measured precision under its rate, with a Wilson interval, and under 50 messages shows the rate without comparison and says when a change is inside the interval. Health › Overview gets RATES (dials), the basis line, TREND and BY ROLE. A cluster (`CLU`, `forming → needs improvement → proposed → resolved`) groups signals with one cause, gets its cause from the record (`rule ignored`, `context missing`, `tool failure`, `model limit`, `unknown`), and asks for an improvement at three signals from two sessions. Classified messages join the mailbox. A behaviour that predicts no hard outcome over 100 missions is proposed for removal.

## Scope

**Out of scope.**
- The judge: MIS-0228.
- Labelling and precision: MIS-0229.
- The view: MIS-0231.
- Comparing with other projects: one project only.
- Improvements and trials: MIS-0145.

**Accepted risks.**
- With one human, samples are small and most monthly changes are noise. Bounded by DEC-0087: the page says so instead of drawing a trend.

**Review focus.**
- `model limit` given as a cause when the rule was not injected: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Clusters.** Grouping, causes from injected entries and error events, the improvement request threshold; classified messages into the mailbox.

## Checklist

- [ ] A cluster of a broken convention injected in its sessions gets `rule ignored`; not injected, `context missing`; with an error event in the window, `tool failure`; otherwise `unknown`, shown by tests.
- [ ] Three signals from two sessions move a cluster to `needs improvement`; three from one session do not, shown by tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0144; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0135, MIS-0139, MIS-0140 (injected ids) and MIS-0143 (mailbox).
- The first rubric's labelled examples come from this repository's own sessions; ask the human for them in the report if the warehouse has fewer than 10 messages.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
