+++
id = "MIS-0147"
title = "Store: the factory's state behind a trait, the git-refs store unchanged behind it, a remote store over the project server, project add and login"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0100", "DEC-0013", "DEC-0030", "DEC-0034"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0100-the-factory-state-lives-on-a-server-one-cloudflare-deployment-per-project.md",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/overview/projects.rs",
]
touches = [
  "crates/minifactory-store/**",
  "crates/minifactory-cli/src/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/Cargo.toml",
  "server/test/**",
  "Cargo.toml",
  "Cargo.lock",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

Today every CLI command opens a `Store`, a git repository whose refs under `refs/minifactory/` are the factory's state, and the same type also works on the code: worktrees, branches, merges, the base. After this mission the factory's state is reached through a trait, with two implementations: the git-refs store, unchanged, and a remote store that talks to the project server of MIS-0146 over GraphQL and HTTP. What touches the code repository stays on the git `Store` for both. A repository becomes a server project with `minifactory project add <url>`; `minifactory login <url>` keeps a human token in the system's credential store; an agent passes its token in `MINIFACTORY_TOKEN`. Every existing test still passes on the git store, and a new suite runs the main commands against the server under `wrangler dev`.

## Scope

**Out of scope.**
- Import of an existing git-refs project into a server, and export: MIS-0148. A project is either git-refs or server, never both.
- A local cache, a queue of pending writes, live updates: MIS-0149. The remote store here reads and writes the server on each call.
- The view and the overview drawing server projects live: MIS-0150. The overview lists them with the data a call returns.
- Runners and job tokens: MIS-0151, MIS-0152.

**Accepted risks.**
- Without a network, every command on a server project fails with the server's URL and the cause on one line. Bounded: MIS-0149 adds the cache; git-refs projects are unchanged.
- The remote store sends one request per store call, so a command that reads many entities is slower than on git. Accepted until MIS-0149; measured in the report.

**Review focus.**
- A command that still opens the git store's state directly instead of through the trait on a server project, writing refs nobody reads: milestone 2.
- `sync`, `push` and DEC-0020's drive push on a server project: milestone 3.
- The token of an agent session (`MINIFACTORY_TOKEN`) taking precedence over a human's stored token, so an agent never writes with the human's token: milestone 3.
- A refusal of the server (model refusal, moved sequence, 401, 403) reported as a crash instead of the usual one-line error: milestone 3.

## Milestones

1. **The trait, tests first.** In `minifactory-store`, a trait covers every public operation of `Store` that reads or writes under `refs/minifactory/`: entity reads (`read`, `list`, `history`, `log`, `replay`, `head`, `read_board`, `fixes_of`, `written_at`), writes (`append`, `write_group`, allocation through `Writer`, `create_mission_with_drive`, `create_session_with_drive`, `end_session_with_log`, `activate_initiative`), drives (save, read, history, size, changes, restore, clean, project and initiative drives), logs (`write_log`, `read_log`) and the authority (`fetch`, `push`, `sync`, `exchange`, `push_session`, `push_drive`, `set_authority`, `authority`, `unsent`). The git `Store` implements it with its current code. Operations on the code (worktrees, branches, merges, `move_base`, `remote_default_branch`, `workdir`, `main_root`) stay inherent to `Store`. The store's existing tests pass unchanged.
2. **The CLI uses the trait.** `init::open` and `init::open_project` return the state as the trait and the code `Store` separately; every command of `crates/minifactory-cli/src` that reads or writes state goes through the trait. A repository whose git config holds `minifactory.server` opens the remote store; any other opens the git store, as today. Every existing CLI test passes unchanged.
3. **The remote store, end to end.** The remote implementation calls the server's GraphQL and HTTP routes (a blocking client), maps each refusal to the store's errors with the server's message, and stores drives and logs through the server. On a server project, `fetch`, `push` and `sync` print that the server is the authority and change nothing; a drive save is sent at once instead of pushed later. `minifactory project add <url>` checks the server answers, writes `minifactory.server` in the repository's git config and adds the URL to `projects.toml`; `minifactory login <url>` reads a token on stdin, checks it with the server, and keeps it in the system's credential store. `MINIFACTORY_TOKEN`, when set, is used before the stored one. A new CLI test file runs against `wrangler dev` from `server/`: create a mission with its drive, append milestone steps, write a group, save and read a drive, end a session with its log, and pass a gate with a human token and fail it with a runner token.

## Checklist

- [ ] The git `Store` implements the trait and every test of `crates/minifactory-store/tests` passes unchanged, shown by `cargo test -p minifactory-store`.
- [ ] Every existing test of `minifactory-cli` passes unchanged on git-refs repositories, shown by `cargo test -p minifactory-cli`.
- [ ] No file of `crates/minifactory-cli/src` outside `init.rs` and the remote setup names the git store type to read or write state, shown by a `git grep` in the report with each remaining hit explained as a code-repository operation.
- [ ] On a server project, `minifactory mission create`, the milestone steps of a coder, a group write, a drive save and read, and a session end with its log land on the server and read back identical, shown by the new CLI tests against `wrangler dev`.
- [ ] On a server project, accepting a decision with a human token succeeds and with a runner token fails with the server's refusal on one line and exit code 1, shown by CLI tests.
- [ ] With `MINIFACTORY_TOKEN` set to a runner token and a human token stored for the same URL, a write uses the runner token, shown by a CLI test that reads the event's token id.
- [ ] On a server project, `fetch`, `push` and `sync` change nothing and say the server is the authority, and on a git-refs project they behave as before, shown by CLI tests.
- [ ] `minifactory project add` with a URL that does not answer, or that answers without being a Minifactory server, writes nothing and says which, shown by CLI tests.
- [ ] A server that cannot be reached during a command gives one line with the URL and the cause and exit code 1, never a panic, shown by a CLI test with a closed port.
- [ ] CI runs the server-backed CLI tests with `wrangler dev` when the store, the CLI or `server/` changes, shown by the workflow.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the time of `minifactory view`'s first read on a server project with 200 entities against the same on git.

## Notes for the coder

- Read the report of MIS-0146 first, once merged: it says what the mission before this one built and measured. It is not in `context` because it does not exist when this mission is written.
- Why `init.rs` and `projects.rs`: every command reaches the store through `init::open` (61 call sites over 27 files in `crates/minifactory-cli/src`), and `projects.toml` is where `project add` records a URL.
- Author's choices: the trait lives in `minifactory-store`, beside both implementations, so the CLI depends on one crate. The code repository stays git for every project, since the code is on GitHub (DEC-0100). Blocking HTTP (ureq, MIT or Apache-2.0) rather than an async runtime, since the CLI is synchronous. The credential store through `keyring` (MIT or Apache-2.0). Give each dependency its reason in the report.
- DEC-0034's lock stays on the git store only: the remote store relies on the server's transactions.
- Searches run, with hits in `crates/minifactory-cli`: `Store::discover` 11, `Store::open` 21, `init::open()` 61, `init::open_project` 1, `.write_group(` 6, `save_drive` 4, `write_log` 21, `set_authority` 4. Tests made false: none expected, since the git store's behaviour is unchanged; if one fails, it reveals a behaviour change, so stop and say so in the report rather than editing it.
- MIS-0146 must be merged first. Missions MIS-0126 to MIS-0145 that merge before this one add `Stored` types and commands; each new type is one more implementation of the same trait methods.
- Stop condition: if a command needs a git operation on `refs/minifactory/` that the trait cannot express without git types in its signature, stop and name it.
