+++
id = "MIS-0148"
title = "Project: import a git-refs project into its server, and export a server project to a git bundle and a JSONL of every event"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0100", "DEC-0009", "DEC-0018", "DEC-0039"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0100-the-factory-state-lives-on-a-server-one-cloudflare-deployment-per-project.md",
  "crates/minifactory-store/src/read.rs",
  "crates/minifactory-store/src/drive.rs",
]
touches = [
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
  "crates/minifactory-cli/src/project.rs",
  "crates/minifactory-cli/src/project/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/tests/**",
  "server/src/**",
  "server/test/**",
]
drives = []
+++

## Objective

After MIS-0147 a project is either git-refs or server, with no way between them. After this mission `minifactory project import <url>`, run in a git-refs repository, copies every entity with its whole history, every drive save and every session log to an empty server, keeps every identifier and counter, checks that each snapshot on the server equals the one in the refs, and only then switches the repository to the server. `minifactory project export <dir>` writes, from a server project, a git bundle of the same refs a git-refs project would hold and a JSONL file of every event in `sync_id` order, so a project can always leave the server (DEC-0100).

## Scope

**Out of scope.**
- Two-way sync between a git-refs project and a server: a project has one authority.
- Importing into a server that already holds entities: refused, see the checklist.
- Rewriting history: imported events keep their original actor and time; the server records who imported them in a field of its own.

**Accepted risks.**
- Events written to the refs by another clone during an import are not imported. Bounded: import runs `sync` first and refuses if the refs move during the copy, comparing heads before the switch.

**Review focus.**
- An entity whose snapshot on the server differs from the refs after import: milestone 2.
- A counter imported lower than the highest identifier in use: milestone 2.
- An export that cannot be imported back into an empty server to the same state: milestone 3.

## Milestones

1. **The server accepts an import, tests first.** A mutation, allowed with the owner token only and only on an empty project, takes events with their original actor, time and identifier, and counters, in batches; it applies each through the model as for any write. `abort`, with the owner token, empties a project whose import has not finished.
2. **`project import`.** Reads every entity of the thirteen kinds in creation order with its history, every drive save and session log, sends them in batches, compares every snapshot and every drive's latest save on the server with the refs, writes `minifactory.server` only when all match, and prints the counts per kind.
3. **`project export`, end to end.** Writes `minifactory.bundle` holding `refs/minifactory/*` built from the server's events (one commit per event, as the git store writes them) and `events.jsonl`; a test imports that bundle into an empty server and compares every snapshot.

## Checklist

- [ ] Importing a fixture project holding every one of the thirteen kinds, at least one drive with two saves and one session log gives, on the server, snapshots, histories, drive contents and logs equal to the refs, shown by a CLI test against `wrangler dev`.
- [ ] After import, creating an entity of each kind gets the number after the highest imported one, shown by the same test.
- [ ] Import into a server that holds any entity is refused with the count it holds, and nothing is written, shown by a test.
- [ ] Import with a non-owner token is refused with 403, shown by a server test.
- [ ] If any snapshot differs, the repository is not switched, the first difference is named, and the command exits 1, shown by a test that alters one event on the server between copy and check.
- [ ] After a failed import, `abort` leaves the server empty and a second import succeeds, shown by a CLI test.
- [ ] Export then import into a second empty server gives the same snapshots as the first, shown by a CLI test.
- [ ] `events.jsonl` holds one line per event in strictly increasing `sync_id`, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0147 first, once merged: it says what the mission before this one built and measured. It is not in `context` because it does not exist when this mission is written.
- Why `read.rs` and `drive.rs`: they list and read every entity, history and drive save; exists, reuse through the trait of MIS-0147.
- Author's choices: the switch of the repository is all or nothing. A failed import calls `abort`, which empties a server that was empty before the import, so the import can be run again.
- Tests made false: none. New commands only; `git grep -n "project import\|project export"` gives 0 hits today.
