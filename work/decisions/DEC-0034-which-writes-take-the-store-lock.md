+++
id = "DEC-0034"
title = "The store lock is taken by writes of several refs and by sends to the authority; one append takes none"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0104", "DEC-0109"]
kind = "architecture"
+++

## Context

The store has one lock per repository (`crates/minifactory-store/src/lock.rs`). The files backend renames one ref after another, so a reader that takes no lock, `git push` included, can see half of a group. The lock keeps a send from reading a group in the middle of its renames.

`lock.rs` already holds a rule: every write of several refs and every send to the authority takes the lock. No decision says so. Today:
- `write_group`, `create_mission_with_drive`, `save_drive`, `clean_drive`, `fetch`, `exchange` and the start of `push` take it;
- `Store::append` writes one record on one ref by compare-and-swap, without it;
- the commands that read, decide and write hold a `Writer`, the lock, for the whole series.

DEC-0020 makes `run` write the session's heartbeats and end while it watches and saves drives and pushes them. MIS-0027 moved `run`'s pushes to a thread and its records to `Store::append` with no lock, so a push in flight never delays the timeout or a signal (NB-0083). `run` is now the only command that writes a record outside a `Writer`. A later rule that every write takes the lock would undo that fix without a test failing (NB-0104).

The supervising agent recommended making the rule of `lock.rs` a decision. The human approved that recommendation on 2026-11-27 and delegated the writing of this decision. It is accepted on that delegation.

## Choice

**What takes the lock.**
- A write of several refs: a group of a mission's flow, a mission with its drive, a drive save (its content ref and its record), a clean, a fetch.
- A series that reads, decides and writes, such as an allocation and the creation it numbers. The command holds one `Writer` throughout.
- A send to the authority: `push` (while it reads the values it sends, and while it deletes cleaned content), `sync` and the clean of a drive.

**What does not.** `Store::append` of one record takes no lock: the compare-and-swap of its one ref is enough, and a send never sees half of it. A command may still append under a `Writer` it holds for a series.

**`run`.** (The end of a session is now written with its log under the lock: DEC-0044 replaces the line below for the end.)
- The records of `run`'s session (the heartbeats, the lost sessions and the end) are written with `Store::append`, never under the lock, so a push or a save in progress never holds them up.
- Its drive saves take the lock, as every save does.
- Its pushes run in their own thread (DEC-0020, MIS-0027).

## Consequences

- The lock is held only as long as a write of several refs or a send needs it. A heartbeat is never late because another writer holds it.
- A record written by `append` alone can be sent alone. That is the record itself, never half of anything.
- A later change that makes one append take the lock contradicts this decision, and needs a new one.
- NB-0104 is settled by a test, in a later mission, that `run` writes its heartbeats while another process holds the lock. Until then the rule rests on this decision and on the comment in `lock.rs`.
