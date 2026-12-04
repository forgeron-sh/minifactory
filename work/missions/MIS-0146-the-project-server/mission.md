+++
id = "MIS-0146"
title = "Server: one Cloudflare deployment per project, its Durable Object judging every write with the model in wasm, tokens, GraphQL, and the deploy button"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0100", "DEC-0009", "DEC-0010"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0100-the-factory-state-lives-on-a-server-one-cloudflare-deployment-per-project.md",
  "work/decisions/DEC-0009-one-ref-per-entity.md",
  "docs/research/21-git-refs-limits-and-a-factory-server.md",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/src/group.rs",
]
touches = [
  "server/**",
  "crates/minifactory-wasm/**",
  "Cargo.toml",
  "Cargo.lock",
  ".github/workflows/ci.yml",
  "README.md",
]
drives = []
+++

## Objective

Today the factory's state exists only as git refs written by `minifactory-store`. After this mission a self-contained `server/` folder deploys, with one click or with `wrangler deploy`, a Worker and one Durable Object with SQLite that is a project's authority, and an R2 bucket. The Durable Object keeps every entity of the thirteen `Stored` types as events and a snapshot, allocates sequential identifiers in the transaction that creates, and refuses any write that `minifactory-model` refuses, by running the model compiled to wasm through a new crate, `minifactory-wasm`. Callers hold a human or a runner token; only a human token writes a record whose actor is `human` (DEC-0010). A GraphQL endpoint exposes reads and writes. Nothing in the CLI changes yet: MIS-0147 makes it a client.

## Scope

**Out of scope.**
- The CLI as a client, `project add`, `login`: MIS-0147.
- Import and export of git-refs projects: MIS-0148.
- WebSocket sync, `syncId` deltas to clients, the cache: MIS-0149. This mission numbers every accepted write with a `sync_id` so MIS-0149 only adds the transport.
- Jobs, leases, job tokens, the flow on the server, GitHub webhooks: MIS-0151. The token table has a `kind` that MIS-0151 extends with `job`.
- A typed GraphQL schema per entity kind: entities travel as the model's own JSON, so a kind added to the model later needs no server change.
- The remote MCP endpoint: MIS-0153.

**Accepted risks.**
- The owner token is the deploy secret `MINIFACTORY_OWNER_TOKEN`, set by the person who deploys. Whoever holds it can mint tokens: accepted, it is the project's root, kept as a Worker secret and never in the repository.
- Drives and logs are stored in R2 by this mission's API, but no client sends them until MIS-0147: tested through the API only.

**Review focus.**
- A runner token writing a record whose actor is `human`, directly or inside a group: milestone 3.
- Two concurrent creations of the same kind getting the same number: milestone 2.
- A group of writes where one is refused leaving the others written: milestone 2.
- A record the model refuses accepted because the wasm call failed open: milestone 1.

## Milestones

1. **The model in wasm, tests first.** A crate `minifactory-wasm` (wasm-bindgen, no I/O, depends only on `minifactory-model` and serde) exports, for each of the thirteen `Stored` kinds, the operations the store relies on: create a snapshot from a definition, apply one record to a snapshot (`Snapshot::apply` and `validate`), say whether a record may be written alone (`written_alone`), and apply a group the way `Board::apply` does. Every function takes and returns the JSON the store writes today in `event.json` and `state.json`, and returns the model's refusal text on refusal. Rust tests compare its results with direct model calls on the store's existing fixtures.
2. **The Durable Object, tests first.** `server/` in TypeScript with strict mode, tested with vitest and `@cloudflare/vitest-pool-workers` under the Workers runtime. One Durable Object class per project holds: events (sync id, kind, id, sequence in the entity, record, actor, token id, time), the latest snapshot per entity, one counter per kind. Writes are: create (allocates the next number of the kind, in the same transaction), append (with the expected sequence of the entity, refused if it moved), group (several appends and creations, all or none, judged like `Board::apply`), and allocate. Each accepted write gets the next `sync_id` of the project. Drives' files and session logs go to R2 under `drives/<DRV-ID>/<save>/` and `logs/<SES-ID>.log`, with the caps of DEC-0018 checked before writing.
3. **Tokens and the gate rule.** A tokens table: id, kind (`human` or `runner`), name, hash of the secret, created by, revoked. The owner token from the deploy secret mints and revokes tokens. Every request carries a bearer token; an unknown or revoked one is refused with 401. A record whose actor is `human`, alone or in a group, is accepted only with a human token, and the event keeps the token id.
4. **GraphQL, deploy and CI, end to end.** A GraphQL endpoint (graphql-yoga) with queries `entity(kind, id)`, `entities(kind)`, `history(kind, id)`, `syncId`, and mutations `create`, `append`, `group`, `allocate`, `mintToken`, `revokeToken`, plus HTTP routes to upload and read drive files and logs. `wrangler.jsonc` declares the Durable Object, its SQLite migration and the R2 bucket with default names, so the Deploy to Cloudflare button provisions them. `README.md` gains the button. CI gains one step that runs `npm ci` and the server's tests when `server/` or `crates/minifactory-wasm/` changed, and builds the wasm before them.

## Checklist

- [ ] For each of the thirteen kinds, `minifactory-wasm` creates and applies records with results equal to the model's, and returns the model's refusal for a record the model refuses, shown by Rust tests over at least one valid and one refused record per kind.
- [ ] Two creations of the same kind sent at once get two consecutive numbers and neither is lost, shown by a server test that sends 50 creations concurrently and reads numbers 1 to 50.
- [ ] An append whose expected sequence is not the entity's current one is refused with the current sequence in the message, and nothing is written, shown by a server test.
- [ ] A group where one write is refused by the model writes none of its writes and no `sync_id` is used, shown by a server test that reads the entities and `syncId` before and after.
- [ ] A record the model refuses is refused with the model's text, and a failure of the wasm call itself is refused too (never accepted), shown by server tests, the second with a wasm export forced to throw.
- [ ] With a runner token, a record whose actor is `human` is refused with 403, alone and inside a group; with a human token it is accepted and the event keeps that token's id, shown by server tests.
- [ ] A request with no token, an unknown token or a revoked token is refused with 401, shown by server tests; the owner token mints a human and a runner token and revokes one.
- [ ] A drive save above its caps (DEC-0018 defaults: 10 MB and 1,000 files; notebook: 50 MB and 10,000 files) is refused with the cap in the message and nothing is written to R2, shown by a server test.
- [ ] `syncId` grows by exactly one per accepted write and does not move on a refused one, shown by a server test.
- [ ] `wrangler deploy --dry-run` succeeds from `server/` with the committed config, shown by the command's output in the report; `README.md` holds a Deploy to Cloudflare button pointing at this repository's `server/` folder.
- [ ] CI runs the server's tests when `server/` or `crates/minifactory-wasm/` changes and skips them otherwise, shown by the workflow's scope step and one run of each case in the report.
- [ ] The repository checks pass, the code rules of `CLAUDE.md` hold for the Rust crate, and the TypeScript compiles with `strict` and no `any` outside test fixtures.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Why `stored.rs`, `write.rs` and `group.rs`: they say what the store checks before it writes (`refused_by_append`, `written_alone`, `Board::apply` for groups). The server must refuse exactly what they refuse; the wasm crate exposes those checks, it does not re-implement them.
- Author's choices: TypeScript for the Worker, because workers-rs documents neither WebSocket hibernation nor R2 and its RPC is experimental (research 21, section 5); the rules stay in Rust and reach the server only through `minifactory-wasm`. Entities travel as the model's JSON rather than a typed schema, so the server never duplicates a type. One Durable Object per project, named by a fixed id (`project`), since a deployment is one project (DEC-0100).
- Dependencies: graphql-yoga (MIT), wrangler and vitest-pool-workers (MIT or Apache-2.0), wasm-bindgen (MIT or Apache-2.0). Give each its reason in the report. No GPL, AGPL or LGPL.
- `server/` is self-contained: its own `package.json` and lockfile, no import from outside it except the built wasm, which the build copies in. The deploy button fails on a folder that depends on the rest of a monorepo.
- Tests made false: none. This mission adds a crate and a folder and changes no existing behaviour. Searches run: `git grep -n "minifactory-wasm"` (0 hits), `git grep -n "server/"` in `crates/` (0 hits).
- Stop condition: if one of the thirteen kinds cannot be applied without I/O from the store (a check that reads git), stop and name it in the report.
