+++
id = "DEC-0109"
title = "The server is the only place the factory's state lives: the CLI is its client and nothing else, the git-refs store is removed instead of kept behind a trait, no git-refs project is imported, export is JSONL and files, and until the first release a model change may reset a project instead of migrating it"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0104 moves the factory's state to `minifactory-server` and keeps the git-refs store "behind a trait, to import an existing project and to export one". MIS-0147 was cut from that sentence: a `Store` trait with two implementations, the git one unchanged, and every command able to run on either.

On 2026-12-05 the human asked for the shortest path to the model of DEC-0063 to DEC-0092 on the server, with everything on the server: entities, drives, logs, sessions, events, the queue, "absolutely everything". They delegated this decision and its acceptance to Claude for that purpose, in the project thread of that day.

Keeping both stores costs, on that path:

- Every mission of the first plan (MIS-0126 to MIS-0145) adds entities, writes and drives. With two stores each one writes its storage twice, and tests it twice, for a store that no project will use once the server runs.
- Import must map every past form of the refs (notes, initiatives of DEC-0048, lanes) to the model of the day, which keeps old code alive in every mission that retires a kind.
- The git-refs store carries DEC-0020's push of every drive save, DEC-0034's lock, the counter refs and `sync`, `fetch` and `push`: code that only exists because git was the authority.

What it would buy: projects already kept in git refs. This repository does not run on Minifactory (DEC-0001), and no other project was named by the human as one to keep.

## Choice

**One store.** The factory's state, every entity with its events, every drive and its saves, every session log and heartbeat, the queue and the warehouse, lives on a project of a `minifactory-server` (DEC-0104, DEC-0106). Nothing of it is written to a git ref, to the code repository or to a local file that another machine reads, except the client's cache and its spool (DEC-0105, DEC-0106), which only mirror the server.

**The CLI is a client.**

- Every command that reads or writes state speaks `minifactory-protocol` to the project's server. There is no store trait with a second implementation; the client is the only one. Tests run the CLI against a server started in the test process.
- What touches the code (worktrees, branches, the base, a commit subject read by `check mission`) stays git, in the code paths DEC-0107 keeps.
- A drive is fetched into a local directory for a session and each save is sent to the server; no drive content is kept in a ref or in the code repository.
- A human working alone runs the same server on a loopback address (DEC-0104). There is no serverless mode.

**The git-refs store is removed.** The mission that makes the CLI a client (MIS-0147) deletes the state code of `minifactory-store`: refs layout, counter refs, the lock, logs and drives in refs, transport, `sync`, `fetch`, `push`. The crate keeps only what works on the code, until a mission renames it.

**No import, export stays.** No command imports a git-refs project. `minifactory project export` writes one JSONL of every event in `syncId` order and the drive files and logs as files, and `project import` reads that export back into an empty project, so no project is locked in to one server. The git bundle of DEC-0104's export is dropped: there are no refs to bundle.

**Until the first release, a model change may reset a project.** Before the human cuts release 1 (DEC-0077), a server's projects are for trying the factory, not for keeping. A mission that changes or removes a kind of entity (notes into tickets, initiatives into deliveries, traps into pitfalls) changes the model and the server's tables and writes no migration of stored rows; the server refuses to open a project whose schema version is older than its own, and names `project export` and `project create`. From release 1 on, every schema change carries its migration.

**What this amends.**

- DEC-0104, on what the git-refs store is kept for and on the git bundle in export. Everything else of DEC-0104 stands.
- DEC-0105, where it says the CLI speaks the protocol "through the store's remote implementation": the CLI speaks it through its client, the only one.
- DEC-0108, on migrations: the numbered SQL files still create and change the tables, but before release 1 they do not carry stored rows from one shape of an entity to another.
- What was left of DEC-0006, DEC-0009, DEC-0020 and DEC-0034 for git-refs projects, and DEC-0010's residual risk on them: there are no git-refs projects any more.

## Consequences

- Each mission of the first plan writes its entities once, through the protocol, and the server stores any model kind without new storage code beyond its variant (DEC-0105). Those missions touch `minifactory-server` and `minifactory-protocol` where they used to touch `minifactory-store`.
- The first plan's data migrations (notes, initiatives, traps, research and watch notes) shrink to model changes, since no stored project must survive them.
- About 6,000 lines of `minifactory-store` go, with DEC-0020's push, DEC-0034's lock for state and the counter refs. MIS-0147 runs alone, since it touches every command.
- Without a reachable server, a command reads its cache and queues its writes once MIS-0149 lands; before that, it fails with the URL and the cause on one line. Accepted for the few days between the two missions, since no project relies on the factory yet.
- A project kept in git refs today cannot be carried over. If one turns up, a small import mission reads its refs into an export file; nothing here closes that.
- Until release 1, trying the factory on a project may mean starting it again after a model change. From release 1, data is kept.
- DEC-0010's residual risk on git-refs projects (an agent passing a gate by removing its role marker) disappears with them: every session launched by a runner holds a job token.
