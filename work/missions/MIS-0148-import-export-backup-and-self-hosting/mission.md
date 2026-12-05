+++
id = "MIS-0148"
title = "Self-hosting: import a git-refs project into a server, export one to a git bundle and JSONL, back up a running server, and ship the binary, a container image and a systemd unit with a guide"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0104", "DEC-0006", "DEC-0009"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "crates/minifactory-store/src/transport.rs",
]
touches = [
  "crates/minifactory-cli/src/project.rs",
  "crates/minifactory-cli/src/project/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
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

After MIS-0147 a project is either git-refs or on a server, with no way between them, and the server exists only as `cargo run`. After this mission `minifactory project import <url>` moves a git-refs project (entities, events, drives, logs) to an empty project on a server and checks that every snapshot replays the same there; `minifactory project export <dir>` writes a git bundle of the state and a JSONL of every event from either kind of project, so no project is locked in. `minifactory-server backup <dir>` copies every project of a running server, and a restored copy serves the same state. Releases publish a static Linux binary, a container image and an example systemd unit, and `docs/self-hosting.md` takes a human from a fresh VPS to a project their CLI has added.

## Scope

**Out of scope.**
- Retiring the git-refs store: it stays for import, export and existing projects until a later mission.
- Replicas, failover, object storage for blobs (DEC-0104 leaves them open).

**Accepted risks.**
- Import needs an empty project on the server; merging two histories is refused, not attempted.
- The container image is built for linux/amd64 and linux/arm64 only.

**Review focus.**
- An import that stops half-way and leaves a project the CLI would use: milestone 1.
- A backup taken during writes whose copy is not a consistent `syncId`: milestone 2.
- A secret (owner token, TLS key) ending up in the image or the unit: milestone 3.

## Milestones

1. **Import and export, tests first.** Import reads every entity of the git store in creation order and sends it as protocol commands that keep identifiers, sequences, actors and times, marked as imported so the judge accepts the original actors; drives and logs follow. The project stays in an `importing` state that refuses other writes until a final check replays every snapshot on the server and compares it with git's; then it opens, and the repository's `minifactory.server` is set. Export writes the same JSONL and a git bundle whichever store the project uses, and import of an export restores it.
2. **Backup and restore.** `minifactory-server backup <dir>` runs SQLite's online backup of `server.sqlite` and each `state.sqlite`, then copies the blobs, and writes a manifest with each project's `syncId`. Restoring is copying the directory back; `serve` on it answers the same queries.
3. **Shipping and the guide.** A release workflow builds `minifactory-server` for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, a container image on a distroless base, and attaches them to the GitHub release. `deploy/` holds a `Dockerfile`, a `minifactory-server.service` and a Caddyfile example. `docs/self-hosting.md`: VPS, binary or image, `init`, TLS by Caddy or by the server, backups by a timer, `project create`, `token mint`, and the CLI's `project add` and `login`.

## Checklist

- [ ] A git-refs project with missions, milestones, fixes, decisions, sessions, two drives and logs imports into an empty server project, and every snapshot, drive file and log reads back identical, shown by a CLI test against an in-process server.
- [ ] An import interrupted after half its entities leaves the project in `importing`, refusing writes from other commands, and a second import resumes or restarts it cleanly, shown by a CLI test.
- [ ] Import into a non-empty project is refused and writes nothing, shown by a CLI test.
- [ ] Export of a git-refs project and of a server project with the same history give the same JSONL, and importing that export into an empty project gives the same snapshots, shown by CLI tests.
- [ ] A backup taken while 16 clients write gives, once restored, a server whose every project is consistent at the `syncId` its manifest records, shown by a server test.
- [ ] The release workflow builds both musl binaries and the image in a dry run on a pull request, shown by its run in the report.
- [ ] The image and the unit contain no token, key or data directory, shown by listing the image's files and the unit in the report.
- [ ] `docs/self-hosting.md` was followed once on a fresh Linux machine or container, from nothing to `minifactory project add` working, shown by the transcript in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the reports of MIS-0146 and MIS-0147 first, once merged.
- Why `transport.rs`: it holds how the git store bundles and moves refs today; export reuses it.
- Author's choices: imported events keep their original actor and are accepted only through an owner token and only while the project is `importing`, so import cannot be used to forge a human gate afterwards. distroless rather than alpine, because the binary is static and needs nothing else.
- Tests made false: none expected.
