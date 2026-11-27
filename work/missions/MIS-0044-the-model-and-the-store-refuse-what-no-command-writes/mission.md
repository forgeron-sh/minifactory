+++
id = "MIS-0044"
title = "hardening: the model and the store refuse the records, trees and paths that no command writes"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0010", "DEC-0014", "DEC-0016", "DEC-0018", "DEC-0025"]
context = ["CLAUDE.md", "work/decisions/DEC-0010-human-gates-have-one-actor.md", "work/decisions/DEC-0014-cleaning-mission-drives.md", "work/decisions/DEC-0018-drive-size-limits.md", "work/notebook/TRIAGE-2026-11-27.md", "crates/minifactory-store/tests/store/objects.rs", "crates/minifactory-store/tests/store/drives.rs"]
touches = [
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-model/src/role.rs",
  "crates/minifactory-model/src/role/tests.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/tests.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/progress/tests.rs",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/tests.rs",
  "crates/minifactory-model/src/question/tests.rs",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/tests.rs",
  "crates/minifactory-model/src/drive/content.rs",
  "crates/minifactory-model/src/drive/content/tests.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/hash.rs",
  "crates/minifactory-store/tests/store/objects.rs",
  "crates/minifactory-store/tests/store/sessions.rs",
  "crates/minifactory-store/tests/store/drives.rs",
  "crates/minifactory-store/tests/store/clean.rs",
  "crates/minifactory-store/tests/store/diffs.rs",
  "crates/minifactory-store/tests/store/hash.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/tests/cli/roles.rs",
  "crates/minifactory-cli/tests/cli/agents.rs",
  "crates/minifactory-cli/tests/cli/worktree.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
]
drives = []
+++

## Objective

The triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`, group 1) found fourteen open notes where the model or the store accepts a record, a tree or a path that no command writes, so only a library caller, a hand-edited ref or a planted link produces it. The human added NB-0080 with a ruling on 2026-11-27. Each was checked against the code at `63ff5dc`, and again after MIS-0042 and MIS-0043 merged: all fifteen are still open, none is dropped. MIS-0042 added two uses of `HumanForm::Mcp` in `minifactory-cli/src/run.rs`, which milestone 1 now covers.

| Note | What is accepted today | Milestone |
| --- | --- | --- |
| NB-0030 | `Role` parses `human via mcp`, which DEC-0010 removed (`role.rs`, `HumanForm::Mcp`) | 1 |
| NB-0127 | `flow::Hold` is not re-exported by `lib.rs`; `tests/cli/roles.rs` does not list `mission hold` and `mission release` | 1 |
| NB-0003 | `no_library_source_names_the_notebook` (`drive/tests.rs`) scans 8 files listed by hand; `glob.rs`, `question.rs`, `session.rs`, `drive/caps.rs` are not in the list | 2 |
| NB-0043 | `Drive::content_issues` accepts a file and a folder of the same name, and two paths that differ only by case | 2 |
| NB-0068 | a title holding a line break is stored, and `agents` copies it into `AGENTS.md` as two lines | 3 |
| NB-0078 | a session's `host` holding a line break is stored, and printed raw by `list sessions`, `show` and `board` | 3 |
| NB-0081 | `Drive::validate` returns `Ok(())`: a drive record with a zero cap is stored | 3 |
| NB-0126 | `MissionSnapshot::validate` checks the round only: `held` state without a hold, or a hold outside `held`, is stored | 3 |
| NB-0080 | `Session::apply` accepts `SessionEvent::Lost` at a time the session is still `running` by its own last heartbeat | 3 |
| NB-0073 | `Store::append::<Drive>` writes `DriveEvent::Cleaned` on any drive, skipping `Drive::may_clean` | 4 |
| NB-0076 | a `Record::Created` drive with `cleaned` set is stored, cleaned with no `Cleaned` event | 4 |
| NB-0045 | `Store::create_mission_with_drive` accepts any drive the mission names, not only `Drive::for_mission` | 4 |
| NB-0091 | a drive save commit does not record the role that saved it | 4 |
| NB-0044 | `read_folder` (store `drive.rs`) reads the drive folder with `std::fs::metadata`, so a folder that is a symbolic link saves what it points at | 5 |
| NB-0037 | `Store::content_hash` hashes `link/file` through a link to a directory, inside or outside the working tree | 5 |

After this mission, each of these inputs is refused with nothing written, and the inputs the commands do write are still accepted. The observers are the store's public API (`append`, `create_mission_with_drive`, `save_drive`, `drive_changes`, `restore_drive`, `verify_contents`, `content_hash`, `read`), and the binary for `decision propose`, `agents` and the human gates.

## Scope

**Out of scope.**
- A ceiling on `interval_seconds` (the second half of NB-0080): the human ruled on 2026-11-27 that there is none for now.
- A `Lost` end checked in `Session::validate`: a creation is a start (`a_creation_is_a_start` in `tests/store/sessions.rs`), so a `Lost` end reaches a session through the event only, which milestone 3 checks.
- NB-0033 (a verdict that records its fix items) and NB-0039 (keeping the round-3 findings and the actor of each record): DEC-0031 and DEC-0032 decide them, and their own mission carries them out. The coder does not settle them.
- Collapsing `Role::Human(HumanForm)` into a unit variant: it would rewrite every `Role::Human(..)` in three crates for no observable change. `HumanForm` keeps one variant, `Terminal`.
- Escaping text in `shown.rs` or folding titles in `agents.rs`: the model refuses the control characters, so the readers print what they read.
- Control characters in the other free-text fields: a decision's or mission's body, a question's text and answer, a hold's reason (the CLI already refuses a multi-line one), a save message.
- Showing the saving role in `diff`, `drive status` or any other command: milestone 4 records it and reads it back through `Store::drive_history` only.
- Checking a `run` end-to-end save as the session's role through the new record (the line NB-0091 comes from): `run`'s tests belong to MIS-0047's area.
- A `verify` that flags a creation record with `cleaned` set, written by hand with git: the store refuses to write it; reading one back is an accepted risk below.
- Any new `StoreError` variant: the refusals reuse `WrongRecord`, `Invalid`, `DriveContent`, `DriveFolder` and `Unhashable`. MIS-0045 changes `error.rs` in parallel.

**Accepted risks.**
- A drive or a session record already stored with `human via mcp`, a control character in a title or a host, a zero cap, or an inconsistent hold, reads as invalid after this mission, and `verify` names it. No command of this repository writes any of them since DEC-0010.
- A drive already saved with two paths that differ only by case, or a file and a folder of one name, can no longer be restored or saved as it is. The rule applies on every file system because a drive is restored on other clones, which may be case-insensitive.
- A history written with git plumbing, whose creation record holds a drive with `cleaned` set, still reads as cleaned: the store trusts what its own clones wrote (DEC-0006).
- A save written before this mission has no recorded role: `DriveSave::role` reads `None` for it.
- A machine whose host name holds a control character makes `run` refuse to start its session, with the model's error. `run.rs` is touched only to drop `HumanForm::Mcp` from two patterns (milestone 1); its host handling is MIS-0047's area.
- A session history that already holds a `Lost` event written while the session was running reads as before (a read takes the latest snapshot), but `Store::verify` replays it and reports it corrupt. `run` writes `Lost` only for a session `stale` at that time (`launch` in `run.rs`), so none of its histories holds one.

**Review focus.**
- `HumanForm::Mcp` removed while a test still loops over both forms, or a fixture still holds `human via mcp` as a valid role (milestone 1).
- A case or file/folder clash found in a save but missed in a restore of a crafted tree, or the reverse (milestone 2).
- A control character checked in `Session::start` but not in `Session::validate`, so a crafted `Record::Created` through `Store::append` still lands (milestone 3).
- `Lost` refused one second too early or too late around the stale boundary (milestone 3).
- `clean_drive` broken by the refusal of `Cleaned` in `append`, or `Cleaned` still accepted through `Writer::append` (milestone 4).
- A save message holding a line `Saved-by: human` that changes the role read back (milestone 4).
- A symbolic link checked on the last component of a hashed path only, not on the folders between the working tree's root and it (milestone 5).

## Milestones

1. **`human via mcp` is no role, `Hold` is re-exported, and the roles test lists hold and release, tests first.** In `crates/minifactory-model/src/role.rs`, `HumanForm` loses `Mcp`, and `Role::ALL` holds five roles. `"human via mcp".parse::<Role>()` returns `RoleError`, and a drive JSON whose readers hold `"human via mcp"` no longer deserializes (the test in `drive/tests.rs` that serializes that role becomes this refusal). Every use of `HumanForm::Mcp` goes, found by search: `role/tests.rs`, `drive/tests.rs`, `drive/content/tests.rs`, `question/tests.rs`, `session/tests.rs`, `minifactory-cli/src/run.rs` (the patterns `Role::Human(HumanForm::Terminal | HumanForm::Mcp)` in `Models::entry` and in `model_of`, which become `Role::Human(HumanForm::Terminal)`), `minifactory-cli/src/run/tests.rs` (`a_human_role_never_fits`), `minifactory-store/tests/store/diffs.rs`. The literal `"human via mcp"` in `cli/src/actor.rs`, `tests/cli/marker.rs` and `tests/cli/run.rs` stays: those tests check a refusal, which still holds. `lib.rs` re-exports `Hold` with the other `flow` types; existing `minifactory_model::flow::Hold` paths are left as they are. In `tests/cli/roles.rs`, `every_human_gate_is_refused_to_every_agent_role` lists `mission hold <MIS> <reason> --next <command>` and `mission release <MIS>` among its gates, each refused to the four agent roles on one line naming the command and `agent:<role>`, with no ref moved, and each passed by the human afterwards. The setup needs a mission the human may hold and one held; build them with the binary as `tests/cli/held.rs` does (exists, follow it). The unit tests of the parser and of the drive JSON fail before the change.

2. **A drive tree that cannot be written to disk is refused, and the notebook scan reads every library file, tests first.** `ContentIssue` gains one variant, `Clash { path: String, other: String }`, reported by `Drive::content_issues` for two entries when, after `str::to_lowercase` on both paths: they are equal (the same path twice, or two paths that differ only by case), or one is a folder of the other (`a` and `a/b`, `A` and `a/b`). Each clashing pair is reported once. Its arm in `exceeded_caps` (`crates/minifactory-cli/src/drive.rs`) is the `continue` of the other non-cap issues. Unit tests in `drive/content/tests.rs` for each of the three shapes, and for `a/b` with `ab` and `a.md` with `b.md`, which do not clash. Store tests in `tests/store/drives.rs`: a `save_drive` of a folder holding `Notes.md` and `notes.md` is refused with `DriveContent` naming both paths, nothing written; a crafted content tree holding a blob `a` and a tree `a`, built as `a_restore_never_writes_outside_its_destination` builds its trees (exists, reuse), is refused by `restore_drive` before the destination exists, and listed by `verify_contents`. `no_library_source_names_the_notebook` (`drive/tests.rs`) reads every `.rs` file under `crates/minifactory-model/src` at test time, except files named `tests.rs`, files under a `tests` folder, and `drive/caps.rs` (DEC-0018 names the notebook there), and asserts that its list holds `glob.rs`, `question.rs` and `session.rs`.

3. **The model refuses control characters in titles and hosts, a zero cap, an inconsistent hold and a running session marked lost, tests first.** A control character is a `char` for which `char::is_control` is true. `SnapshotIssue` (`progress.rs`) gains `ControlCharacter { entity: EntityId, field: &'static str }`, returned by `validate` for: `Decision::title` (`entity.rs`), `Mission::title` (`MissionSnapshot::validate`, `flow.rs`), `Milestone::title` and `FixItem::title` (`MilestoneSnapshot` and `FixSnapshot`, `progress.rs`), and `Session::host` (`session.rs`); its message names the entity and the field, never the value, so it stays one line. `Session::start` returns a new `SessionError::ControlInHost` for the same host. `Drive::validate` returns a new `SnapshotIssue::DriveZeroCap { drive, cap }` when `caps` holds a zero `bytes` or `files`, with `cap` as `Refusal::ZeroCap` names it. `MissionSnapshot::validate` returns a new `SnapshotIssue::HoldMismatch { mission }` when the state is `Held` and `held` is `None`, when the state is not `Held` and `held` is `Some`, or when `held.from` is `Held`. Unit tests per case in the module's tests, each with a tab, a line feed, a carriage return and U+0085, and the same text with a plain space accepted. Store tests: in `tests/store/objects.rs`, crafted snapshots (`crafted`, exists, reuse) of each case read as `StoreError::Invalid` with the issue; in `tests/store/sessions.rs`, `Store::append` of a `Record::Created` session with host `"evil\nSES-9999  running"` is refused, nothing written. `decision propose` (`crates/minifactory-cli/src/decision.rs`) refuses such a title before it allocates an identifier, as it refuses an empty one: one line, exit 1, no ref or counter moved; a test in `tests/cli/agents.rs` proposes `$'Two\nlines'` and checks that, then that `agents` writes the file it wrote before. `Session::apply` of `SessionEvent::Lost { at }` returns a new `Refusal::SessionRunning { session, at }` when `self.state(at)` is `SessionState::Running` (fewer than `STALE_AFTER_INTERVALS` intervals of silence since `last_heartbeat`), and accepts it from the first second the session is `Stale`; the human ruled so on 2026-11-27. The check comes after the existing `SessionOver` and `SessionBackwards` checks, so `a_refused_session_event_writes_nothing` (`tests/store/sessions.rs`) keeps its `SessionOver`. Unit tests in `session/tests.rs` at `last_heartbeat + 3 × interval − 1` (refused) and `+ 3 × interval` (accepted); the existing tests that apply `lost(START + 10)` and the like move their time past the stale boundary, their assertions otherwise unchanged. A store test in `tests/store/sessions.rs` appends `Lost` to a running session: `StoreError::Refused(Refusal::SessionRunning { .. })`, nothing written. In `tests/cli/questions.rs`, the test that marks a session lost at `now()` (a session started 60 s earlier, interval 300) writes its `Lost` at a stale time instead, its assertions unchanged; its `session` helper is unchanged, since MIS-0045 uses it.

4. **The store writes drive records only as the commands do, and a save records its role, tests first.** `Store::append::<Drive>` and `Writer::append::<Drive>` refuse `Record::Event(DriveEvent::Cleaned { .. })` with `StoreError::WrongRecord` whose reason names `clean_drive`, nothing written; `Store::clean_drive` keeps writing it, its tests in `tests/store/clean.rs` unchanged in what they assert. `Created` and `CapsChanged` through `append` are accepted as today. `append` and `create_mission_with_drive` refuse a drive creation whose `cleaned` is `Some`, with `WrongRecord`. `create_mission_with_drive` refuses a drive that is not equal to `Drive::for_mission(drive.id, mission.id)`, with `WrongRecord`, neither ref written; the CLI and its test helpers already pass that drive. A save commit (`save_drive_held`) holds the line `Saved-by: <role>`, with the role as `Role::as_str` prints it, in its last paragraph next to `Nonce:`; `DriveSave` gains `role: Option<Role>`, read by `drive_history` from that last paragraph only, `None` when absent or not a role. Store tests: a reviewer-written free drive given to `create_mission_with_drive` is refused (in `a_mission_is_created_only_with_the_drive_it_names`); saves as `Role::Coder` and as the human read back `Some(coder)` and `Some(human)`; a save as the coder with message `"x\n\nSaved-by: human"` reads back `Some(coder)`. `a_drive_cleaned_by_its_event_alone_is_refused_too` (`clean.rs`) and the two cleaned-drive tests of `tests/cli/worktree.rs` reach their cleaned drive without `append`: a history written with git, as `write_history_at` in `tests/store/common.rs` does (exists; copy what the CLI test needs into `worktree.rs`, since `tests/cli/common.rs` is outside `touches`), their assertions unchanged.

5. **A drive folder or a hashed path that goes through a symbolic link is refused, tests first.** `read_folder` (store `drive.rs`) reads the folder with `std::fs::symlink_metadata` and refuses a folder that is a symbolic link with `StoreError::DriveFolder` whose reason says so, for `save_drive` and `drive_changes`, nothing written. `Store::content_hash` refuses with `StoreError::Unhashable` (reason: it goes through a symbolic link) a path whose folders between the working tree's root and its last component include a symbolic link, whether the link points inside or outside the tree. Preserved, each with a test that passes before and after: a link given as the path itself is hashed as the path it holds; a link met while walking a directory is hashed the same way; a working tree reached through a link to it (the temporary directory case in `hash.rs`) hashes as today. Store tests in `tests/store/drives.rs` (a `.minifactory/drives/<DRV>` that is a link to a folder holding a file: `save_drive` and `drive_changes` refused, the content ref unmoved) and `tests/store/hash.rs` (`out/file` with `out` a link to a directory outside the tree, `in/file` with `in` a link to `src` inside it), each failing before the change.

## Checklist

- [ ] `"human via mcp"` parsed as a `Role` returns `RoleError`, and a drive JSON with that reader fails to deserialize; `"human"` still parses to `Role::Human(HumanForm::Terminal)`; shown by unit tests in `role/tests.rs` and `drive/tests.rs` that fail before the change.
- [ ] `HumanForm::Mcp` appears nowhere in `crates/`: `grep -rn "HumanForm::Mcp" crates` prints nothing.
- [ ] `minifactory_model::Hold` names `flow::Hold`, shown by a use of it in a test of the model or the CLI that does not compile before the change.
- [ ] `mission hold` and `mission release` are refused to each of `author`, `coder`, `reviewer`, `fixer` on one line naming the command and `agent:<role>`, no ref moved, and passed by the human, in `every_human_gate_is_refused_to_every_agent_role`.
- [ ] `Drive::content_issues` reports `ContentIssue::Clash` for the same path twice, for two paths equal after `to_lowercase`, and for a path that is a folder of another (case-folded), once per pair; and reports nothing for `a/b` with `ab`, shown by unit tests in `drive/content/tests.rs`.
- [ ] `save_drive` of a folder holding `Notes.md` and `notes.md` is refused with `DriveContent` naming both, nothing written; `restore_drive` of a crafted tree holding a blob and a tree both named `a` is refused before the destination exists, and `verify_contents` lists its content ref; shown by store tests in `tests/store/drives.rs`.
- [ ] `no_library_source_names_the_notebook` reads its file list from the directory: it covers `glob.rs`, `question.rs` and `session.rs`, and fails when the exclusion of `drive/caps.rs` is removed (the report shows that run).
- [ ] A control character (tab, line feed, carriage return, U+0085) in a decision, mission, milestone or fix item title, or in a session host, is refused by `validate` with `SnapshotIssue::ControlCharacter`, and the same text with a space is accepted, shown by unit tests per entity; `Session::start` refuses the host with `SessionError::ControlInHost`.
- [ ] A drive with a zero `bytes` or zero `files` cap fails `validate` with `SnapshotIssue::DriveZeroCap`, and a drive with both caps at 1 passes, shown by unit tests in `drive/tests.rs`.
- [ ] `MissionSnapshot::validate` returns `HoldMismatch` for state `Held` with no hold, for a hold on a `Running` snapshot, and for a hold whose `from` is `Held`; a snapshot held by `MissionEvent::Held` from `Running` passes, shown by unit tests in `flow/tests.rs`.
- [ ] `Session::apply` of `Lost` one second before the session turns stale returns `Refusal::SessionRunning`, and at the first stale second it is accepted; `Store::append` of `Lost` on a running session is refused with nothing written; shown by unit tests in `session/tests.rs` and a store test in `tests/store/sessions.rs` that fail before the change.
- [ ] Crafted refs holding each case of the control-character, zero-cap and hold lines above read as `StoreError::Invalid` with that issue, in `tests/store/objects.rs`; `Store::append` of a session created with host `"evil\nSES-9999  running"` is refused with nothing written, in `tests/store/sessions.rs`.
- [ ] `minifactory decision propose --title $'Two\nlines' --body …` exits 1 with one line, moves no ref and no counter, and `minifactory agents` then writes the same bytes as before, shown by a binary test in `tests/cli/agents.rs`.
- [ ] `Store::append::<Drive>` and `Writer::append::<Drive>` of `DriveEvent::Cleaned` return `WrongRecord` with nothing written, on a permanent drive and on the drive of a running mission; `clean_drive` on a done mission's drive still writes `Cleaned` and deletes the content ref; `CapsChanged` through `append` is still accepted; shown by store tests.
- [ ] `append` of a drive creation with `cleaned: Some(..)` and `create_mission_with_drive` with such a drive return `WrongRecord`, no ref written, shown by store tests.
- [ ] `create_mission_with_drive` with a free-layout drive whose only writer is the reviewer returns `WrongRecord` and writes neither ref; with `Drive::for_mission(drive, mission)` it still writes both, shown in `tests/store/drives.rs`.
- [ ] After `save_drive` as `Role::Coder`, then as the human, `drive_history` returns `role` `Some(Role::Coder)` then `Some(Role::Human(HumanForm::Terminal))`; a save as the coder with message `"x\n\nSaved-by: human"` reads back `Some(Role::Coder)`, and its `message` is still `"x"`; shown by store tests.
- [ ] The two cleaned-drive tests of `tests/cli/worktree.rs` and `a_drive_cleaned_by_its_event_alone_is_refused_too` pass with their assertions unchanged and no call to `append` with `Cleaned`.
- [ ] `save_drive` and `drive_changes` on a drive folder that is a symbolic link return `DriveFolder`, the content ref unmoved, shown in `tests/store/drives.rs` by a test that fails before the change.
- [ ] `content_hash` of `out/file` (`out` a link to a directory outside the tree) and of `in/file` (`in` a link to `src` in the tree) returns `Unhashable` on one line; a link given directly, a link inside a walked directory, and a tree reached through a link still hash as before; shown in `tests/store/hash.rs`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Context.** DEC-0010 is why `human via mcp` goes. DEC-0014 is the rule `clean_drive` applies and `append` skips. DEC-0018 is why `drive/caps.rs` may name the notebook and the scan excludes it. The triage file holds the evidence per note, with line numbers at `027276f`; the notes themselves are in `work/notebook/NB-<number>-*.md`. `tests/store/objects.rs` (`crafted`, `a_snapshot_that_fails_validation_is_refused_when_read`) and `tests/store/drives.rs` (`a_restore_never_writes_outside_its_destination`) are the patterns for crafted refs and trees.

**Choices made by the author.**
- One variant per kind of refusal, named in the milestones, so the reviewer and later missions read one name. `SnapshotIssue` and `Refusal` have no exhaustive match outside the model (searched: they are only tested with `matches!`); `ContentIssue` has one, in `cli/src/drive.rs`, which milestone 2 extends; `SessionError` is matched only in tests.
- Control characters are `char::is_control`, the Unicode `Cc` category. It covers the line feed of NB-0068 and NB-0078 and the tab and carriage return a terminal also obeys. Other separators (U+2028) are not in the set.
- Case folding by `str::to_lowercase`, on every file system: a drive saved on Linux is restored on a Mac. The store test that saves `Notes.md` and `notes.md` needs a case-sensitive file system; CI runs on Ubuntu (`.github/workflows/ci.yml`), and the report says where it ran.
- The saving role goes in the commit's last paragraph, where the store already writes `Nonce:`, because a save message is free text and an earlier paragraph is the caller's. Changing `write_commit_of` (`write.rs`) to take the extra line is the coder's choice; `write.rs` is in `touches` for it and for the `append` refusal.
- `decision propose` checks the title before allocating, as it checks an empty title, so a refused title burns no identifier. Mission, milestone and fix item titles are refused by the store when written; an identifier allocated for them may be burnt, as with any store refusal.
- No new `StoreError` variant (see Scope).
- The notebook scan reads files with `std::fs` inside a `#[cfg(test)]` test of `minifactory-model`. The rule "`minifactory-model` does no I/O" is about the library; a list built at compile time cannot see a new file, which is the defect of NB-0003. Say so in a comment on the test.

**Existing code to reuse.** `Refusal::ZeroCap` (`progress.rs`, returned by `Drive::apply` in `drive.rs`) for the cap's name; `write_history_at` (`tests/store/common.rs`) for crafted histories; the gate loop and `refused_to` in `tests/cli/roles.rs`; the hold setup in `tests/cli/held.rs`; `free_drive` and `mission_with_drive` in `tests/store/drives.rs`.

**Parallel work.** Checked against the `touches` of MIS-0045 to MIS-0048 as written on 2026-11-27. MIS-0041, MIS-0042 and MIS-0043 are merged; this mission starts from a base that holds them, and runs first of MIS-0044 to MIS-0048.
- MIS-0045 (store transport) shares `tests/store/clean.rs` (milestone 4 rewrites one test's setup there). It adds no `StoreError` variant. MIS-0045 starts after this mission merges.
- MIS-0046 (CLI readers and drive folders) shares `minifactory-cli/src/drive.rs` (milestone 2: the `Clash` arm of `exceeded_caps`) and `tests/cli/worktree.rs` (milestone 4). MIS-0046 starts after this mission merges.
- MIS-0047 (run, orchestrate, checks) shares `minifactory-cli/src/run.rs` (milestone 1: two patterns). MIS-0047 starts after this mission merges.
- MIS-0048 (run's push of one ref, `drive clean` and `diff`) shares `minifactory-store/src/drive.rs` (`clean_drive`, `drive_history`, `DriveSave`), `minifactory-cli/src/drive.rs`, `minifactory-cli/src/run.rs` and `tests/store/diffs.rs`. It starts last.

**Stop conditions.**
- If removing `HumanForm::Mcp` needs a file outside `touches`, stop and say so in the report.
- If `clean_drive` cannot write `Cleaned` once `append` refuses it without a new public function, stop and say so: the store's public API grows only by `DriveSave::role`.
- If a test helper of `tests/cli/common.rs` must change, stop: it is outside `touches`.
- If any note listed here proves already fixed when you start, say so in the report and skip its lines; do not widen to another note.

**Notes.** This mission settles the fifteen notes of the table; NB-0080 is settled by its first half, with no interval ceiling, as the human ruled. NB-0033 and NB-0039 belong to the missions of DEC-0031 and DEC-0032; the coder does not settle them.
