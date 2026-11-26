+++
id = "DEC-0025"
title = "A mission the orchestrator stops is held, shown in the inbox, and released by the human"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0021 says that a verdict other than valid, a check that fails, or a merge conflict "stops that mission and puts an item in the inbox", and that the orchestrator moves on to the next queued mission. `minifactory orchestrate` (MIS-0032) also stops a mission when an agent ends without moving its state.

The inbox shows what waits on a human from the state of the store: open questions, proposed decisions, draft missions and missions in `problem`. A mission stopped for any of the reasons above stays `ready`, `running`, `review` or `done`. Nothing records that it stopped or why, so the inbox cannot show it, and the next run of the queue would take it up again and stop again.

The options weighed:
- **A held state.** It is recorded in the store, shown in the inbox, and skipped by the queue.
- **Stop the whole queue at the first such stop.** Nothing is recorded, but the queue no longer moves on and the inbox shows nothing.
- **Skip with no record.** The queue moves on, but every run retries the stopped mission.

The human chose the held state on 2026-11-26.

## Choice

- A mission gains a state `held`, entered by an event that records the state it was in, a reason in one line, and the command the human runs next. The orchestrator records it as the human it acts for. A human may record it too.
- Any state but `draft`, `problem`, `abandoned` and `held` may become `held`. A `done` mission whose merge failed is held as `done`.
- `minifactory mission release <MIS-ID>`, a human gate, returns a held mission to the state it was held in. Nothing else leaves `held`.
- The inbox shows each held mission, oldest first among the others, with its reason and its next command.
- The orchestrator's queue skips held missions. `run` refuses every role on a held mission, naming the reason and `mission release`.

## Consequences

- The model gains one state and two events. Every exhaustive match on the mission's state or events gets its arm in the mission that adds them.
- A stop is visible from the store, so the dashboard and the hypervision of DEC-0019 will see it too.
- The queue mission builds on this decision and on MIS-0032.
