+++
id = "MIS-0060"
title = "When a session ends, its log is kept under refs/minifactory/logs/ and shared"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0038", "DEC-0039", "DEC-0032", "DEC-0034"]
context = ["CLAUDE.md", "work/decisions/DEC-0038-a-session-leaves-a-log-the-human-can-follow.md", "work/decisions/DEC-0039-a-session-log-is-kept-in-the-store-and-shared.md", "work/decisions/DEC-0034-which-writes-take-the-store-lock.md", "crates/minifactory-store/src/layout.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/src/write.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/logs.rs"]
touches = [
  "crates/minifactory-store/src/layout.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/src/log.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/logs/tests.rs",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/sync.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Build DEC-0039 (accepted) on top of what MIS-0059 built for DEC-0038. Read DEC-0039 in full. Today the log of a session is a local file, `<git common dir>/minifactory/sessions/<SES-ID>.log`, written by the copier of `logs.rs` while `run` waits for the agent; `capture.finish()` is called in `run.rs` before the session's end is recorded. After this mission, the whole file is also kept in the store when the session ends, on a ref of its own, and `logs` reads it from there when the file is not on this machine.

The push of a session's records and `sync` send every ref under `refs/minifactory/` (`readable_refs` in `transport.rs`), so a ref under `refs/minifactory/logs/` should travel with them; check it, and fetch it back on `sync`.

## Milestones

1. **The store keeps a log.** In `minifactory-store`: `layout` names the ref `refs/minifactory/logs/<SES-ID>`; a write function stores given bytes as one blob in a commit whose tree holds one file named `<SES-ID>.log`, on that ref, with no parent, under the store's lock (DEC-0034), with the actor line of DEC-0032 (the session's role). Writing a ref that already exists is refused (a log is never rewritten). A read function returns the bytes of that file, or none when the ref does not exist. Store tests: write then read, refused second write, absent ref, the actor line.

2. **`run` keeps the log at the end of every session.** After `capture.finish()` and before the session's end is recorded, whatever the ending (exit 0, non-zero, timeout 124, interrupt, a question), `run` reads the log file and stores it with milestone 1. No file, or an empty file: no ref, and that is not an error. A failure to store it is one warning line naming the session and the command that will not find it, and never changes `run`'s exit code. The push at the end of the session sends the ref (check it with an authority in a CLI test). Tests: one per ending kind that the existing stand-in agents reach cheaply (exit 0, non-zero, timeout), the ref holds the same bytes as the file.

3. **`logs` reads the ref when the file is missing.** `logs <ID>` prints from the local file when it exists, else from the ref, else says there is no log as today. `-f` on a session with only the ref prints its last lines and exits 0 (nothing more will be appended here). `--json` adds `"source": "file" | "store"`. Tests: a clone that fetched the refs with `sync` reads the log of a session run in another clone.

4. **Guide.** In `docs/getting-started.md`, next to the session log: the log is kept in the store when the session ends and sent to the authority with `sync`; whatever an agent prints, a secret included, then reaches the authority (DEC-0039). One short paragraph.

## Checklist

- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder.

## Out of scope

- A size limit, a removal command, compression beyond git's.
- The view, the output forms (done in MIS-0062; use its warning and output helpers).
