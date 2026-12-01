+++
id = "DEC-0044"
title = "The end of a session and its kept log are recorded in one write: both refs move in one transaction, or neither does"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0039 keeps a session's log as one blob on `refs/minifactory/logs/<SES-ID>` when the session ends. MIS-0060 writes it just after the end is recorded, because the end waits on the store lock (DEC-0034). A reader can see an ended session with no log yet, and for good if `run` is killed between the two writes (NB-0205).

On 2026-12-01 the human approved the supervising agent's proposal and delegated the decision and its execution.

## Choice

- When `run` records the end of a session, the end commit on the session's ref and the log blob on its log ref are written under one hold of the store lock and moved in one reference transaction: a reader sees both or neither.
- A log that cannot be read (a file removed or unreadable) does not stop the end: the end is recorded alone, and the session log's absence is the only trace, as today.
- A session whose end was recorded before this decision, without a log, reads as it does today.
- The push at the end of a session sends both refs, atomically, as MIS-0060 does.

## Consequences

- `logs <SES>` on an ended session always finds its log in the store, unless its file could not be read.
- The write path of a session's end gains a store function that moves two refs at once; the store's transaction code is the place for it.
