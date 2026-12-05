+++
id = "MIS-0147"
title = "Client: every CLI command reads and writes the factory's state on the project server through the protocol, project add and login, CLI tests against an in-process server, and the git-refs state code removed"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0109", "DEC-0104", "DEC-0105", "DEC-0108", "DEC-0013", "DEC-0030"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0105-one-protocol-crate-one-websocket-and-the-sync-engine.md",
  "work/decisions/DEC-0108-the-server-stack-axum-rusqlite-websocket-no-graphql-no-orm.md",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-store/**",
  "crates/minifactory-cli/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
  ".github/workflows/ci.yml",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Today every CLI command opens a `Store`, a git repository whose refs under `refs/minifactory/` are the factory's state, and the same type also works on the code: worktrees, branches, the base. After this mission the CLI is a client of the server of MIS-0146 and nothing else (DEC-0109): every read and write of state, drives and logs included, is a protocol call to the project's server with the caller's token. A repository becomes a project with `minifactory project add <url>`; `minifactory login <url>` keeps a human token in the system's credential store; an agent passes its token in `MINIFACTORY_TOKEN`. The CLI's tests run against a server started in the test process. The state code of `minifactory-store` (refs layout, counter refs, lock, logs and drives in refs, transport, `sync`, `fetch`, `push`) is deleted; what works on the code stays.

## Scope

**Out of scope.**
- Export, import of an export, backup: MIS-0148.
- The local cache, the queue of pending writes, live updates: MIS-0149. Here each command calls the server.
- Live drawing in the view and the overview: MIS-0150.
- The pull request flow and the merge: MIS-0127. The local merge path stays as it is, reading state from the server.
- Runners and job tokens: MIS-0151, MIS-0152.
- Any import of a git-refs project (DEC-0109).

**Accepted risks.**
- Without a network, every command fails with the URL and the cause on one line. Bounded: MIS-0149 adds the cache.
- One request per read, so a command that reads many entities is slower than on git until MIS-0149. Measured in the report.
- Tests that asserted refs, pushes or locks are removed with the code they tested. Each removal is listed in the report with the line of DEC-0109 that retires its behaviour.

**Review focus.**
- A command that still writes a ref under `refs/minifactory/`: milestone 3.
- A human's stored token used by an agent session that has `MINIFACTORY_TOKEN`: milestone 2.
- A refusal of the server (model refusal, moved sequence, 401, 403) reported as a crash instead of one line: milestone 2.
- A drive save that leaves files only on the machine: milestone 2.

## Milestones

1. **The client, tests first.** In `minifactory-cli`, a `client` module speaks the protocol of MIS-0146 over HTTP with a blocking client: entity reads (read, list, history, head, board), writes (create with allocation, append with expected sequence, group), the composite writes the CLI uses today (a mission with its drive, a session with its drive, a session's end with its log, an initiative's activation) as protocol commands added to `minifactory-protocol` and judged by the server, drives (save, read, history, size, changes, restore) and logs. Each refusal maps to one error carrying the server's message. A test harness starts `minifactory-server` in-process (dev-dependency) on a temporary directory, creates a project and mints tokens, so every CLI test can use it.
2. **Every command on the client.** `init::open` returns the client for the project's server and the code `Store` separately. Every command that reads or writes state goes through the client. `minifactory project add <url>` checks `/health` and the protocol version, records the server in the repository's git config (`minifactory.server`) and in `projects.toml`; `minifactory login <url>` reads a token on stdin, checks it and stores it with `keyring`; `MINIFACTORY_TOKEN` wins over the stored token. A drive used by a session is fetched into a local directory and each save is sent at once. `sync`, `fetch` and `push` of state are removed, with their help lines. The CLI's tests move to the harness, one file at a time, asserting the same outcomes read back from the server.
3. **The git-refs state code removed.** The state code of `minifactory-store` goes: layout of `refs/minifactory/`, counter refs and `Writer` allocation, `lock.rs`, logs and drives in refs, `transport.rs`, `sync`, `exchange`, `push_session`, `push_drive`, authority settings and `unsent`. What touches the code stays (worktrees, the base, the local merge until MIS-0127). The store's tests of removed code go with it. `docs/getting-started.md` starts a server on loopback, creates a project and adds it.

## Checklist

- [ ] Every command of `minifactory --help` that read or wrote state before this mission still does, on a project served by an in-process server, shown by the CLI tests run on the harness (`cargo test -p minifactory-cli`).
- [ ] A mission created with its drive, a coder's milestone steps, a group write, a drive save and read, and a session's end with its log land on the server and read back identical, shown by CLI tests.
- [ ] Accepting a decision with a human token succeeds; with a runner token it fails with the server's refusal on one line and exit code 1, shown by CLI tests.
- [ ] With `MINIFACTORY_TOKEN` set to a runner token and a human token stored for the same URL, a write uses the runner token, shown by a CLI test reading the event's token id.
- [ ] After any CLI test, `git for-each-ref refs/minifactory/` in its repository lists nothing, shown by a check in the harness that runs after every test.
- [ ] `git grep -n "refs/minifactory" crates/` hits nothing outside the report and `docs/`, shown in the report.
- [ ] `project add` with a URL that does not answer, that answers without being a Minifactory server, or with another protocol version writes nothing and says which, shown by CLI tests.
- [ ] A server that cannot be reached gives one line with the URL and the cause and exit code 1, never a panic, shown by a CLI test on a closed port.
- [ ] Each test removed is listed in the report with what it asserted and the line of DEC-0109 that retires it.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time of `minifactory view`'s first read of a project with 200 entities.

## Notes for the coder

- Read the report of MIS-0146 first. It is not in `context` because it does not exist when this mission is written.
- Why `init.rs` and `projects.rs`: every command reaches the store through `init::open`, and `projects.toml` is where `project add` records a URL.
- Author's choices: ureq for HTTP, as DEC-0108 sets for the CLI; `keyring` (MIT or Apache-2.0) for the credential store, with its reason in `Cargo.toml`. The client lives in the CLI, not in `minifactory-store`, since the store keeps only code operations after this mission. No trait with one implementation: the harness uses the real server, so no fake is needed.
- Order inside milestone 2: move the tests of one command to the harness, then switch that command, so `cargo test` stays green at each commit.
- The view reads the board through the client; it keeps its current refresh until MIS-0150.
- Missions MIS-0126 and later write through this client and add their kinds to the protocol, not to the store.
- This mission runs alone: it touches every command. It lands in two pull requests on the coordinator's call (2026-12-05): the first holds milestone 1 and changes nothing the CLI does; the second holds milestones 2 and 3, since the switch of the commands cannot be cut.
- Stop condition: if a command needs a state operation the protocol cannot express without a git type in its signature, stop and name it.
