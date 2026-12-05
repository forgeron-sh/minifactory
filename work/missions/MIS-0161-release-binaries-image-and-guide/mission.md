+++
id = "MIS-0161"
title = "Self-hosting: static binaries, a container image, a systemd unit and `docs/self-hosting.md`"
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

This mission delivers the release workflow, `deploy/` and the self-hosting guide. It is one slice of the feature below, first written as one mission, MIS-0148, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0147, MIS-0160 merged first, and both are on `main`. The server's `init`, `project create`, `token mint` and `backup` already exist; the CLI's `project add` and `login` too, and `login` must come before `project add`. DuckDB is an external binary (`duckdb` on `PATH`), so the image and the guide carry it.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0147 a project lives only on its server, and the server exists only as `cargo run`. After this mission `minifactory project export <dir>` writes one JSONL of every event in `syncId` order with the drive files and logs as files, and `minifactory project import <dir>` restores such an export into an empty project of any server, so no project is locked in (DEC-0109). `minifactory-server backup <dir>` copies every project of a running server, and a restored copy serves the same state. Releases publish a static Linux binary, a container image and an example systemd unit, and `docs/self-hosting.md` takes a human from a fresh VPS to a project their CLI has added.

## Scope

**Out of scope.**
- Export and import: MIS-0159.
- The online backup and its restore: MIS-0160.
- Importing a git-refs project: DEC-0109 drops it.
- Replicas, failover, object storage for blobs (DEC-0104 leaves them open).
- Schema migrations of stored rows before release 1 (DEC-0109).

**Accepted risks.**
- Import needs an empty project; merging two histories is refused, not attempted.
- The container image is built for linux/amd64 and linux/arm64 only.

**Review focus.**
- A secret (owner token, TLS key) ending up in the image or the unit: milestone 1.

## Milestones

1. **Shipping and the guide.** A release workflow builds `minifactory-server` for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, a container image on a distroless base, and attaches them to the GitHub release. `deploy/` holds a `Dockerfile`, a `minifactory-server.service` and a Caddyfile example. `docs/self-hosting.md`: VPS, binary or image, `init`, TLS by Caddy or by the server, backups by a timer, `project create`, `token mint`, and the CLI's `project add` and `login`; `docs/getting-started.md` points to it for a shared server and keeps the loopback setup for one person.

## Checklist

- [ ] The release workflow builds both musl binaries and the image in a dry run on a pull request, shown by its run in the report.
- [ ] The image and the unit contain no token, key or data directory, shown by listing the image's files and the unit in the report.
- [ ] `docs/self-hosting.md` was followed once on a fresh Linux machine or container, from nothing to `minifactory project add` working, shown by the transcript in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0148; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0146 and MIS-0147 first.
- Author's choices: imported events keep their original actor and are accepted only through an owner token and only while the project is `importing`, so import cannot forge a human gate afterwards. distroless rather than alpine, because the binary is static and needs nothing else. Export is plain files so a human can read it without the server.
- Tests made false: none expected.
