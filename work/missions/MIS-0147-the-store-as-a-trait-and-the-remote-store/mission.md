+++
id = "MIS-0147"
title = "Store: the factory's state behind a trait, the git-refs store unchanged behind it, a remote store speaking the protocol to the project server, project add and login"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0104", "DEC-0105", "DEC-0013", "DEC-0030", "DEC-0034"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0105-one-protocol-crate-one-websocket-and-the-sync-engine.md",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-store/**",
  "crates/minifactory-cli/src/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/Cargo.toml",
  "Cargo.toml",
  "Cargo.lock",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

Today every CLI command opens a `Store`, a git repository whose refs under `refs/minifactory/` are the factory's state, and the same type also works on the code: worktrees, branches, merges, the base. After this mission the factory's state is reached through a trait with two implementations: the git-refs store, unchanged, and a remote store that speaks `minifactory-protocol` over HTTP to the server of MIS-0146. What touches the code repository stays on the git `Store` for both. A repository becomes a server project with `minifactory project add <url>`; `minifactory login <url>` keeps a human token in the system's credential store; an agent passes its token in `MINIFACTORY_TOKEN`. Every existing test still passes on the git store, and a new suite runs the main commands against a server started in the test process.

## Scope

**Out of scope.**
- Import of a git-refs project into a server, export, backup: MIS-0148. A project is either git-refs or server, never both.
- The local cache, the queue of pending writes, live updates: MIS-0149. The remote store here calls the server on each operation.
- Live drawing of server projects in the view and the overview: MIS-0150.
- Runners and job tokens: MIS-0151, MIS-0152.

**Accepted risks.**
- Without a network, every command on a server project fails with the URL and the cause on one line. Bounded: MIS-0149 adds the cache; git-refs projects are unchanged.
- One request per store call, so a command that reads many entities is slower than on git until MIS-0149. Measured in the report.

**Review focus.**
- A command that still writes refs on a server project, writing state nobody reads: milestone 2.
- `sync`, `push` and DEC-0020's drive push on a server project: milestone 3.
- A human's stored token used by an agent session that has `MINIFACTORY_TOKEN`: milestone 3.
- A refusal of the server (model refusal, moved sequence, 401, 403) reported as a crash instead of one line: milestone 3.

## Milestones

1. **The trait, tests first.** In `minifactory-store`, a trait covers every public operation of `Store` that reads or writes under `refs/minifactory/`: entity reads (`read`, `list`, `history`, `log`, `replay`, `head`, `read_board`, `fixes_of`, `written_at`), writes (`append`, `write_group`, allocation through `Writer`, `create_mission_with_drive`, `create_session_with_drive`, `end_session_with_log`, `activate_initiative`), drives (save, read, history, size, changes, restore, clean, project and initiative drives), logs (`write_log`, `read_log`) and the authority (`fetch`, `push`, `sync`, `exchange`, `push_session`, `push_drive`, `set_authority`, `authority`, `unsent`). The git `Store` implements it with its current code. Operations on the code stay inherent to `Store`. The store's tests pass unchanged.
2. **The CLI uses the trait.** `init::open` and `init::open_project` return the state as the trait and the code `Store` separately; every command that reads or writes state goes through the trait. A repository whose git config holds `minifactory.server` opens the remote store; any other opens the git store as today. Every CLI test passes unchanged.
3. **The remote store, end to end.** The remote implementation sends the protocol's commands and queries with a blocking HTTP client, maps each refusal to the store's errors with the server's message, and sends drives and logs to the server's routes. On a server project, `fetch`, `push` and `sync` say the server is the authority and change nothing; a drive save is sent at once. `minifactory project add <url>` checks the server answers `/health` with a compatible protocol version, writes `minifactory.server` in the repository's git config and adds the URL to `projects.toml`; `minifactory login <url>` reads a token on stdin, checks it, and keeps it in the credential store. `MINIFACTORY_TOKEN`, when set, wins over the stored token. A new CLI test file starts `minifactory-server` in-process (dev-dependency) on a temporary directory and runs: create a mission with its drive, append milestone steps, write a group, save and read a drive, end a session with its log, pass a gate with a human token and fail it with a runner token.

## Checklist

- [ ] The git `Store` implements the trait and every test of `crates/minifactory-store/tests` passes unchanged, shown by `cargo test -p minifactory-store`.
- [ ] Every existing test of `minifactory-cli` passes unchanged on git-refs repositories, shown by `cargo test -p minifactory-cli`.
- [ ] No file of `crates/minifactory-cli/src` outside `init.rs` and the remote setup names the git store type to read or write state, shown by a `git grep` in the report with each remaining hit explained as a code operation.
- [ ] On a server project, `mission create`, a coder's milestone steps, a group write, a drive save and read, and a session end with its log land on the server and read back identical, shown by the new CLI tests.
- [ ] On a server project, accepting a decision with a human token succeeds, and with a runner token fails with the server's refusal on one line and exit code 1, shown by CLI tests.
- [ ] With `MINIFACTORY_TOKEN` set to a runner token and a human token stored for the same URL, a write uses the runner token, shown by a CLI test reading the event's token id.
- [ ] On a server project, `fetch`, `push` and `sync` change nothing and say the server is the authority; on a git-refs project they behave as before, shown by CLI tests.
- [ ] `project add` with a URL that does not answer, or that answers without being a Minifactory server, or with another protocol version, writes nothing and says which, shown by CLI tests.
- [ ] A server that cannot be reached gives one line with the URL and the cause and exit code 1, never a panic, shown by a CLI test on a closed port.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time of `minifactory view`'s first read on a server project with 200 entities against the same on git.

## Notes for the coder

- Read the report of MIS-0146 first, once merged. It is not in `context` because it does not exist when this mission is written.
- Why `init.rs` and `projects.rs`: every command reaches the store through `init::open`, and `projects.toml` is where `project add` records a URL.
- Author's choices: the trait lives in `minifactory-store`, beside both implementations, so the CLI depends on one crate. Blocking HTTP (ureq, MIT or Apache-2.0) rather than an async runtime in the CLI, since the CLI is synchronous. The credential store through `keyring` (MIT or Apache-2.0). The server is a dev-dependency of the CLI only, so tests need no other process and no other toolchain.
- DEC-0034's lock stays on the git store only: the remote store relies on the project's writer.
- Missions MIS-0126 to MIS-0145 that merge before this one add `Stored` types and commands; each is one more implementation of the same trait methods.
- Tests made false: none expected, since the git store's behaviour is unchanged. If one fails, it reveals a behaviour change: stop and say so rather than edit it.
- Stop condition: if a command needs a git operation on `refs/minifactory/` that the trait cannot express without git types in its signature, stop and name it.
