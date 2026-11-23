+++
id = "MIS-0006"
title = "CLI: text on entities, init, sync and the read commands"
status = "ready"
lane = "light"
difficulty = "medium"
model = "opus"
decided = ["DEC-0002", "DEC-0003", "DEC-0006", "DEC-0009", "DEC-0010"]
context = ["CLAUDE.md", "docs/direction.fr.md", "work/decisions/DEC-0006-content-and-state-in-refs.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/decisions/DEC-0010-human-gates-have-one-actor.md", "work/missions/MIS-0003-store/mission.md", "work/missions/MIS-0003-store/report.md", "work/missions/MIS-0003-store/review.md", "work/missions/MIS-0005-store-hardening/mission.md"]
touches = ["crates/minifactory-cli/**", "crates/minifactory-model/**", "crates/minifactory-store/**", "Cargo.lock"]
drives = []
+++

## Objective

The `minifactory` binary can open a repository whose refs hold Minifactory's entities (written by `minifactory-store`), set it up, synchronize it with an authority, and show what is in it, for a human and for an agent (`--json`). It writes nothing but its own setup and the synchronization: every command that changes an entity is MIS-0007. After this mission a human can run `minifactory inbox` on a repository and see what waits on them.

This mission starts from `main` after MIS-0003 and MIS-0005 are merged. The store's public API is described in the MIS-0003 report: `Store::open`, `read`, `history`, `replay`, `list`, `read_board`, `head`, `append`, `allocate`, `write_group`, `fetch`, `push`, `sync`.

## Milestones

1. **Text on entities.** A mission, a milestone, a fix item and a decision each carry a `body`: markdown text, the objective and the checklist for a mission or a milestone, the finding for a fix item, the reasoning for a decision. It is a field of the entity's definition, written once at creation, stored in the creation record and in the snapshot, and round-tripped by the store. Tests first, in the model and in the store (the snapshot equals the replay with a body, and a body survives a read through `read_board`).
2. **The binary and `init`.** `minifactory-cli` uses clap and anyhow, finds the git repository from the current directory, and opens it with the store. `minifactory init [--authority <remote>]` records the authority remote name in the repository's git config under `minifactory.authority`, defaulting to `origin` only when that remote exists, and prints one line saying where it will write. Every command prints short text by default and one JSON value with `--json`. An error prints one line: what failed, why, and the command that fixes it. Exit codes: 0 on success, 1 on a refusal or an error.
3. **Read commands.** `minifactory list <type>` (`missions`, `milestones`, `fixes`, `decisions`, `drives`) with `--where state=<state>`; `minifactory show <ID>` (the snapshot, the body and the entities it links to); `minifactory log [<ID>]` (the events of one entity, oldest first); `minifactory board <MIS-ID>` (the mission, its milestones in order and its fix items by round, each with its state). Identifiers are the model's, parsed by the model.
4. **`inbox` and `sync`.** `minifactory inbox` lists what waits on a human, sorted by age: decisions in `proposed`, missions in `draft` (waiting for `ready`), and missions in `problem` (waiting for a decision on what to do). `minifactory sync` calls the store's `sync` with the configured authority and prints what moved and what diverged; with no authority configured it says so and does nothing.
5. **The actor.** The CLI derives who calls it (DEC-0010): `MINIFACTORY_ROLE` set to `author`, `coder`, `reviewer` or `fixer` makes the actor `agent:<role>`; anything else is `human`. A function `require_human(actor, command)` returns an error naming the command and the role for an agent actor, in the one-line form of milestone 2. No command of this mission uses it yet; MIS-0007 does. It is tested here.

## Checklist

- [ ] A body written at creation reads back through `read`, `replay`, `history` and `read_board`, and the snapshot still equals the replay.
- [ ] `init` records the authority in git config, is idempotent, and prints where the CLI will write; with `--authority` naming a remote that does not exist it refuses and says which remotes exist. The authority must be a configured remote name, not a URL or a path: the store builds the tracking refs from the name, so a URL makes `fetch` fail with an invalid refspec while `push` works (NB-0016); `init` says so.
- [ ] Each read command prints the same data as text and as one `--json` value, and `--json` output parses.
- [ ] `list`, `show`, `log` and `board` refuse an unknown or malformed identifier with the one-line error, never a panic.
- [ ] `inbox` lists exactly the proposed decisions, the draft missions and the missions in problem, oldest first, and nothing else.
- [ ] `sync` moves refs between a clone and a bare authority in an end-to-end test that runs the compiled binary (assert_cmd), and reports a diverged ref instead of rewriting it.
- [ ] `require_human` refuses every agent role and accepts the human, in a test.
- [ ] No read command writes a ref, an object or the working tree, checked by comparing the repository before and after.
- [ ] The CLI uses anyhow and the libraries use thiserror; no unwrap, panic, unchecked index or `let _ =` on a fallible result outside tests; exhaustive matches without `_` on this project's enums; `clippy --workspace --all-targets -- -D warnings` passes.
- [ ] New dependencies are clap and anyhow (already in the workspace) and assert_cmd for tests, each with its reason in `Cargo.toml`. No copyleft licence.

## Notes for the coder

Tests first, then code, at every milestone, and do not weaken an assertion in a code commit. The CLI is a thin layer: every rule is the model's, every ref access is the store's, so the CLI calls them and never reimplements a rule or opens a ref itself. Do not build any write command, any prompt or confirmation, any MCP server, or any drive synchronization: they belong to other missions.

What `sync` must handle, found by the reviews of MIS-0005 (notebook NB-0024 to NB-0027): a mission whose creation is still in progress is flagged by `fetch` and is not tampering; Ctrl-C during a push leaves `minifactory.lock` behind, so the CLI names the file to remove; junk that readers skip can still block writes and `push` spreads it, so `sync` reports it; a diverged ref blocks every later push of its clone, and counters diverge when two clones allocate between syncs, so `sync` names the ref and fetches before it allocates. NB-0023 (a fix item that cannot be read must not read as complete) is for MIS-0007.
