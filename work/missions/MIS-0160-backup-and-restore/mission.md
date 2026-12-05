+++
id = "MIS-0160"
title = "Self-hosting: `minifactory-server backup` of a running server, restored by copying the directory back"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0104", "DEC-0109", "DEC-0108"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
]
touches = [
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the online backup and its restore. It is one slice of the feature below, first written as one mission, MIS-0148, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0146 merged first.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0147 a project lives only on its server, and the server exists only as `cargo run`. After this mission `minifactory project export <dir>` writes one JSONL of every event in `syncId` order with the drive files and logs as files, and `minifactory project import <dir>` restores such an export into an empty project of any server, so no project is locked in (DEC-0109). `minifactory-server backup <dir>` copies every project of a running server, and a restored copy serves the same state. Releases publish a static Linux binary, a container image and an example systemd unit, and `docs/self-hosting.md` takes a human from a fresh VPS to a project their CLI has added.

## Scope

**Out of scope.**
- Export and import: MIS-0159.
- The release workflow, `deploy/` and the self-hosting guide: MIS-0161.
- Importing a git-refs project: DEC-0109 drops it.
- Replicas, failover, object storage for blobs (DEC-0104 leaves them open).
- Schema migrations of stored rows before release 1 (DEC-0109).

**Accepted risks.**
- Import needs an empty project; merging two histories is refused, not attempted.
- The container image is built for linux/amd64 and linux/arm64 only.

**Review focus.**
- A backup taken during writes whose copy is not a consistent `syncId`: milestone 1.

## Milestones

1. **Backup and restore.** `minifactory-server backup <dir>` runs SQLite's online backup of `server.sqlite` and each `state.sqlite`, then copies the blobs, and writes a manifest with each project's `syncId`. Restoring is copying the directory back; `serve` on it answers the same queries.

## Checklist

- [ ] A backup taken while 16 clients write gives, once restored, a server whose every project is consistent at the `syncId` its manifest records, shown by a server test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0148; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0146 and MIS-0147 first.
- Author's choices: imported events keep their original actor and are accepted only through an owner token and only while the project is `importing`, so import cannot forge a human gate afterwards. distroless rather than alpine, because the binary is static and needs nothing else. Export is plain files so a human can read it without the server.
- Tests made false: none expected.
