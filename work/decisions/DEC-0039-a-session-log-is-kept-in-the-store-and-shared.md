+++
id = "DEC-0039"
title = "When a session ends, its log is kept in the store under refs/minifactory/logs/ and shared with the authority"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0104"]
kind = "architecture"
+++

## Context

DEC-0038 makes `run` copy what an agent writes to a local log per session, and keeps that log out of git: it may hold a secret, and it can be large. A log that lives on one machine is lost with that machine's clone, and a human who supervises from another clone cannot read it.

On 2026-11-30 the human asked that a session's log be recorded in git when the agent ends, refs included. Asked to choose between sharing always, sharing on a per-project opt-in, or keeping logs local, the human chose to share always, knowing that whatever an agent prints, a secret included, then reaches the authority.

## Choice

- This decision replaces one point of DEC-0038: "never committed and never pushed". Everything else in DEC-0038 stands. The local file stays the live log while the session runs.
- When a session ends, whatever the ending (exit, non-zero exit, timeout, interrupt, question), `run` writes the whole log file as one blob in a commit on its own ref, `refs/minifactory/logs/<SES-ID>`, under the store's lock, with the usual actor line of a store commit. One ref per session and no history between them, so one log can be deleted without touching another.
- The ref is sent with the session's records when `run` pushes at the end of the session, and by `sync`, like every ref under `refs/minifactory/`. A log is never rewritten once written.
- `minifactory logs` reads the local file when it exists, else the ref, so a log is readable from any clone after `sync`. `-f` needs the local file; on a session with only the ref, it prints the log and exits.
- A session that ends with no log file (launched before DEC-0038, or the file could not be written) gets no ref, and that is not an error.
- No size limit and no removal command in this decision. Both are left to a later decision once the size of real logs is known.

## Consequences

- A log is as public as the authority. The guide says so next to `agent.toml`: a human who does not want that must keep secrets out of what agents can print, or not use this version.
- The authority grows by every log, in git's compressed form.
- Implementation is a dedicated mission, after the one that builds DEC-0038.
