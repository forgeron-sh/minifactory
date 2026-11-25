+++
id = "MIS-0023"
title = "Drives: each drive records its own size caps, raisable by the human"
status = "ready"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0004", "DEC-0005", "DEC-0010", "DEC-0018"]
context = ["CLAUDE.md", "work/decisions/DEC-0018-drive-size-limits.md", "crates/minifactory-model/src/drive.rs", "crates/minifactory-model/src/drive/content.rs", "crates/minifactory-store/src/drive.rs", "crates/minifactory-cli/src/drive.rs"]
touches = ["crates/minifactory-model/src/drive.rs", "crates/minifactory-model/src/drive/**", "crates/minifactory-model/src/progress.rs", "crates/minifactory-store/src/drive.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-store/tests/store/caps.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-store/tests/store/drives.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/failure.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/diff.rs", "crates/minifactory-cli/src/init.rs", "crates/minifactory-cli/src/notebook.rs", "crates/minifactory-cli/src/shown.rs", "crates/minifactory-cli/tests/cli/caps.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs", "crates/minifactory-cli/tests/cli/drive.rs"]
drives = []
+++

## Objective

The store applies one fixed cap to every drive, 2 MB and 200 files (`DriveLimits::default()` in `crates/minifactory-model/src/drive/content.rs`), which the notebook will exceed. After this mission, per DEC-0018, each drive records its own caps; a new drive gets 10 MB (10,485,760 bytes) and 1,000 files, and the drive named `notebook` 50 MB (52,428,800 bytes) and 10,000 files; a drive created before reads with the defaults of its name; `minifactory drive caps <DRV-ID> --bytes <N> --files <N>`, a human gate, changes them; `show` of a drive prints them; and `save`, `restore`, `diff` and `notebook` check each drive against its own caps.

## Scope

**Out of scope.**
- Saving drives while a session runs (DEC-0020): MIS-0024.
- Caps for anything other than drives.
- A minimum or maximum on the caps the human may set, beyond being positive integers.

**Accepted risks.**
- Lowering a drive's caps below its current content makes its next save refused until the content shrinks or the cap is raised again: the human chose it, and the refusal names the cap and the command.

**Review focus.**
- A path that still uses the fixed default instead of the drive's caps (save, restore's content check, `drive_save_files`, `verify_contents`): milestone 2.
- A drive snapshot written before caps existed reading back unchanged, and equal to its replay: milestone 1.
- An agent role changing caps: milestone 3.

## Milestones

1. **Caps on the drive, tests first.** In the model (exists), a `Drive` records `caps` (bytes and files); `Drive::new` gives 10 MB and 1,000 files, and 50 MB and 10,000 files when the name is `notebook`; a snapshot without the field reads back with the defaults of its name and is written back without it (follow how optional fields are kept elsewhere, for example `Mission::drive`). A `CapsChanged { bytes, files }` event replaces them; zero for either is refused with a `Refusal`. `content_issues` takes the drive's caps. Unit tests written first: the two defaults by name; the old snapshot round trip and replay; the event applied; zero refused.

2. **The store checks each drive against its own caps, tests first.** Every place the store uses `DriveLimits::default()` for a drive's content (`checked_files`, the save path, and any other the code shows) uses that drive's caps; `verify_contents`, which lifts the limits on purpose, stays as it is. Store tests in `tests/store/caps.rs`, written first: a notebook drive accepts a save over 2 MB and 200 files that an ordinary drive refuses; a drive whose caps were raised accepts what it refused before; one whose caps were lowered refuses its next save, naming the cap. Existing tests of `tests/store/drives.rs` that relied on the 2 MB or 200 files values keep their assertions, with their setup sized to the new defaults; each is named in the report.

3. **The `drive caps` command, end to end, tests first.** `minifactory drive caps <DRV-ID> --bytes <N> --files <N>` (either option, or both) appends `CapsChanged` and prints the new caps; it is a human gate: each agent role is refused with the gate's one-line failure and nothing written. `show` of a drive prints its caps in text and JSON. A save refused for a cap names the cap and `minifactory drive caps`. End-to-end tests in `tests/cli/caps.rs`, written first: the defaults shown for a new drive and for a `notebook` drive; caps raised then a save that passes; each agent role refused; a save over the cap refused with the line naming the command.

## Checklist

- [ ] A new drive has 10,485,760 bytes and 1,000 files; a drive named `notebook` has 52,428,800 bytes and 10,000 files; a snapshot without caps reads back with the defaults of its name and equals its replay, shown by unit tests that fail before the change.
- [ ] `CapsChanged` replaces the caps and a zero cap is refused, shown by unit tests.
- [ ] Save, restore and reading a save check the drive's own caps, never the old fixed default, shown by store tests: the notebook accepts over 2 MB and 200 files; raised caps accept; lowered caps refuse naming the cap.
- [ ] `drive caps` changes the caps for the human, prints them, and is refused to each of `author`, `coder`, `reviewer`, `fixer` with nothing written, shown by end-to-end tests.
- [ ] `show` of a drive prints its caps in text and JSON, and a save over a cap names `minifactory drive caps`, shown by end-to-end tests.
- [ ] Preserved behaviour: the existing drive tests pass with their assertions unchanged; setups resized for the new defaults are named in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0018 is the rule. Files: the orchestrator searched the code for the places that use `DriveLimits::default()` and for the exhaustive matches a new `Refusal`, `StoreError` or event variant would break; `touches` lists them, tests included. If the compiler names an exhaustive match outside `touches`, stop and say so in the report.

Choices made by the author:
- The caps live on the drive entity, as an event, so raising one is a logged decision (DEC-0018).
- Defaults by name for old drives rather than a migration: nothing is rewritten.
- 1,000 and 10,000 files are the orchestrator's proposal in DEC-0018, sized to the notebook's one file per note.

If a change is needed outside `touches`, stop and say so in the report.
