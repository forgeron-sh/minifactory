+++
id = "DEC-0104"
title = "The factory's state lives on a self-hosted Rust server, `minifactory-server`: one binary, several projects, one SQLite database per project that is its authority, files on its own disk; the code stays on GitHub; humans, runners and jobs hold different tokens, and the server enforces the gates"
status = "accepted"
kind = "architecture"
supersedes = ["DEC-0100"]
amended_by = ["DEC-0108", "DEC-0109"]
+++

## Context

DEC-0100 moved the factory's state off git refs, for the reasons `docs/research/21-git-refs-limits-and-a-factory-server.md` measured: the authority, not local git, stops a multiplayer factory (every push carries every ref, about 6 pushes a minute per repository, a counter by compare-and-swap collapses with 16 writers, and git cannot refuse a write or push a change to an open view). Those reasons stand.

DEC-0100 placed that authority on Cloudflare: a Worker in TypeScript, one Durable Object per project, R2 for files, and the model compiled to wasm so the rules stay in Rust. On 2026-12-05 the human set another direction:

- A real server, not serverless: one Rust binary, self-hosted on a VPS or anywhere else.
- Long-lived WebSocket connections, in full Rust, with the contracts and the code shared between the server and its clients.
- DuckDB is simpler to run behind one server process (DEC-0106).
- Clients of that server: the CLI, an MCP endpoint, later a website, and the runners.
- Minifactory grows into the Factory rather than living beside it (DEC-0107).

What a server written in TypeScript cost under DEC-0100, and what this removes: a wasm bindings crate for every rule the server applies, a second language and its toolchain (npm, wrangler, vitest) in CI, contracts written twice, and tests that need `wrangler dev`.

## Choice

**One binary, several projects.**

- The server is a crate of this workspace, `minifactory-server`, built as its own binary. The CLI stays synchronous and light; the server is asynchronous (tokio, axum).
- One server holds any number of projects. Each project is one directory under the server's data directory: its SQLite database, its files, its warehouse (DEC-0106). Backing up, moving or deleting a project is a matter of one directory.
- A project's identity is its URL: `https://<host>/p/<slug>`. The project records the GitHub repository of its code.
- `minifactory-server init <data-dir>` creates the data directory and prints the owner token once. `minifactory-server serve` runs it. `minifactory-server project create <slug>` adds a project.

**One writer per project.**

- Each project is owned by one task of the server, which holds its only write connection. Every write of the project goes through it, in order, in one SQLite transaction (WAL mode). This is the Durable Object's guarantee of DEC-0100, kept without the platform.
- Reads use their own connections and never wait for writes.

**What the server holds.**

- Every entity the store holds today, with its events and its snapshot: missions, milestones, fixes, decisions, tickets, sessions, initiatives, deliveries, the Product, the Architecture, research, pitches, releases, Settings.
- Events stay append-only and a snapshot is still derived from its events, as DEC-0009 says. Only the medium changes: rows instead of commits.
- Identifiers stay global and sequential per type (`MIS-0001`). The project's writer allocates them in the transaction that creates, so no number is contended or reused. The counter refs go.
- Drives and session logs are files on the server's disk, under the project's directory, one file per saved file, behind a `Blobs` interface so that an object store can replace the disk later. A drive keeps its caps (DEC-0018) and its saves. Nothing large goes in the database.

**The rules run natively.** The server depends on `minifactory-model` and judges every write with it before writing, exactly as the git store does today. A write the model refuses is refused with the model's message. The model stays the only place a rule is written, and no binding layer stands between the rule and the server.

**What stays on GitHub.** The code, branches, pull requests, Actions checks and merges (DEC-0064). The server receives GitHub's webhooks for check runs and pull requests. Nothing of the factory is written to the code repository except what DEC-0006 already puts in the tree.

**Identity.**

| Token | Held by | May pass a human gate | Scope |
| --- | --- | --- | --- |
| owner | whoever ran `init` | yes | the server: creates projects, mints and revokes tokens |
| human | a person, after `minifactory login` | yes, actor `human` (DEC-0010) | the projects it was minted for |
| runner | a machine's runner process (DEC-0103) | never | claims and returns jobs |
| job | one session a runner launched | never | the entities of that one job |

- Tokens are random secrets; the server keeps only their hash, and every event keeps the id of the token that wrote it.
- A session started by a runner holds only a job token, so it cannot pass a gate even if it removes its role marker. DEC-0035's check of the role marker becomes a second line, not the guarantee.

**Running it.**

- The binary is static (musl) and is published with each release, with a container image and an example systemd unit.
- TLS: the server serves HTTPS itself from a certificate and key given in its configuration, or plain HTTP on a loopback address behind a reverse proxy. It refuses to serve plain HTTP on any other address, since tokens travel in every request.
- Backups: `minifactory-server backup <dir>` copies every project while the server runs (SQLite's online backup, then the files). Restoring is copying a project's directory back. Export (below) is the format that outlives the server.
- Solo: the same binary runs on the human's own machine on a loopback address. A project then has the same behaviour with one human as with ten.

**The CLI and the projects.**

- `minifactory project add <url>` records a project in the user's configuration directory (DEC-0013); `minifactory login <url>` gets a human token and keeps it in the system's credential store.
- `minifactory overview` (DEC-0030) lists projects by URL.
- The store becomes a trait in the CLI. The git-refs implementation is kept to import an existing project and to export one: `minifactory project export` writes a git bundle and a JSONL file of every event, so no project is locked in, to this server or to any other.

**What this replaces and amends.**

- It supersedes DEC-0100. It keeps what DEC-0100 decided about what the server holds, the tokens, the CLI's commands and export, and replaces the platform.
- It amends what DEC-0100 amended, in the same way: DEC-0006 (state no longer in refs), DEC-0009 (one entity is a row set, counters are transactions), DEC-0016, DEC-0020, DEC-0039 and DEC-0044 (sessions, heartbeats, drive saves and logs go to the server), DEC-0034 (the project's writer replaces the store lock for shared state), DEC-0030 (the overview lists URLs).
- It amends DEC-0102: the GitHub App's key is a secret in the server's configuration, not a Worker secret, and the queue is a table in the project's database.
- It amends DEC-0103: a project in `machine.toml` is a URL of this server; a `container` pool starts any container or VM the machine can reach, with no provider named.

## Consequences

- One language from the rule to the wire. A change to a contract that the server or the CLI does not follow fails to compile (DEC-0105).
- The server's tests run in `cargo test`, with the server started in the test process on a temporary directory. CI keeps one toolchain and DEC-0099's one job.
- Capacity, from published figures and the research's measures: SQLite in WAL mode commits thousands of small transactions a second on an SSD, against an estimated 10 to 20 a second at peak for 40 agents. A small VPS (2 vCPU, 4 GB) holds several projects of that size.
- Cost: a VPS of that size is about 4 to 5 EUR a month before tax, about what the Workers Paid plan cost under DEC-0100.
- What is lost against Cloudflare: zero operations. Someone runs the server: its updates, its certificate, its supervision, and above all its backups. A disk lost without a backup is a factory's state lost. The backup command and export are therefore part of the first missions, not a later polish.
- Availability is that of one machine. A runner that loses the server keeps its session and its branch, and its lease expires (DEC-0102); the human's CLI keeps its cache (DEC-0105).
- Latency does not change in kind: a Durable Object also lives in one place.
- Lock-in is gone: the binary, its data directory and export are the whole of it.
- Working without a network remains a cache with queued writes (DEC-0105).
- This repository keeps its plain files (DEC-0001).
- Open for later decisions: an object store for drives and logs when one disk is not enough; replicas or failover; a project spread over several servers. Nothing here closes them.
