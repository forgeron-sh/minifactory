+++
id = "MIS-0139"
title = "View: Production (the line, output, lead time, activity, stoppages, time), Health's exact measures and the review's measures, and Cost (this month, spend a day, where it goes, most expensive), all read from warehouse views"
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
+++

## Objective

The factory knows its phases, rounds, runs and costs and shows none of it. After this mission three pages under Factory read SQL views over the warehouse. **Production** › Overview draws THE LINE (stations queue, coding, checks, review, human gate, then merged; median time, first-try yield, what the others met; the bottleneck in orange; first pass yield under it), OUTPUT, LEAD TIME, ACTIVITY (a contribution grid in the theme's gradient, solid cells) and STOPPAGES with who answered the questions; › Time draws the Gantt of shares and each mission's minutes by phase. **Health** › Overview shows the exact measures per mission over 12 weeks with sparklines, and the review's measures of DEC-0086 (blocks kept and overturned, escaped defects, review tickets acted on and declined, reviews with no finding, refuted findings per finder, minutes and cost per review); the classified rates and the other sections arrive with MIS-0143 to MIS-0145 and are absent until then. **Cost** opens on THIS MONTH (budget used with projection, spent, average mission cost, from the cache), SPEND A DAY, WHERE IT GOES (by operation as a Gantt of shares, by model, each delivery against its pitch's appetite) and MOST EXPENSIVE. A delivery past its appetite and a month past the budget warning each put one row in the Inbox. Every block follows DEC-0079 and DEC-0081: title in capitals, a grey line saying what it shows, a block that does not fit is left out whole.

## Scope

**Out of scope.**
- Rates of classified behaviours, Mailbox, Inspections, Clusters, Improvements: MIS-0143, MIS-0144, MIS-0145.
- Comparison with other projects' percentiles: the scale is drawn with the one project the warehouse holds and says so.

**Accepted risks.**
- The projection is a pace, not a forecast (DEC-0080); the page says so.

**Review focus.**
- A first-try yield counting a retried step as passed: milestone 1.
- A block cut in half on a short terminal: milestone 3.
- Cost of an operation counted twice when a session has two roles over time: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **Production views.** SQL views for stations, yields, output, lead time, activity, stoppages and the phase Gantt, tested on a fixture warehouse with known answers.
2. **Cost and review views.** Spend by day, operation, model and delivery; projection; review measures; Inbox rows for appetite and budget.
3. **The pages.** Production with two sections, Health's Overview with exact and review measures, Cost; titled blocks, frameless figures, solid cells, whole-block omission.

## Checklist

- [ ] On a fixture warehouse of 10 missions with known phases, the line's medians, yields, bottleneck and first pass yield equal the hand-computed values in the test, shown by view tests.
- [ ] A step that failed once then passed counts against the first-try yield of its station, shown by a test.
- [ ] Cost by operation sums to the month's spend on the fixture, and a session is counted under one operation, shown by a test.
- [ ] Projection = spend / days gone x days in month, orange past the threshold from Settings, shown by a test with a fixed clock.
- [ ] A delivery whose cost passes its pitch's appetite makes one Inbox row asking whether to go on, shown by a test.
- [ ] Blocks kept counts a block whose proof test failed at the reviewed commit and passes at the merge, shown by a view test.
- [ ] At 120x40 each page shows its blocks in DEC-0079's and DEC-0080's order; at 80x24 the blocks that do not fit are absent, never cut, shown by draw tests.
- [ ] The activity grid uses background colour cells and four steps of the theme's gradient, shown by a draw test on two themes.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0154 (check events in the warehouse), MIS-0130 (Checks page), MIS-0134 (review records), MIS-0135 (session costs) and MIS-0138 (appetite). Parallel with MIS-0140 to MIS-0142.
- The prototype's numbers are illustrations; test against the fixture, not the prototype.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
