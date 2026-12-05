+++
id = "MIS-0159"
title = "Self-hosting: export a project to JSONL and files, and import that export into an empty project"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0104", "DEC-0109", "DEC-0108"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
]
touches = [
  "crates/minifactory-cli/src/project.rs",
  "crates/minifactory-cli/src/project/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "deploy/**",
  "docs/self-hosting.md",
  "docs/getting-started.md",
  ".github/workflows/release.yml",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers export and import. It is one slice of the feature below, first written as one mission, MIS-0148, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0147 merged first, and it is.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0147 a project lives only on its server, and the server exists only as `cargo run`. After this mission `minifactory project export <dir>` writes one JSONL of every event in `syncId` order with the drive files and logs as files, and `minifactory project import <dir>` restores such an export into an empty project of any server, so no project is locked in (DEC-0109). `minifactory-server backup <dir>` copies every project of a running server, and a restored copy serves the same state. Releases publish a static Linux binary, a container image and an example systemd unit, and `docs/self-hosting.md` takes a human from a fresh VPS to a project their CLI has added.

## Scope

**Out of scope.**
- The online backup and its restore: MIS-0160.
- The release workflow, `deploy/` and the self-hosting guide: MIS-0161.
- Importing a git-refs project: DEC-0109 drops it.
- Replicas, failover, object storage for blobs (DEC-0104 leaves them open).
- Schema migrations of stored rows before release 1 (DEC-0109).

**Accepted risks.**
- Import needs an empty project; merging two histories is refused, not attempted.
- The container image is built for linux/amd64 and linux/arm64 only.

**Review focus.**
- An import that stops half-way and leaves a project the CLI would use: milestone 1.

## Milestones

1. **Export and import, tests first.** Export streams every event in `syncId` order with its identifiers, sequences, actors, token ids and times, then the drive saves and logs, and a manifest with the schema version and the last `syncId`. Import, with an owner token, into an empty project only, keeps the original actors and identifiers; the project stays `importing` and refuses every other write until a final check compares each snapshot with the export's; then it opens. An export of another schema version is refused with both versions named.

## Checklist

- [ ] A project with missions, milestones, fixes, decisions, sessions, two drives and logs exports and imports into an empty project of another server, and every snapshot, drive file and log reads back identical, shown by a CLI test against two in-process servers.
- [ ] An import interrupted after half its events leaves the project `importing`, refusing writes from other commands, and a second import restarts it cleanly, shown by a CLI test.
- [ ] Import into a non-empty project, or of an export of another schema version, is refused and writes nothing, shown by CLI tests.
- [ ] Imported events keep their actors and are accepted only with an owner token and only while the project is `importing`, shown by server tests.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0148; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0146 and MIS-0147 first.
- Author's choices: imported events keep their original actor and are accepted only through an owner token and only while the project is `importing`, so import cannot forge a human gate afterwards. distroless rather than alpine, because the binary is static and needs nothing else. Export is plain files so a human can read it without the server.
- Tests made false: none expected.
