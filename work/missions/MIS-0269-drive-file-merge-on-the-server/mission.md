+++
id = "MIS-0269"
title = "Drives: the server holds file versions and merges concurrent changes, keeping both when it cannot"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0117",
  "DEC-0018",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0117-drives-sync-by-themselves-and-a-session-cannot-finish-with-a-conflict.md",
  "crates/minifactory-server/src/blobs.rs",
  "crates/minifactory-model/src/drive.rs",
  "work/missions/MIS-0164-the-client-on-the-cache/report.md",
]
touches = [
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  # Widened by Ely on 2026-12-05 (msg cmsg_01AQRAMNgk9Rom14CVokWNoANdfQr4mJZSt6VnnuDPtsL1).
  "Cargo.lock",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/client/cache.rs",
  "crates/minifactory-cli/src/client/sync.rs",
]
drives = []
+++

## Objective

After this mission a drive on the server is a set of files with versions. A change names the version it started from; the server applies it when the file is unchanged, merges text from the common version when the changes do not overlap, and otherwise keeps both: the server's version under its name and the other as `name.conflict-<session>.<ext>`, with the conflict recorded for the sessions that hold the file. Changes travel as file-level messages beside the entity ones, in batches, with the size cap and the secret refusal of DEC-0018 applied per file. Versions are kept long enough to find a common ancestor.

## Scope

**Out of scope.**
- The client watcher: MIS-0270.
- `finish`: MIS-0271.

**Accepted risks.**
- A merge that is clean for the lines but wrong for the meaning (two edits that each read right). Accepted: the same as any shared folder; the conflict copy exists for the overlapping cases only.

**Review focus.**
- A change applied over a newer version without the merge: milestone 1.
- A conflict copy that is itself conflicted again, without end: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Versions and the merge, tests first.** File versions, the three-way line merge, the conflict copy and its record, the per-file refusals.
2. **The protocol.** File-level batches and the deltas the server sends to the other holders.

## Checklist

- [ ] A change on an unchanged file applies; two non-overlapping text changes merge into one version; two overlapping ones keep the server's file and write `name.conflict-<session>.<ext>`, shown by model tests.
- [ ] A binary file changed twice, and a file deleted by one side and changed by the other, keep both, shown by tests.
- [ ] A file over the cap and a file with a secret are refused with the reason, and the rest of the batch applies, shown by server tests.
- [ ] Two sessions holding a file both receive its conflict in their next delta, shown by a server test.
- [ ] A conflict copy edited and sent again does not produce `name.conflict-...conflict-...`, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: the sync of MIS-0164 and the server drives are merged.
- Name the branch `claude/mis-0269-...` so CI runs `check mission`.
