+++
id = "MIS-0146"
title = "Server: the minifactory-server binary, one writer and one SQLite database per project judging every write with the model, tokens and the gate rule, files on disk, and the protocol crate"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0104", "DEC-0105", "DEC-0108", "DEC-0009", "DEC-0010", "DEC-0018"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0105-one-protocol-crate-one-websocket-and-the-sync-engine.md",
  "work/decisions/DEC-0108-the-server-stack-axum-rusqlite-websocket-no-graphql-no-orm.md",
  "work/decisions/DEC-0009-one-ref-per-entity.md",
  "docs/research/21-git-refs-limits-and-a-factory-server.md",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/src/group.rs",
]
touches = [
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/store/actor.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

Today the factory's state exists only as git refs written by `minifactory-store`. After this mission a new binary, `minifactory-server`, holds the state of any number of projects (DEC-0104): `minifactory-server init <dir>` creates a data directory and prints the owner token once, `project create <slug>` adds a project, and `serve` answers on HTTP. Each project has one SQLite database and one writer thread; every write is judged by `minifactory-model` natively, in the same way the git store judges it, gets the next `syncId`, and allocates sequential identifiers in its own transaction. Drive files and logs are files under the project's directory. Callers hold owner, human or runner tokens, and only a human token writes a record whose actor is `human`. The contract lives in a new crate, `minifactory-protocol`. Nothing in the CLI changes yet: MIS-0147 makes it a client.

## Scope

**Out of scope.**
- The CLI as a client, `project add`, `login`: MIS-0147.
- Import, export, backup, release packaging: MIS-0148.
- The WebSocket and the sync messages: MIS-0149. This mission numbers every accepted write with a `syncId` so MIS-0149 only adds the transport.
- Jobs, leases, job tokens, the flow on the server, GitHub: MIS-0151. The token table has a `kind` that MIS-0151 extends with `job`.
- The MCP endpoint: MIS-0153. The warehouse: MIS-0154.

**Accepted risks.**
- The owner token is printed once by `init` and only its hash is kept. Lost, it is replaced by `minifactory-server owner reset`, which needs access to the data directory: accepted, whoever holds the data directory holds the projects.
- Drives and logs are reachable through the HTTP API only until MIS-0147 gives the CLI a client.

**Review focus.**
- A runner token writing a record whose actor is `human`, alone or inside a group: milestone 3.
- Two concurrent creations of the same kind getting the same number: milestone 2.
- A group where one write is refused leaving the others written, or using a `syncId`: milestone 2.
- A write reaching SQLite outside the project's writer thread: milestone 2.
- Plain HTTP served on a non-loopback address: milestone 4.

## Milestones

1. **The protocol crate and the judge, tests first.** `minifactory-protocol` (serde, no I/O, depends on `minifactory-model`) defines the protocol version, the commands (`create`, `append`, `group`, `allocate`, `mint_token`, `revoke_token`, `create_project`), the queries (`entity`, `entities`, `history`, `sync_id`), their answers, and one refusal type that carries the model's message, the moved sequence, or an authorisation failure. In `minifactory-server`, a judge applies a command to the current snapshots with the model: the checks the store runs before writing (`refused_by_append`, `written_alone`, `Board::apply` for groups) are called, not re-implemented. Tests compare the judge's results with the git store's on the store's existing fixtures, for each `Stored` kind.
2. **One writer per project, tests first.** Each project directory holds `state.sqlite` (WAL, `synchronous = FULL`, DEC-0108): events (sync id, kind, id, sequence in the entity, record, actor, token id, time), the latest snapshot per entity, one counter per kind, the last `syncId`. One OS thread per project owns the only write connection and receives commands on a bounded channel, each answered on a oneshot; async handlers never touch SQLite. Reads use a small pool of read-only connections through `spawn_blocking`. SQL is written by hand with `prepare_cached`, no ORM; migrations are numbered SQL files tracked with `PRAGMA user_version` (DEC-0108). A create allocates the next number of its kind in its transaction; an append carries the expected sequence and is refused if it moved; a group is all or none. Each accepted command takes the next `syncId`. Drive files and logs are written under `blobs/drives/<DRV-ID>/<save>/` and `blobs/logs/<SES-ID>.log` behind a `Blobs` trait, with DEC-0018's caps checked before anything is written.
3. **Tokens and the gate rule.** A server-level `server.sqlite` holds projects and tokens: id, kind (`owner`, `human`, `runner`), name, projects, hash, created by, revoked. Tokens are 32 random bytes; only a SHA-256 is kept. Every request carries a bearer token; unknown or revoked is refused with 401, a project outside the token's projects with 403. A record whose actor is `human`, alone or in a group, needs a human or owner token, and the event keeps the token's id.
4. **HTTP, the binary and CI, end to end.** axum serves, under `/p/<slug>/`, one JSON route per command and query, and routes to upload and read drive files and logs; `/health` answers without a token. `minifactory-server` has `init`, `project create`, `token mint`, `token revoke`, `owner reset` and `serve`. `serve` reads `server.toml` from the data directory (`listen`, optional `tls.cert` and `tls.key`) and refuses to listen in plain HTTP on any address that is not loopback, naming the address. A test starts the server in-process on a temporary directory and drives each route over HTTP. CI's scope step gains `protocol` and `server` and runs their tests when they or `minifactory-model` change.

## Checklist

- [ ] For each `Stored` kind, the server's judge accepts what the git store accepts and refuses what it refuses with the same message, shown by tests over at least one valid and one refused record per kind.
- [ ] Fifty creations of the same kind sent at once get the numbers 1 to 50, none lost and none repeated, shown by a server test.
- [ ] An append whose expected sequence is not the entity's current one is refused with the current sequence in the message, and nothing is written, shown by a server test.
- [ ] A group where one write is refused writes none of its writes and does not move `syncId`, shown by a server test reading the entities and `syncId` before and after.
- [ ] `syncId` grows by exactly one per accepted command and does not move on a refused one, shown by a server test.
- [ ] With a runner token, a record whose actor is `human` is refused with 403, alone and inside a group; with a human token it is accepted and the event keeps that token's id, shown by server tests.
- [ ] A request with no token, an unknown token or a revoked token gets 401; a token used on a project it was not minted for gets 403, shown by server tests.
- [ ] A drive save above its cap (10 MB and 1,000 files by default; notebook 50 MB and 10,000 files) is refused with the cap in the message and no file is written, shown by a server test.
- [ ] `serve` with `listen = "0.0.0.0:8080"` and no TLS refuses to start with one line naming the address; with `127.0.0.1:8080` it starts, shown by tests of the configuration.
- [ ] `init` on a non-empty directory writes nothing and says so; `init` prints a token that `/p/<slug>/sync_id` accepts after `project create`, shown by binary tests.
- [ ] `minifactory-protocol` and the server's judge do no I/O beyond the writer, the blobs and the HTTP layer, shown by the crate's dependencies listed in the report.
- [ ] CI runs the new crates' tests when they or the model change and skips them otherwise, shown by the scope step.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time of 1,000 sequential appends and of 1,000 appends from 16 concurrent clients on the CI machine.

## Notes for the coder

- Why `stored.rs`, `write.rs` and `group.rs`: they say what the store checks before it writes. The server must refuse exactly what they refuse; if a check lives in the store rather than the model, move it to the model (it does no I/O) and have both call it, rather than copying it. That move is inside this mission only if the check is pure; otherwise stop and name it.
- Author's choices: tokio and axum (MIT) for the server, rusqlite with its bundled SQLite (MIT; SQLite is public domain) for the authority, sha2 and getrandom, already in the tree, for tokens, axum-server with rustls (MIT or Apache-2.0) for TLS. Give each dependency its reason in `Cargo.toml` and check it with `cargo deny`. One writer thread per project rather than a pool with locks, because it is the guarantee DEC-0104 states and makes the order of `syncId` obvious; a thread rather than a tokio task because rusqlite blocks (DEC-0108).
- Entities travel as the model's own serde types: a kind added to the model later needs no protocol change beyond its variant.
- Tests made false: none. This mission adds two crates and changes no existing behaviour. Searches run: `git grep -n "minifactory-server\|minifactory-protocol"` (0 hits).
- Refreshed against main on 2026-12-05: `Stored` and `Record` are pure and the server must call them, not copy them, so they move from `minifactory-store/src/stored.rs` to `minifactory-model/src/stored.rs`, the store re-exporting them unchanged; `Change` and `Group` gain serde so a group travels as the model's own type. Those files are in the touches for that move only. The model now refuses a human-only record from any other actor, so two store tests that wrote such records as an agent are corrected in `crates/minifactory-store/tests/store/actor.rs` (added to the touches with Ely's approval on 2026-12-05).
- Stop condition: if one `Stored` kind cannot be judged without reading git (a check that opens a repository), stop and name it in the report.
