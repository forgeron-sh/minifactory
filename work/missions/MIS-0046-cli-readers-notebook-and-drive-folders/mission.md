+++
id = "MIS-0046"
title = "hardening: one stray-collecting reader, the notebook's fences and unreadable drives, drive status on a cleaned drive, one restore for drive restore and worktree, and the caps fix for a save read over its caps"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0005", "DEC-0014", "DEC-0022"]
context = ["CLAUDE.md", "work/decisions/DEC-0014-cleaning-mission-drives.md", "work/decisions/DEC-0022-a-worktree-and-a-branch-per-mission.md", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/notebook.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/worktree.rs"]
touches = ["crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/search.rs", "crates/minifactory-cli/src/agents.rs", "crates/minifactory-cli/src/notebook.rs", "crates/minifactory-cli/src/diff.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/worktree.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/src/merge/tests.rs", "crates/minifactory-cli/tests/cli/search.rs", "crates/minifactory-cli/tests/cli/notebook.rs", "crates/minifactory-cli/tests/cli/clean.rs", "crates/minifactory-cli/tests/cli/worktree.rs", "crates/minifactory-cli/tests/cli/pipe.rs", "crates/minifactory-cli/tests/cli/caps.rs"]
drives = []
+++

## Objective

Triage group 3 of `work/notebook/TRIAGE-2026-11-27.md` left twelve small notes on the CLI's readers and drive folders, each checked against the code at `63ff5dc` and again after MIS-0042 and MIS-0043 merged. The human added NB-0082 with a ruling on 2026-11-27. Today:
- the loop that lists one kind, reads each entity and collects strays exists three times: `read.rs` `listed`, `search.rs` `searched`, `agents.rs` `decisions` (NB-0056, NB-0067);
- `search` splits a body on `\n` and `\r\n` but not on a lone `\r`, which its own query check calls a line break, so a hit can print a raw `\r` (NB-0055);
- `notebook` reads a note whose opening `+++` has trailing spaces, or follows a byte order mark, as having no front matter (NB-0070); when the notebook drive cannot be read it says "no drive named notebook" and advises creating a second one (NB-0071); its failure match is a copy of `diff.rs`'s (NB-0072);
- `drive status` on a cleaned drive does not say it was cleaned (NB-0075);
- a save over the drive's caps of today, after the human lowered them, is refused by `drive restore`, `worktree`, `diff` and `notebook` with the fix `minifactory show <DRV>`, which cannot help; `drive save` already names `minifactory drive caps` (NB-0082);
- `worktree` repeats the restore of `drive restore` (NB-0109) and keeps a drive folder left without its marker, whatever it holds (NB-0108);
- three test-side notes: the help test checks fragments only (NB-0063), `pipe.rs` needs `sh` but is not gated on unix (NB-0064), `merge.rs` keeps a test-only import for `merge/tests.rs` (NB-0115).

After this mission, each of these is fixed as the milestones state, with no other change of output.

## Scope

**Out of scope.**
- NB-0060 (one history walk for `diff`) and NB-0077 (one fetch for `drive clean`): both are changes to `minifactory-store/src/drive.rs`. MIS-0048 takes them, after this mission.
- NB-0069 (`digest`'s blank lines): obsolete by the human's ruling.
- Reading a save by the caps of its own time: the human ruled on 2026-11-27 that a save over today's caps stays refused; only its fix changes.
- A fix for a content ref over its caps in `list drives` (`verify_contents`): a listing reports strays with a reason and no fix.
- `inbox.rs`'s own reading loop: it reports a stray as `<id>: <error>`, keeps each entry's head, and feeds `view`; moving it would change `inbox` and `view` output.
- A lone `\r` in `show`, in the store or in any command but `search`: NB-0055 is about `search`, whose query check already calls `\r` a line break.
- The extra stray line NB-0056 records for a stray question ref in a default `search`: consistent with the other default kinds, unchanged.
- `drive status` of a folder that has no marker (it compares with nothing, as today).
- `tests/cli/main.rs`: the unix gate of NB-0064 is an inner attribute in `pipe.rs`, so the module list is not touched.

**Accepted risks.**
- A drive folder in a worktree that has no marker but holds exactly the last save (a crash between the restore's rename and its marker) is kept with a warning, not repaired: it cannot be told from a human's own folder without a comparison this mission does not add. The warning names the fix.
- `notebook` uses the readable drive named `notebook` with the lowest identifier even when another drive cannot be read, though that one might also be named `notebook`: `list drives` reports it.
- The full help text in `pipe.rs` must be updated by any later mission that changes `decision --help`: that is the point of the test.

**Review focus.**
- A stray, a vanished entity or an unreadable entity reported differently by `list`, `search` or `agents` after the move (milestone 1).
- A body with `\r\n` line breaks whose hit line numbers change (milestone 1).
- `notebook` still advising to create a notebook while a drive cannot be read (milestone 2).
- `worktree` overwriting a folder that holds an entry (milestone 3).
- A failure text of `diff`, `notebook`, `drive restore` or `worktree` that changed other than by the over-cap fix, or an over-cap refusal among them that still gives `minifactory show` alone (milestones 2 and 3).

## Milestones

1. **One stray-collecting reader for `list`, `search` and `agents`, and `search` splits a lone `\r`, tests first.** `listed` in `read.rs` (exists) becomes `pub(crate)` and returns, for one kind, the snapshots in identifier order and the strays as `(reference, reason)` pairs, with today's rules: listing strays with `shown::stray_reason`, an entity whose read error `is_about_content` pushed as a stray under `layout::ref_of`, `Ok(None)` skipped, any other error failing with `shown::unreadable`. `list` maps its snapshots to rows; `search.rs` `searched` and `agents.rs` `decisions` call it and keep no loop of their own. Only `listed` and its use in `list` change in `read.rs`. `search::hits` (exists) splits on `\r\n`, `\n` and a lone `\r`, so no hit text holds `\r`; a body with `\r\n` breaks keeps its line numbers. Tests first: unit tests in `search.rs` for a body `a\rb` and one `a\r\nb\nc`, and an end-to-end test in `tests/cli/search.rs` with a decision body holding a lone `\r` (two hits, lines 1 and 2, no `\r` in text or JSON). The existing stray tests of `tests/cli/read.rs`, `tests/cli/search.rs` and `tests/cli/agents.rs` pass unchanged.

2. **`notebook` reads both fences alike, refuses to advise a second notebook, and shares its failure with `diff`, tests first.** In `notebook.rs` `split` (exists): one leading UTF-8 byte order mark is dropped, and the opening line is accepted when it is `+++` followed only by spaces or tabs, as the closing line already is; any other first line keeps today's reason. In `find` (exists): when no readable drive is named `notebook` and at least one drive in the listing cannot be read (any read error), `notebook` exits 1 with one line naming the first such drive and the fix `minifactory list drives`, and prints no `drive create` advice; a readable notebook is used as today even when another drive cannot be read. The `StoreError` match of `notebook.rs` `failure` and `diff.rs` `failure` moves to one function in `drive.rs`, beside `cleaned` (exists), that both call; every text either command prints is unchanged (milestone 3 changes one fix, for a save over its caps). Tests first: unit tests of `split` for `+++  \n`, `\u{feff}+++\n` and `\u{feff}+++ \r\n`; end-to-end in `tests/cli/notebook.rs`: a note with a byte order mark listed as open; an unparseable drive ref (as `tests/cli/agents.rs` makes one for a decision) with no other drive gives the one-line failure; the same ref beside a readable notebook lists its notes.

3. **`drive status` names a clean, and `drive restore` and `worktree` share one restore, tests first.** `drive status` (exists in `drive.rs`), after its readers check and before looking at the folder, on a cleaned drive exits 0 with the one line `<DRV> was cleaned on <UTC time>: its content is gone for good (DEC-0014); its folder is not compared`, whatever the folder holds or whether it exists, and JSON `{"id", "cleaned"}`; a drive not cleaned keeps today's line and JSON with `"cleaned": null` added. One `pub(crate)` function in `drive.rs` restores a drive's folder in a given store's working tree, read-only when the role may not save it, and writes its marker; `drive restore` and `worktree`'s `addition` call it, each keeping its own checks and failure texts. In `worktree`, a drive folder that exists with no marker file: when it has no entry at all, it is restored (`"restored": true`); when it has any entry, it is kept, its line unchanged, plus a warning naming the drive, its folder and "no restore marker". Tests first, in `tests/cli/clean.rs` (status before and after a clean, with and without a folder) and `tests/cli/worktree.rs` (the two marker-less cases, made by removing `.minifactory/heads/<DRV>` in the worktree); `a_second_add_leaves_a_file_written_in_a_drive_folder_in_place` passes unchanged. When reading a save fails with `StoreError::DriveContent` and `exceeded_caps` (exists in `drive.rs`, reuse) gives at least one option for its issues, `drive restore`, `worktree`, `diff` and `notebook` keep the refusal, its `what` and its error text, and give the fix `the human raises the cap with minifactory drive caps <DRV> <options>, then runs this command again`, with the options joined by a space as `save_failure` joins them; a `DriveContent` with no cap issue keeps today's fix. Tests first, in `tests/cli/caps.rs`: a drive saved with 11 bytes, then its cap lowered to 10 with `drive caps`; `drive restore`, `diff` and `notebook` (on a notebook drive lowered the same way) each exit 1 with one line holding `over the cap of 10` and `minifactory drive caps DRV-0001 --bytes`, no ref moved, and after the cap is raised back each succeeds; in `tests/cli/worktree.rs`, the same lowered cap on a mission's drive gives the same fix for `worktree`.

4. **The help test reads the whole text, `pipe.rs` runs on unix only, and `merge.rs` loses its test import.** `help_with_both_streams_open_exits_0_and_prints_the_help` (exists in `tests/cli/pipe.rs`) asserts that stdout equals the full text of `decision --help`, written in the test as a constant copied from the binary built at the mission's base commit, and an empty stderr. `pipe.rs` starts with `#![cfg(unix)]` and a comment saying its tests spawn `sh`. `merge/tests.rs` imports `std::path::Path` itself, and `merge.rs` drops its `#[cfg(test)] use std::path::Path;`. The coder shows the help test failing on a one-character change to the constant, then reverts it, and names the output in the report.

## Checklist

- [ ] `list`, `search` and `agents` read entities through the one `read::listed`, and `search.rs` and `agents.rs` hold no `store.list` loop of their own, shown by reading the diff and by the existing stray tests of `tests/cli/read.rs`, `tests/cli/search.rs` and `tests/cli/agents.rs` passing with their assertions unchanged.
- [ ] `search` on a body holding a lone `\r` gives one hit per side, with lines 1 and 2 and no `\r` in text or JSON; a body with `\r\n` breaks keeps its line numbers, shown by unit tests in `search.rs` and a binary test in `tests/cli/search.rs` that fail before the change.
- [ ] `notebook` lists as readable a note whose opening `+++` has trailing spaces or tabs, or follows a byte order mark, with CRLF or LF; a file without an opening fence keeps its reason, shown by unit tests of `split` and a binary test that fail before the change.
- [ ] With no readable drive named `notebook` and one drive whose ref cannot be read, `notebook` exits 1 with one line naming that drive and `minifactory list drives`, and no `drive create` advice; with a readable notebook beside it, the notes are listed as before, shown by binary tests in `tests/cli/notebook.rs`, the first failing before the change.
- [ ] `diff.rs` and `notebook.rs` hold no `StoreError` match of their own: one function in `drive.rs` holds it, and the existing failure tests of `tests/cli/diff.rs`, `tests/cli/notebook.rs` and `tests/cli/clean.rs` pass with their assertions unchanged.
- [ ] `drive status` on a cleaned drive exits 0 with the line of milestone 3 and JSON `cleaned` set to the time, with and without its folder; on a drive not cleaned its line is unchanged and its JSON has `"cleaned": null`, shown by binary tests in `tests/cli/clean.rs` that fail before the change.
- [ ] `worktree` restores a drive folder that exists with no marker and no entry, and keeps one with no marker and an entry, its files byte for byte, with a warning naming the drive and "no restore marker"; a folder with a marker is kept as before, shown by binary tests in `tests/cli/worktree.rs` that fail before the change and by `a_second_add_leaves_a_file_written_in_a_drive_folder_in_place` unchanged.
- [ ] A save over its drive's lowered caps is refused by `drive restore`, `worktree`, `diff` and `notebook` with one line holding the cap and `minifactory drive caps <DRV> --bytes` (or `--files`), no ref moved, and each succeeds once the cap is raised back, shown by binary tests in `tests/cli/caps.rs` and `tests/cli/worktree.rs` that fail before the change.
- [ ] `drive restore` and `worktree` call one restore function in `drive.rs`, and the existing tests of `tests/cli/drive.rs`, `tests/cli/worktree.rs` and `tests/cli/clean.rs` pass with their assertions unchanged, shown by the test run.
- [ ] The help test compares the whole `decision --help` text and fails on a one-character change to its constant, shown by the scratch output in the report; `pipe.rs` begins with `#![cfg(unix)]`; `merge.rs` has no `cfg(test)` import, shown by reading the diff.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0014 is the clean and the line a cleaned drive gives; DEC-0022 is the worktree and why its drive folders are restored through a store opened in it.
- `read.rs`, `notebook.rs`, `drive.rs` and `worktree.rs` are where most of the change lands. The notebook notes themselves are summed up in the Objective; read one only if a line above is unclear.

**Choices made by the author.**
- The shared reader lives in `read.rs`, not `shown.rs` as NB-0056 suggests: `read.rs` must change anyway, and `shown.rs` stays out of `touches`.
- `search` alone treats a lone `\r` as a line break, because its query check already does; other commands print bodies as written.
- `drive status` on a cleaned drive exits 0: it reports a state, unlike `restore`, which cannot act.
- A marker-less folder is restored only when it has no entry, so no file is ever overwritten; the restore already writes through a staging folder, so the only half-done state left is a folder without a marker.
- NB-0060 and NB-0077 left out to keep the lane `light` and the store untouched.
- NB-0082: one fix text for the four readers, "then runs this command again", rather than a command per reader, so that the shared failure of milestone 2 and the shared restore of milestone 3 carry it without the command's name.

**Existing code to reuse.** `shown::stray_reason`, `shown::unreadable`, `minifactory_store::layout::ref_of`, `drive::cleaned`, `drive::record`, `drive::marker`, `Store::restore_drive`, `crate::time::utc`: all exist. The unparseable-ref pattern of `tests/cli/agents.rs` (a `commit-tree` with no entity, then `update-ref`) exists, reuse it for a drive ref.

**Stop conditions.**
- If a change is needed outside `touches`, stop and say so.
- If keeping a failure text unchanged makes the shared failure function take more than the command's words, its `what` and its fixes, stop and say so with the texts that differ.

**Notebook.** NB-0055, NB-0056, NB-0063, NB-0064, NB-0067, NB-0070, NB-0071, NB-0072, NB-0075, NB-0082, NB-0108, NB-0109 and NB-0115 are settled here; the reviewer proposes them fixed. NB-0060 and NB-0077 are MIS-0048's and are not settled here.

**Parallel work and order.** Checked against the `touches` of MIS-0044 to MIS-0048 as written on 2026-11-27.
- MIS-0042 and MIS-0043 are merged. MIS-0043 split `board` and `show` in `read.rs`; `listed` and `list` are as the Objective describes them. This mission does not touch `tests/cli/main.rs`, `cli.rs` or `main.rs`.
- MIS-0044 (model and store refusals) shares `minifactory-cli/src/drive.rs` (it adds the `Clash` arm to `exceeded_caps`, which milestone 3 reuses) and `tests/cli/worktree.rs`. This mission starts after MIS-0044 merges.
- MIS-0045 (store transport): no file in common. It may run at the same time.
- MIS-0047 (run, orchestrate, checks) shares `merge.rs` and `merge/tests.rs`, where it adds `Lost` arms and milestone 4 here moves one import. This mission merges first.
- MIS-0048 (one fetch for `drive clean`, one history walk for `diff`, run's push of one ref) shares `minifactory-cli/src/drive.rs` (`clean`), `diff.rs` (`run`) and `tests/cli/clean.rs`. It starts after this mission merges.
