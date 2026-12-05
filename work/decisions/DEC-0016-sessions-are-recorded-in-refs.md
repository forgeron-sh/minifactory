+++
id = "DEC-0016"
title = "Each agent session that run launches is an entity in the refs, with a heartbeat, so anyone can see what runs"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0102", "DEC-0104"]
kind = "architecture"
+++

## Context

The steps of the work are events in the refs (DEC-0003), so any clone knows where a mission stands. Nothing records that an agent session is running: `minifactory run` launches it and writes nothing (NB-0051), so two sessions of one role can run at once, and a dashboard cannot show what runs. The human asked on 2026-11-25 for running sessions to be visible from the refs, from any machine and later from a phone, and accepted this decision in the same instruction.

## Choice

- A session is an entity with its own ref (DEC-0009): `sessions/SES-NNNN`, numbered by a counter like the others. Its snapshot holds the mission, the role, the machine it runs on, when it started, its last heartbeat, and how it ended.
- `run` creates the session before it launches the agent, writes a heartbeat event at a fixed interval while the agent runs, and an ended event when it stops: the exit code, a timeout, or an interrupt. Each write is pushed to the authority when one is configured; a failed push never stops the agent (as for drives).
- A session is `running` while its last heartbeat is recent (under three intervals), `stale` when it is older and no end was written (the process that ran it died), and `ended` once it has an end. `stale` is computed by the reader from the time, not written.
- `run` refuses to launch a role on a mission while a `running` session of that role exists on it. A `stale` one does not block: `run` records it as `lost` and goes on.
- The detail of what an agent does, command by command, stays in its own tool: the refs carry the session, its steps and its heartbeat, at the minute, not a live stream.

## Consequences

- `list sessions`, `show SES-…`, `log SES-…` and the mission's `board` show what runs and what ran, on any clone after a `sync`, and a read-only dashboard can read the same refs.
- NB-0051 is settled by the missions that implement this decision.
- A heartbeat is a commit and a push every interval: refs grow by one commit per interval per running session. Accepted at a default interval of five minutes.
