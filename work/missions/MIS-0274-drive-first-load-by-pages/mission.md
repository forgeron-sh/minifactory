+++
id = "MIS-0274"
title = "Drives: the first load of a drive comes in pages and a file larger than a message crosses in chunks"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0117",
  "DEC-0018",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0117-drives-sync-by-themselves-and-a-session-cannot-finish-with-a-conflict.md",
  "work/missions/MIS-0269-drive-file-merge-on-the-server/report.md",
  "crates/minifactory-server/src/blobs.rs",
]
touches = [
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/**",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

A batch with no `since` answers with every live file of the drive, whole, and the socket carries at most 1 MiB a message: a large drive cannot be loaded, and one file above about 750 KB cannot cross at all (report of MIS-0269). After this mission a first load is a series of pages, each under a size set by the protocol, with a cursor, and a file larger than a page crosses in numbered chunks that the receiver reassembles and checks by hash. The same chunks serve a change sent by the watcher. The drive cap of DEC-0018 still bounds the whole.

## Scope

**Out of scope.**
- The watcher and the use `start` makes of the load: MIS-0270.

**Accepted risks.**
- None.

**Review focus.**
- A page that exceeds the message cap on a drive of many small files: milestone 1.
- A chunked file assembled from a lost or repeated chunk: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Pages and chunks, tests first.** Protocol messages, the server side, the client side that reassembles, and the hash check.

## Checklist

- [x] A drive of 3 MiB in many files loads in several pages, none over the cap, and the client holds every file, shown by a server and client test.
- [x] One file of 5 MiB crosses in chunks and arrives with the same hash, shown by a test; a repeated chunk is ignored and a missing chunk makes the transfer fail with the file named, shown by tests.
- [x] A drive over the cap of DEC-0018 is refused with the reason before any page is sent, shown by a test.
- [x] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [x] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0269 is merged.
- Name the branch `claude/mis-0274-...` so CI runs `check mission`.
