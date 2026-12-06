+++
id = "MIS-0213"
title = "Warehouse: the views behind Cost and the review's measures, the projection and the appetite row"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0079", "DEC-0080", "DEC-0073", "DEC-0087", "DEC-0086", "DEC-0090", "DEC-0074", "DEC-0081", "DEC-0076"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0079-production-and-health.md",
  "work/decisions/DEC-0080-cost-opens-on-the-budget.md",
  "work/decisions/DEC-0073-health-and-cost.md",
  "docs/prototypes/factory-shell.py",
  "crates/minifactory-events/src/lib.rs",
]
touches = [
  "crates/minifactory-events/views/**",
  "crates/minifactory-events/src/**",
  "crates/minifactory-events/tests/**",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/events.rs",
  "crates/minifactory-cli/src/events/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = ["data"]
depends_on = ["MIS-0176", "MIS-0200", "MIS-0202", "MIS-0209", "MIS-0245"]
budget = 240
+++

## Objective

This mission delivers cost and review views. It is one slice of the feature below, first written as one mission, MIS-0139, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0176, MIS-0200, MIS-0202, MIS-0209 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The factory knows its phases, rounds, runs and costs and shows none of it. After this mission three pages under Factory read SQL views over the warehouse. **Production** › Overview draws THE LINE (stations queue, coding, checks, review, human gate, then merged; median time, first-try yield, what the others met; the bottleneck in orange; first pass yield under it), OUTPUT, LEAD TIME, ACTIVITY (a contribution grid in the theme's gradient, solid cells) and STOPPAGES with who answered the questions; › Time draws the Gantt of shares and each mission's minutes by phase. **Health** › Overview shows the exact measures per mission over 12 weeks with sparklines, and the review's measures of DEC-0086 (blocks kept and overturned, escaped defects, review tickets acted on and declined, reviews with no finding, refuted findings per finder, minutes and cost per review); the classified rates and the other sections arrive with MIS-0143 to MIS-0145 and are absent until then. **Cost** opens on THIS MONTH (budget used with projection, spent, average mission cost, from the cache), SPEND A DAY, WHERE IT GOES (by operation as a Gantt of shares, by model, each delivery against its pitch's appetite) and MOST EXPENSIVE. A delivery past its appetite and a month past the budget warning each put one row in the Inbox. Every block follows DEC-0079 and DEC-0081: title in capitals, a grey line saying what it shows, a block that does not fit is left out whole.

## Scope

**Out of scope.**
- The production views: MIS-0212.
- The pages: MIS-0214.
- Rates of classified behaviours, Mailbox, Inspections, Clusters, Improvements: MIS-0143, MIS-0144, MIS-0145.
- Comparison with other projects' percentiles: the scale is drawn with the one project the warehouse holds and says so.

**Accepted risks.**
- The projection is a pace, not a forecast (DEC-0080); the page says so.

**Review focus.**
- Cost of an operation counted twice when a session has two roles over time: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Cost and review views.** Spend by day, operation, model and delivery; projection; review measures; Inbox rows for appetite and budget.

## Checklist

- [ ] Cost by operation sums to the month's spend on the fixture, and a session is counted under one operation, shown by a test.
- [ ] Projection = spend / days gone x days in month, orange past the threshold from Settings, shown by a test with a fixed clock.
- [ ] A delivery whose cost passes its pitch's appetite makes one Inbox row asking whether to go on, shown by a test.
- [ ] Blocks kept counts a block whose proof test failed at the reviewed commit and passes at the merge, shown by a view test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0139; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0154 (check events in the warehouse), MIS-0130 (Checks page), MIS-0134 (review records), MIS-0135 (session costs) and MIS-0138 (appetite). Parallel with MIS-0140 to MIS-0142.
- The prototype's numbers are illustrations; test against the fixture, not the prototype.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.

## Since DEC-0112

- Cost reads valued usage: the warehouse views of MIS-0245 give `value` by day, operation, model and delivery, and the pages show the valued total only. The split by billing (`spend`, subscription share, fast-mode share) is stored and available in the views but not drawn yet. Needs MIS-0245.
- Records with no price are listed under the figures as "unpriced" with their tokens.
