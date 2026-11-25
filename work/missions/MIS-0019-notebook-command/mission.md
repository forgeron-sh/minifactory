+++
id = "MIS-0019"
title = "Missions record their touches; minifactory notebook lists the notes, filtered by a mission on request"
status = "draft"
lane = "light"
difficulty = "medium"
model = "opus"
decided = ["DEC-0004", "DEC-0005", "DEC-0015"]
context = ["CLAUDE.md", "work/decisions/DEC-0005-findings.md", "work/decisions/DEC-0015-the-notebook-filter-is-optional.md", "crates/minifactory-model/src/entity.rs", "crates/minifactory-cli/src/plan.rs", "crates/minifactory-cli/src/diff.rs", "crates/minifactory-cli/src/search.rs"]
touches = ["crates/minifactory-model/src/entity.rs", "crates/minifactory-model/src/entity/tests.rs", "crates/minifactory-model/src/glob.rs", "crates/minifactory-model/src/glob/**", "crates/minifactory-model/src/lib.rs", "crates/minifactory-cli/src/plan.rs", "crates/minifactory-cli/src/notebook.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/tests/cli/notebook.rs", "crates/minifactory-cli/tests/cli/create.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

The notebook is the drive named `notebook` (DEC-0005), one file per finding, but nothing in the CLI lists its notes, and missions do not record the paths they may change, so DEC-0005's filter cannot be computed. After this mission, per DEC-0015, a mission's plan may give `touches`, kept in its snapshot and shown by `show`; and `minifactory notebook [--for <MIS-ID>] [--all]` lists the notes of the notebook drive: every open note by default, only those whose `file` matches the mission's `touches` with `--for`, and fixed and obsolete notes too with `--all`.

## Scope

**Out of scope.**
- Writing notes: reviewers write them in the drive's folder and save it, as today.
- Putting notes into a session's prompt automatically: the prompt template of `run` is the user's; DEC-0015 leaves the choice to it.
- Glob syntax beyond `*` (any characters but `/`) and `**` (any characters, `/` included): no `?`, no classes, no braces.
- Enforcing `touches` on commits: the reviewer checks it, as today.

**Accepted risks.**
- A note's front matter is parsed loosely: a note that cannot be parsed is listed as unreadable with its file name, never dropped, never a failure of the command.

**Review focus.**
- A mission snapshot written before `touches` existed reading back unchanged, and equal to its replay: milestone 1.
- Glob matching at its edges: `*` against a `/`, `**` at the start, middle and end, an exact path: milestone 1.
- A note silently missing from the output (no `file`, unparseable front matter, a status other than the three): milestone 2.

## Milestones

1. **Touches on missions and the glob match, tests first.** `Mission` in `crates/minifactory-model/src/entity.rs` (exists) gains `touches: Vec<String>`, written once at creation; a snapshot without the field reads back with an empty list and is written back without it (follow how `drive` does this, exists). The plan of `mission new --from` (`crates/minifactory-cli/src/plan.rs`, exists) takes an optional `touches = [..]` key, and `show` of a mission prints them (in `read.rs`, one line `touches:` and the JSON field). A pure function in a new module `crates/minifactory-model/src/glob.rs` matches a path against a glob with `*` and `**` as written in Scope. Tests written first: model unit tests for the snapshot round trip with and without touches and the snapshot still equal to the replay; glob unit tests for an exact path, `*` within a segment, `*` not crossing `/`, `**` at the start, middle and end, `**/` matching zero segments, no match; an end-to-end test that a plan with `touches` shows them and one without shows none. Leaves the command to milestone 2.

2. **The `notebook` command, end to end, tests first.** A module `crates/minifactory-cli/src/notebook.rs` reads the last save of the drive named `notebook` through the store, as the caller's role (as `diff` reads a save, exists, reuse it), and parses each file's TOML front matter between `+++` lines for `id`, `status` and `file`. Output, one line per note in path order: id, status, file, and the first line of its text; `--json` carries the same fields. By default only notes whose status is `open`; `--all` adds `fixed` and `obsolete`; a note with another status or none is listed under `unreadable` with its reason, as is a note without front matter. With `--for <MIS-ID>`, only notes whose `file` matches one of the mission's `touches` are kept, unreadable notes are still listed, and a mission with no `touches` gets one line saying so and every note. No drive named `notebook` prints one line saying so and how to create it, and exits 0. A role outside the notebook's readers is refused with one line, as `diff` refuses it. End-to-end tests in `tests/cli/notebook.rs`, through the binary, written first: a notebook with notes of the three statuses and one unparseable note, listed with and without `--all`; `--for` on a mission whose touches match one note; `--for` on a mission without touches; no notebook drive; a reader-restricted notebook refusing a role; nothing written (`state_of`).

## Checklist

- [ ] A mission created from a plan with `touches` keeps them in its snapshot and `show` prints them; a snapshot without `touches` reads back with none and still equals its replay, shown by model unit tests and an end-to-end test that fail before the change.
- [ ] The glob function matches and refuses each case listed in milestone 1, shown by unit tests that fail before the function.
- [ ] `minifactory notebook` with no option lists every open note and nothing else, and `--all` adds the fixed and obsolete ones, shown by an end-to-end test.
- [ ] `--for <MIS-ID>` lists only the notes whose `file` matches the mission's touches; for a mission without touches it says so and lists every open note, shown by end-to-end tests.
- [ ] A note without front matter, without `file` or with an unknown status is listed as unreadable with its reason, in every mode, shown by an end-to-end test.
- [ ] No drive named `notebook` prints one line and exits 0; a role outside the notebook's readers exits 1 with one line, shown by end-to-end tests.
- [ ] Text and `--json` carry the same notes, and `notebook` writes nothing, shown by an end-to-end test comparing `state_of` before and after.
- [ ] Preserved behaviour: the existing tests of `mission new`, `show`, `list` and the store's snapshots pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0015 is the rule; DEC-0005 says what a note is. The note format of this repository (`work/notebook/`, and `.claude/skills/review-mission/references/note-template.md`) is the format to parse: TOML between `+++` lines with `id`, `status`, `file`, then the text. `toml` is already a dependency of the CLI; the model crate parses nothing and does no I/O, so front matter parsing lives in the CLI.

Choices made by the author:
- No filter by default (DEC-0015), open notes by default: closed notes are history.
- A hand-written glob matcher in the model rather than a crate: two wildcards are enough, and the model stays free of dependencies.
- Unreadable notes are always listed: a silently dropped finding is the failure DEC-0005 warns about.

If a change is needed outside `touches`, stop and say so in the report.
