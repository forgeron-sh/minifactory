+++
id = "DEC-0073"
title = "Health and Cost: the factory measures its own signals, where its time and its money go, and an optimizer proposes only changes that pay, each tried before it is kept"
status = "accepted"
amended_by = ["DEC-0112"]
kind = "process"
+++

## Context

The factory knows a lot about itself and shows none of it. The CLI's log has every mission's phases, rounds and refusals; the agents' transcripts show where the human corrected or steered them; every session has a model and a token count. None of it reaches the human as something to act on.

On 2026-12-04 the human asked for two pages. Health holds the signals and where the time goes, mission by mission, from the telemetry. Cost is its own page: figures, a graph, and below them the cost by model and by kind of operation, to see where the money goes.

## Choice

**Health** has four sections:

- **Signals.**
  - Rates: the share of the human's messages to agents that carry a correction, a steering remark or a sign of frustration, over 30 days against the 30 before, each with its sample and its percentile across the factory's projects. Under 50 messages, a rate is shown but not compared.
  - Measures the CLI takes by itself: minutes per mission, review rounds, check time, refusals, and questions per mission (DEC-0066).
- **Time.** Where a mission's time goes from ready to merged, phase by phase: queue, coder, checks, fix rounds, review, waiting on the human. One bar for the last 30 days, and one bar a mission on a common scale.
- **Clusters.** Signals with one cause, with prefix `CLU` and the states `forming`, `needs improvement`, `proposed` (an improvement is proposed for it) and `resolved`. Three signals from two sessions make a cluster ask for an improvement. A review finding that breaks a decision the session was given is "rule ignored"; one that breaks a decision it was not given is "context missing".
- **Improvements.** The optimizer's proposals (below), named improvements in the view (DEC-0079).

**Cost** shows:

- the figures: the budget used, the month against the last, the average cost of a merged mission, the share of input read from the cache (DEC-0080);
- the spend a day over 30 days;
- where it goes: by model, by operation (coder, reviewer, fixer, author, steward, bench, optimizer, product), and each delivery against the appetite its pitch set;
- the missions that cost the most this month.

A delivery past its appetite asks the human whether to go on, as Shape Up's circuit breaker does. A monthly budget, set in the factory's Settings, warns at a threshold.

**The optimizer** is an agent role run every N missions. It reads the telemetry, the clusters and the transcripts of the sessions the CLI launched. Each proposal states:

- what is measured now, the expected gain and the cost;
- the payback in missions, and its confidence;
- a trial with a criterion.

An idea under the bar is counted, not proposed. A human starts the trial or dismisses the proposal with a reason that the next run reads; after the trial, the human keeps or reverts it on what was measured. An improvement has prefix `OPT` and the states `proposed`, `trial`, `adopted` (kept) and `dismissed` (dismissed, or reverted after its trial).

## Consequences

- The view shows Health and Cost under Factory. DEC-0079 and DEC-0080 say how each page is drawn.
- Every session records its model, its tokens in and out, and its cached input, so Cost needs no estimate.
- The optimizer, like the steward, decides nothing: its proposals end at a human gate.
