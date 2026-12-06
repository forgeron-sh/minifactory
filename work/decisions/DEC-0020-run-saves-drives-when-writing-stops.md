+++
id = "DEC-0020"
title = "run watches the drives its session may write and saves each one once writing has stopped, and always at the end"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0104", "DEC-0109", "DEC-0117"]
kind = "architecture"
+++

## Context

DEC-0004 saves drives at the CLI's boundaries and leaves open, for a spike, how to save between them: a `drive watch` daemon, agent signals, or a hook. The human asked on 2026-11-25 for drives synchronized as rarely as possible but at once when the agent has finished writing, every time, with no loss, and let the orchestrator choose. Five options were weighed: a separate daemon (one more process to keep alive, platform file watchers), explicit agent signals (lost when the agent forgets or crashes), a hook in the agent's tool (tied to one vendor, one save per write), boundaries only (work between boundaries lost on a crash), and `run` itself, which lives as long as the session and already writes its heartbeat (DEC-0016).

## Choice

- While an agent session runs, `run` watches the folder of each drive the session's role may write (the mission's own drive and the drives the mission declares, where the role is among the writers). It checks each folder every two seconds by listing paths, sizes and modification times, without reading contents.
- A folder that changed and then stayed unchanged for five seconds is saved (`drive save`, the store's rules and caps unchanged) and pushed to the authority when one is configured. A burst of writes gives one save. A folder equal to its last save writes nothing (DEC-0004 already).
- When the session ends, whatever the way (exit, timeout, interrupt), `run` saves each watched drive once more before it writes the session's end.
- A save is first a local commit; a push that fails is retried at the next heartbeat and at the end, and `sync` catches up otherwise. A save refused by the drive's rules (caps, secrets) prints one warning and is retried after the next change; it never stops the agent.
- The boundary saves of DEC-0004 stay, and an agent may still run `drive save` itself.
- The `drive watch` daemon is not built.

## Consequences

- No process to start besides `run`, and no dependency on the agent's tool: any agent launched by `run` is covered.
- At most a few seconds of writes can be lost, and only if the machine itself stops before the quiet period ends.
- A session started by hand, without `run`, gets the boundary saves only.
- The direction's open question on synchronization (daemon, signals or hook) is settled.
