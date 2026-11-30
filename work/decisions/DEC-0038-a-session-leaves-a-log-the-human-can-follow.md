+++
id = "DEC-0038"
title = "run copies what the agent writes to a local log per session, which minifactory logs and view show while it runs"
status = "accepted"
kind = "architecture"
+++

## Context

The first run with real agents (2026-11-30, a demo project on macOS) showed a session as one line: `orchestrate` printed nothing until the agent ended, then its final text. Claude Code in print mode (`-p`) writes only its last answer. To see what an agent was doing, or why it stopped, the human had to find the vendor's own transcript under `~/.claude/projects/` and read it with `grep`. That is how the cause of the first failure (a hook of the user's configuration rewriting every shell command) was found, by hand.

`board`, `log` and the drive show what an agent declared and produced, not what it is doing. A human who supervises wants what `docker logs -f` gives: the last lines, live.

DEC-0013 keeps Minifactory vendor-neutral: it launches a command and knows nothing of its output format.

The human asked for this on 2026-11-30 and delegated the writing and acceptance of the decision to the supervising agent ("je suis d'accord enregistre et valide les décisions").

## Choice

- `run` copies every byte the agent writes on stdout and stderr to a log file of its session, as it comes, and still writes it to its own stdout and stderr as today. One file per session, stdout and stderr interleaved in arrival order.
- The log is local to the machine: `<git common dir>/minifactory/sessions/<SES-ID>.log`. It is never in a working tree, never committed and never pushed: what an agent prints may hold anything, a secret included, and it can be large. `sync` sends nothing of it.
- Minifactory does not read the log's format. Whatever the agent writes is kept as it is. A vendor that writes progress as it goes gives a live log; for Claude Code, that is `--output-format stream-json --verbose`, one JSON object per line, which the guide shows as an option of `agent.toml` with the trade-off: `orchestrate` then prints JSON instead of the final text.
- `minifactory logs <SES-ID|MIS-ID>` prints the last lines of a session's log; a mission stands for its latest session. `-n <N>` sets how many lines, 10 by default. `-f` keeps printing what is appended until the session ends. It is a read command (DEC-0035), so an agent may run it.
- `view` shows the last lines of the log of each running session in that session's detail.
- A log is never removed by a command of this decision. Removing logs is left to a later decision once their size on a real project is known.

## Consequences

- A human sees what an agent does without knowing where its vendor keeps transcripts.
- A session launched before this lands has no log; `logs` says so and names `board`.
- The guide documents the live option per vendor; a vendor whose CLI prints only at the end gives a log that fills at the end.
- Implementation is a dedicated mission.
