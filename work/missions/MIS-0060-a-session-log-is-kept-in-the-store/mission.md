+++
id = "MIS-0060"
title = "When a session ends, its log is kept under refs/minifactory/logs/ and shared"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0038", "DEC-0039", "DEC-0032"]
context = ["CLAUDE.md", "work/decisions/DEC-0038-a-session-leaves-a-log-the-human-can-follow.md", "work/decisions/DEC-0039-a-session-log-is-kept-in-the-store-and-shared.md", "crates/minifactory-store/src/layout.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/logs.rs"]
touches = []
drives = []
+++

## Objective

Build DEC-0039 on top of MIS-0059. Draft: the touches and milestones are written once MIS-0059 is merged, since they depend on where it put the log and `logs`.

## Milestones

1. At the end of a session, `run` stores the log file as one blob in a commit on `refs/minifactory/logs/<SES-ID>`, under the store's lock, with the actor line of DEC-0032; no file, no ref.
2. The end-of-session push and `sync` send these refs; `sync` fetches them.
3. `logs` falls back on the ref when the local file is missing; `-f` on such a session prints and exits.
4. The guide says a log reaches the authority.
