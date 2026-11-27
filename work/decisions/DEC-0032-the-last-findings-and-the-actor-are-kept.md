+++
id = "DEC-0032"
title = "The findings of the verdict that sends a mission to problem are kept in its event, and every store commit names its actor in a trailer"
status = "accepted"
kind = "architecture"
+++

## Context

After the last round of fix (`MAX_FIX_ROUNDS`, 3), a `not valid` verdict opens no round: the mission goes to problem. `Board::declare` (`crates/minifactory-model/src/flow.rs`) then drops the reviewer's findings, since only a round turns them into fix items. The human who must decide what becomes of the mission cannot read, in the store, why it was refused (NB-0039).

The store's commits are all signed `minifactory <minifactory@localhost>` (`signature`, `crates/minifactory-store/src/write.rs`). Who acted is not recorded anywhere, while DEC-0010 says the log distinguishes `human` and `agent:<role>`. MIS-0044 (draft) adds a `Saved-by: <role>` line to a drive save commit for NB-0091:
- the role is written as `Role::as_str` prints it;
- the line is in the commit message's last paragraph, next to `Nonce:`;
- it is read back from that last paragraph only, so a save message cannot forge it.

The supervising agent recommended keeping both. The human approved that recommendation on 2026-11-27 and delegated the writing of this decision. It is accepted on that delegation.

## Choice

**The last findings.** There is no separate problem event: the `not valid` verdict that sends the mission to problem is the event of that transition. That verdict keeps the reviewer's findings, each its title and its body, in the order given. They get no identifier and create no fix item. The other verdicts hold no findings: theirs are the fix items of the round they open (DEC-0031).

**The actor.** Every commit the store writes under `refs/minifactory/` names the actor of the command that wrote it, in the format of MIS-0044's `Saved-by:` line:
- a line `Written-by: <role>`, with `human`, `author`, `coder`, `reviewer` or `fixer` as `Role::as_str` prints them;
- in the last paragraph of the message, next to `Nonce:`;
- read back from that last paragraph only, `None` when absent or not a role.

A drive save commit keeps `Saved-by:` as its actor line and carries no second one. The store's write functions take the actor from their caller; the CLI passes the actor it derives (DEC-0010, DEC-0012). Records that `run` writes for its session are the human's, since `run` is a human gate; its drive saves are the session's role, as MIS-0044 records them.

## Consequences

- The human sees why a mission in problem was refused, from the store, on any clone.
- Every event can be traced to `human` or to an agent role. It is a record, not a protection: an agent that writes refs with git directly can write any line (DEC-0006, DEC-0010).
- Commits written before have no actor line and read back as unknown. No migration.
- The commit's git author stays `minifactory`. The actor is in the message, so it reads the same on every clone whatever git's configuration.
- One mission implements both parts, after MIS-0044, whose `Saved-by:` format it follows. NB-0039 is settled by it.
