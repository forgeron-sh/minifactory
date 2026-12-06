+++
id = "DEC-0117"
title = "Drives sync like a cloud folder: loaded at start, watched, merged by the server; a conflict is reported to the agent and `minifactory finish` refuses while something is unsynced"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0020 saved a drive when the agent's writing stopped, and DEC-0004 had one writer at a time so nothing needed merging. With the server as the only store (DEC-0109) drives are blobs on the server, and agents do not want to load or save anything: the human asked on 2026-12-06 for a drive that is already there, that follows the files as OneDrive does, where the server merges as well as it can and tells the agent only when it cannot. The human delegated the acceptance of decisions in this thread, so this decision is accepted by Claude in the human's name.

## Choice

**Loaded by default.** `start` (DEC-0115) puts every drive the role may read under `.minifactory/drives/<scope>-<name>/`, writable where the role may write, with no command to load it.

**Watched.** A watcher runs beside the session (the runner starts it; `minifactory drive watch` does it by hand). A change to a file is sent after a few seconds without a new change, as one batch; a file changed on the server arrives the same way. The watcher keeps a record of the version each file had when it was last in sync. A write is never a state change and never blocks: offline, changes wait and go when the server is back.

**Merged by the server.** The server holds each file with its version. A change names the version it started from. If the file is unchanged on the server, the change applies. If someone else changed it since: a text file is merged line by line from the common version when the two changes do not overlap; any other case (overlap, a binary file, a file deleted on one side and changed on the other) keeps both: the server's version stays under its name and the other becomes `name.conflict-<session>.<ext>` next to it, and the conflict is recorded with both versions. Nothing is lost and nothing waits for a human.

**The agent is told.** A conflict is written to `.minifactory/conflicts.md` of each session that holds the file, and the watcher prints one line to the session's log. A refused file (a secret, over the size cap of DEC-0018, a path outside the drive) is listed there with the reason.

**`minifactory finish`.** A session ends with `minifactory finish`. It flushes the watcher, then refuses, with each reason on one line, while: a drive file is not in sync or is in conflict, a milestone the session started is not at a state the role may leave it in, the branch is not pushed, or the report the role writes is missing. Under it the existing `milestone done`, `fix done` and `review` commands keep their own gates (the last `milestone done` already pushes the branch). A session whose `finish` is refused still lives; one that ends without calling it is ended by the runner with the same checks, and the job is not marked `done` while a refusal stands.

## Consequences

- The drive commands of DEC-0004 (`save`, `restore`) become rarely needed and stay for a human or a tool with no watcher.
- The server keeps the versions of a file long enough to find a common ancestor (the version cap of DEC-0018 applies), and the sync protocol gains file-level changes beside its entity changes.
- A cloud session (DEC-0113) with no local disk runs the watcher in its sandbox like any other.
- Amends DEC-0004 (one writer at a time, sync at boundaries) and DEC-0020 (saved when writing stops).
