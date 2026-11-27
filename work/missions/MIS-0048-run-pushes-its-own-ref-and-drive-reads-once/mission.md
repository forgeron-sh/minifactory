+++
id = "MIS-0048"
title = "run's heartbeats push the session ref alone, drive clean fetches once, and diff walks a drive's history once"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0014", "DEC-0016", "DEC-0020", "DEC-0034"]
context = ["CLAUDE.md", "work/decisions/DEC-0020-run-saves-drives-when-writing-stops.md", "work/decisions/DEC-0034-which-writes-take-the-store-lock.md", "work/decisions/DEC-0014-cleaning-mission-drives.md", "crates/minifactory-store/src/transport.rs", "crates/minifactory-cli/src/run/push.rs", "crates/minifactory-store/tests/store/sync.rs", "crates/minifactory-cli/tests/cli/run_push.rs"]
touches = [
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/push.rs",
  "crates/minifactory-cli/src/run/push/tests.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/diff.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-store/tests/store/clean.rs",
  "crates/minifactory-store/tests/store/diffs.rs",
  "crates/minifactory-cli/tests/cli/run_push.rs",
  "crates/minifactory-cli/tests/cli/clean.rs",
]
drives = []
+++

## Objective

Three notes, each checked against the code at commit `edabdaa` (MIS-0042 and MIS-0043 merged). None is fixed already.

- NB-0084: `run` pushes with `Store::push` (the closure given to `push::Pusher::spawn` in `Recorder::pusher`, `run.rs`), which sends every ref under `refs/minifactory/` in one atomic push. So a heartbeat also publishes local work never synced, and when any other Minifactory ref has diverged from the authority, every push of the session is refused and `run` warns, though the session ref alone could have moved. The human ruled on 2026-11-27: `run`'s push sends the session's ref alone, through a new store function that pushes one ref.
- NB-0077: `drive clean` with no identifier calls `Store::clean_drive` once per drive (`clean` in `cli/src/drive.rs`). Each call with an authority runs its own fetch (`clean_drive` in store `drive.rs` fetches before `may_clean`), skipped drives included.
- NB-0060: `diff::run` walks the content ref's history once in `drive_history`, then once in each `drive_save_files` call for a save past 0, and checks the readers rule in each `drive_save_files` call.

After this mission a heartbeat moves the session ref on the authority whatever other ref diverged, `drive clean` fetches once, and `diff` walks a drive's history once.

## Scope

**Out of scope.**
- The push after a drive save. DEC-0020 (accepted) says a save "is pushed to the authority when one is configured", and DEC-0034 says a save writes two refs, its content and its record. A push that follows a drive save stays today's `Store::push`; only the pushes that follow session records alone (creation, heartbeats, end) send the session ref alone. See Notes.
- Pushing the `Lost` records `run` writes on other, stale sessions at its start: they are no part of the session's ref, and `sync` sends them.
- NB-0114 (an offline push runs an `ls-remote` when a drive is cleaned): the push of one ref runs none; the full push after a save is unchanged.
- `notebook.rs`, which reads two saves with the same pattern as `diff`. NB-0060 names `diff`; the report may propose `notebook` as a note.
- Changing the signature of `Store::push`, `Store::clean_drive`, `Store::drive_history` or `Store::drive_save_files`. Their callers stay as they are.
- A new `StoreError` variant: an arm would be needed in `failure.rs`, `init.rs`, `read.rs` and `notebook.rs`, outside `touches`.

**Accepted risks.**
- `run`'s session records reach the authority without the decisions, missions or questions they refer to when those were never synced. A reader of the authority sees a session of a mission it may not hold yet. `sync` sends the rest.
- A push after a drive save can still be refused because another ref diverged; `run` warns once, as today, and the next heartbeat moves the session ref alone.
- `drive clean` with no identifier holds the store lock from its one fetch to the last drive's pushes. A `run` saving meanwhile waits for the whole clean. Today each drive holds the lock through its own fetch and two pushes; the total is shorter, and `drive clean` is a human command.

**Review focus.**
- `push_one` sending a ref other than the one asked, or deleting anything on the authority (milestone 1).
- A broken loose session ref sent as a deletion (milestone 1).
- A push requested after a drive save and coalesced with a heartbeat's request that sends the session ref alone, so the save never reaches the authority (milestone 2).
- `drive clean` over several drives, some skipped, running more than one fetch, or cleaning a drive after an error other than `NotCleanable` (milestone 3).
- `drive_read` checking the readers rule after reading anything, or returning a different error than `drive_save_files` for a refused role, a cleaned drive or a save past the last (milestone 4).

## Milestones

1. **The store pushes one entity's ref, tests first.** The store gains `Store::push_one<I: NumberedId>(&self, remote: &str, id: I) -> Result<(), StoreError>` in `transport.rs`. It reads the value of `layout::ref_of(id)` under the store lock (DEC-0034), releases the lock, then runs `git push --atomic --porcelain --end-of-options <remote> <oid>:<ref>`, with no `+`, so a ref that does not move forward on the authority is refused with `StoreError::Rejected` and the reason `push` gives (MIS-0045). It sends no other ref, deletes nothing and runs no `ls-remote`. When the ref does not exist here, it returns `StoreError::Missing` for it and runs no git. When the ref is a broken loose ref (MIS-0045's term), it returns the error MIS-0045 gives `push` for it, naming the ref, and runs no git. Store tests in `tests/store/sync.rs`, written first, with `Authority` and `Pair` (exist): the authority gets the session ref; a decision created here and never pushed is absent from the authority after; a decision diverged between here and the authority leaves the push of a session ref succeeding and the authority's decision unchanged; a session ref behind the authority's gives `Rejected` naming it; a missing ref and a broken loose ref give their errors with the authority's refs unchanged; `push_one("--upload-pack=touch <file>", …)` creates no file.

2. **`run`'s pushes after a session record send the session ref alone, tests first.** The thread of `run/push.rs` (exists) learns, for each request, whether a drive save asked for it. A push started while at least one request since the last start came from a save is today's `Store::push`; any other push is `Store::push_one(authority, <the session id>)`. `Recorder::scan` and `Recorder::end` ask with a save after `save` returns true; `Recorder::write` and the push at the start ask without. Failures are reported as today: one push warning for the session (`push_warning`, exists). Tests written first: a unit test in `run/push/tests.rs` that a save request coalesced with plain requests gives one full push, and plain requests alone give the one-ref push. Through the binary in `tests/cli/run_push.rs`, with `setup` (exists): with DEC-0001 diverged between here and the authority (the pattern of `sync_reports_a_diverged_ref_instead_of_rewriting_it` in `tests/cli/sync.rs`), `run` with an agent paused 3 s and no drive ends with the authority's session ref equal to the local one, the authority's DEC-0001 unchanged, and no push warning (`sync_warnings` is 0); a decision created here before `run` is absent from the authority after it. `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last` passes unchanged, and so do the tests of `tests/cli/run.rs` that read the authority's drive content (`AGENT_SAVED` with `AGENT_AUTHORITY`).

3. **`drive clean` fetches once, tests first.** The store gains `Store::clean_drives(&self, ids: &[DriveId], at: Timestamp, remote: Option<&str>) -> Result<Vec<(DriveId, Result<Option<Head>, StoreError>)>, StoreError>` in `drive.rs`. It takes the store lock once and, with a remote, fetches once (a failed fetch is the outer error). It then applies to each drive, in the order of `ids`, what `clean_drive` applies after its fetch: the eligibility check, the `Cleaned` event as MIS-0044 left its writing, `push_clean`, and the deletion of the content ref. It stops after the first outcome that is an error other than `StoreError::NotCleanable`. `clean_drive` keeps its signature and calls `clean_drives` with one id. `clean` in `cli/src/drive.rs` calls `clean_drives` once; its text, JSON and errors are unchanged, a drive cleaned before an error included. Tests first: in `tests/store/clean.rs`, `clean_drives` over an eligible drive, a permanent drive and another eligible drive cleans the first and the third and gives `NotCleanable` for the second; over an eligible drive, a missing drive and an eligible drive, it cleans the first, gives `Missing` for the second and has no third outcome. In `tests/cli/clean.rs`, `drive clean` with an authority over two eligible drives and one skipped drive shows exactly one `fetch` in `GIT_TRACE`, copying the shape of the private `traced_sync` in `tests/cli/sync.rs`. Every existing test of `tests/cli/clean.rs` and `tests/store/clean.rs` passes unchanged. If `clean_drives` needs a change to `clean_drive`'s signature, stop and say so in the report.

4. **`diff` walks a drive's history once, tests first.** The store gains `Store::drive_read(&self, id: DriveId, role: Role) -> Result<DriveRead<'_>, StoreError>` in `drive.rs`, and `lib.rs` exports `DriveRead`. `drive_read` checks, in this order, that the drive exists, the readers rule and that the drive is not cleaned (as `drive_save_files` does), then walks the history once. `DriveRead::history(&self) -> &[DriveSave]` returns what `drive_history` returns, the saving role of MIS-0044 included. `DriveRead::files(&self, save: usize) -> Result<Vec<(String, Vec<u8>)>, StoreError>` returns what `drive_save_files` returns for that save, save 0 empty and a save past the last `NoSuchSave`, without walking again. `diff::run` reads through `drive_read` only, and maps its errors with the failure function it uses today; every text and JSON of `diff` is unchanged. Tests first, in `tests/store/diffs.rs`: on a drive with three saves, `drive_read` gives the history and the files of each save that `drive_history` and `drive_save_files` give; a refused role, a cleaned drive and save 4 give the errors `drive_save_files` gives. Every test of `tests/cli/diff.rs` passes unchanged.

## Checklist

- [ ] `Store::push_one` of a session moves that ref on the authority and no other: a decision never pushed stays absent there, and a decision diverged there does not make it fail. Shown by store tests in `tests/store/sync.rs` that fail before the change (milestone 1).
- [ ] `Store::push_one` gives `Rejected` naming the ref for a session ref behind the authority's, `Missing` for a ref absent here, the broken-ref error naming the ref for a broken loose ref, and runs nothing for a remote named `--upload-pack=touch <file>`; in each case the authority's refs are unchanged. Shown by store tests in `tests/store/sync.rs` (milestone 1).
- [ ] A save request coalesced with plain requests gives one full push, and plain requests alone give the one-ref push. Shown by a unit test in `run/push/tests.rs` (milestone 2).
- [ ] With DEC-0001 diverged between the clone and the authority, `minifactory run` ends with the authority's session ref equal to the local one, DEC-0001 unchanged on the authority, and no push warning on stderr; a decision created before `run` and never synced is absent from the authority after it. Shown by binary tests in `tests/cli/run_push.rs` that fail before the change (milestone 2).
- [ ] The authority still gets the session's creation, heartbeats and end, and the drive saves of a session: `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last` and the `AGENT_SAVED` tests with `AGENT_AUTHORITY` in `tests/cli/run.rs` pass unchanged (milestone 2).
- [ ] `Store::clean_drives` cleans the eligible drives in order, gives `NotCleanable` for a skipped one and goes on, and stops after `Missing`. Shown by store tests in `tests/store/clean.rs` (milestone 3).
- [ ] `minifactory drive clean` with an authority, over two eligible drives and one skipped drive, runs `git fetch` exactly once, shown in `GIT_TRACE` by a binary test in `tests/cli/clean.rs`; the existing tests of `tests/cli/clean.rs` and `tests/store/clean.rs` pass unchanged (milestone 3).
- [ ] `Store::drive_read` gives the history and files of `drive_history` and `drive_save_files`, and their errors for a refused role, a cleaned drive and a save past the last, shown by store tests in `tests/store/diffs.rs`. `grep -n "drive_history\|drive_save_files" crates/minifactory-cli/src/diff.rs` prints nothing, and the tests of `tests/cli/diff.rs` pass unchanged (milestone 4).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0020 is why a push after a drive save stays full. DEC-0034 says a send takes the store lock while it reads the values it sends, and that `run`'s records take none: `push_one` follows the first rule, and milestone 2 does not touch the second. DEC-0014 is the order `clean_drives` keeps for each drive: the event first, then the deletion here and on the authority. `transport.rs` holds `push`, `snapshot_refspecs`, `fetch_locked` and `push_clean`, which exist; `run/push.rs` is the thread milestone 2 changes. `tests/store/sync.rs` and `tests/cli/run_push.rs` hold the helpers named in the milestones.

**Choices made by the author.**
- NB-0084: the human's ruling says `run`'s push sends the session's ref alone. Read literally, a drive save would no longer reach the authority until `sync`, which contradicts DEC-0020. The author keeps the full push after a save and applies the ruling to every other push, which is what makes a heartbeat independent of a ref diverged elsewhere, the reason given for the ruling. If the human wants the literal reading, DEC-0020 changes first.
- `push_one` takes an entity id, not a ref name, so it cannot be asked for a content ref or a ref outside the layout.
- NB-0077: one lock hold for the whole command. A fetch done once and then a lock per drive would let another clone's clean land between the fetch and a drive's push.
- NB-0060: a value that holds the drive and its history, so `diff` checks the readers rule once and walks once, rather than a call that returns two saves, which `diff`'s `--from` equal to `--to` would make awkward.

**Existing code to reuse.** `snapshot_refspecs`, `fetch_locked`, `push_clean` and `run_git` in `transport.rs`; `content_tree`, `checked_files`, `not_cleaned`, `readers_rule` and `drive` in store `drive.rs`; `push_warning` and `one_line` in `run.rs`; `traced_sync` in `tests/cli/sync.rs` (private: copy its shape). Do not edit `tests/cli/common.rs`, `tests/cli/sync.rs` or `tests/cli/run.rs`, which are outside `touches`.

**Stop conditions.** Stop and say so in the report when:
- MIS-0045 has not merged, so `push` has no broken-ref error to reuse;
- `clean_drives` needs a change to `Store::clean_drive`'s signature;
- the push thread cannot tell a save's request from a record's without a change outside `touches`.

**Notebook.** This mission settles NB-0060, NB-0077 and NB-0084. NB-0114 stays open.

**Parallel work and order.** Checked against the `touches` of MIS-0044 to MIS-0047 as written on 2026-11-27. This mission runs last of MIS-0044 to MIS-0048, from a base that holds the four others.
- MIS-0044 shares store `drive.rs` (it changes `clean_drive`'s writing of `Cleaned`, `drive_history` and `DriveSave`), CLI `drive.rs`, `run.rs` and `tests/store/diffs.rs`; `tests/store/clean.rs` too.
- MIS-0045 shares `transport.rs`, the store's `lib.rs`, `tests/store/sync.rs`, `tests/store/clean.rs` and `tests/cli/run_push.rs`, and gives `push` the reason and the broken-ref error milestone 1 reuses.
- MIS-0046 shares CLI `drive.rs` (`clean`), `diff.rs` (its failure moves into `drive.rs` there) and `tests/cli/clean.rs`.
- MIS-0047 shares `run.rs` (its warnings print at once) and makes the `AGENT_SAVED` tests of `tests/cli/run.rs` wait for the ref, which milestone 2 relies on unchanged.
