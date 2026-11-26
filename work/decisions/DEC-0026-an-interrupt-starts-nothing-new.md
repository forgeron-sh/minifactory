+++
id = "DEC-0026"
title = "An interrupt starts nothing new; a step already writing finishes; only two places write refs/heads"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0021 says an interrupt stops the orchestrator the way `run` stops: it "stops the running session ... and leaves the queue as it was". The orchestrator now has steps other than sessions:
- the worktree;
- the merge, with its checks and the move of the base;
- the hold of a stopped mission.

Its reviews left three questions open:
- whether a merge under way finishes on an interrupt (NB-0120);
- whether a hold already decided is still written (NB-0128);
- which code may write `refs/heads/` (NB-0111).

On 2026-11-26 the human asked the supervising agent to take these decisions coherently. This decision is that answer.

## Choice

**One rule for every step of `orchestrate`, `merge` and `checks`.** After an interrupt (INT, TERM or HUP), no new step starts. A step is:
- launching a session;
- creating a worktree;
- starting a check;
- moving the base;
- writing a hold.

What runs when the interrupt comes is treated as follows:
- **A session or a check:** it receives the signal and ends as `run` ends it today.
- **The move of the base, or the write of a hold:** each is one store or git write. If it has started, it finishes. The run then ends as `interrupted`, and its output says what was written: "merged, then interrupted" or "held, then interrupted".
- **A merge before the move of the base:** it ends without moving the base, as a failed check does. The temporary worktree is kept, and the next command is `minifactory merge <MIS-ID>`.

**Signals reach the running process.** Each runs to its end or is stopped, but none is lost:
- a signal sent to the orchestrator alone reaches the session it runs;
- a signal that arrives between the last check and the spawn of a session is passed to the new session at once.

**Writers of `refs/heads/`.** The store's ref guard covers `refs/minifactory/`. Only two places of the store write `refs/heads/`:
- the creation of a mission's branch, in `worktree.rs`;
- the move of the base, in `merge.rs`.

The base moves with a compare-and-swap of the ref, with every hook off, as the store's other git commands run.

## Consequences

- NB-0120, NB-0128 and NB-0122 are settled by a signals mission. NB-0111 is settled by a refs mission. NB-0100, NB-0116 and the pid-only part of NB-0119 go with the signals mission.
- The window that stays is the in-process write of one record or one ref, which cannot be split.
- A later step type follows the same rule without a new decision.
