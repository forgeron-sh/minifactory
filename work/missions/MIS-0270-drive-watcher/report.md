# MIS-0270 report

`start` now loads every drive the role may read under `.minifactory/drives/<scope>-<name>/` (with the drive id added to the name when two would share one), and `minifactory drive watch` keeps them in step with the server until it is stopped. The session comes from `start SES-ID`, `--session`, or the `MINIFACTORY_SESSION` the runner sets; a mission started by hand with none loads no drive. The watcher is `watch.rs`, over a `Link` trait so the tests can stand in for the server; the real link is `client::FilesLink`, one WebSocket that connects when first used and again after it is lost.

How it works. A pass (every 500 ms) lists the drive folders and reads only the files whose size or time changed. A file that differs from the version recorded when it was last in sync starts its quiet time (3 s, `--quiet-ms` hidden for tests); when it has been quiet, it is read again and, if its size or time moved since the pass, the quiet time starts over, so a half-written file is never sent. The quiet files go as one batch, each with the version it started from. The record of each file's version and digest, the `syncId` applied and the conflicts told lives in `.minifactory/sync/<DRV>.json`, so a watcher restarted after being down still knows which files the agent changed. A file the server changed is written only when the disk copy equals the recorded one; otherwise it is left, and the merge happens on the server when the agent's change is sent. After a batch answered `merged` or `conflict` the file is read again from the server, so the agent finds the server's text under the name and its own text in the conflict copy. A conflict goes once to `.minifactory/conflicts.md` and once to the log (stderr, one line); a refused file is listed there with the server's reason and is not sent again until it changes. With the server away nothing blocks: the pass keeps looking, the batch in flight is kept and sent again with the same id, and the attach (load, then a batch with no change to become a holder) is tried again every second. Drives the role may not write are sealed read-only and never sent. `start` never removes `drives/`, `sync/` or `conflicts.md`, so a second start keeps what the agent has not sent.

Large files (the point MIS-0274 left): a file over a page (256 KiB) is sent as `FileUpload` chunks before its batch; the server stages them per connection (64 MiB cap), checks size and hash, and adds the file to the batch with the same id. A delta, an answer or an announcement names a file over a page with `large: true` and no content; the watcher then loads the drive since its `syncId`, which reads the file in chunks, and the load starts again up to three times when a file was replaced between its page and its chunks.

## Checklist, line by line

- A file reaches the server once after the quiet time, a second write restarts it: `cargo test -p minifactory-cli --bin minifactory watch::`, test `a_file_goes_once_after_the_quiet_time_and_a_second_write_restarts_it` (fake clock moved by the test), and `a_file_rewritten_between_two_passes_is_not_sent_half_written`. Through the binary and a real server: `cargo test -p minifactory-cli --test cli watch::`, test `a_file_written_in_the_drive_reaches_the_server_and_a_change_there_reaches_the_disk`.
- A server change to a clean file arrives, to a file with unsent changes it does not overwrite: `a_server_change_to_a_clean_file_arrives_and_to_a_file_with_unsent_changes_does_not_overwrite_it`, `a_restart_keeps_the_changes_not_sent_and_does_not_overwrite_them`, and the CLI test `start_puts_each_readable_drive_under_drives_and_keeps_what_the_agent_wrote_on_a_second_start`.
- A conflict appears in `conflicts.md` and in one log line: `a_conflict_is_written_to_the_conflicts_file_and_to_one_log_line` (and not said twice), and with the real server `a_conflict_is_told_to_the_agent_in_conflicts_md`.
- With the server away the write succeeds and goes on return, in order: `with_the_server_away_a_write_waits_and_goes_in_one_batch_on_return`, `a_batch_whose_answer_was_lost_is_sent_again_with_the_same_id_and_written_once`, and with a TCP proxy that is cut, `with_the_server_cut_the_write_succeeds_and_goes_in_order_when_it_returns`.
- A refused file is listed with its reason and the rest goes: `a_refused_file_is_listed_with_its_reason_and_the_rest_of_the_batch_goes`.
- Large files: `cargo test -p minifactory-server --lib staged` (6 tests: order, hash, missing chunk, disagreeing chunks, cap) and the CLI test `a_file_larger_than_a_message_goes_to_the_server_in_chunks_and_comes_back_whole` (2 MB each way).
- `cargo fmt` done; `cargo clippy -p minifactory-cli -p minifactory-server -p minifactory-protocol --all-targets -- -D warnings` clean. Tests: `minifactory-cli` unit binary 733 passed, `cli` 556 and then 557 with the large file test, `client`, `sync`, `cache`, `load`, `report`, `instructions_version` pass; `minifactory-protocol` passes. Failures that are not this mission's: the tests that need the `duckdb` binary (warehouse, events, checks runs; 16 in the server crate, 3 in the CLI crate) because it is not on PATH here and CI installs it, and `debrief::each_ends_with_the_debrief_in_its_five_fields`, which says `.claude/skills/review-contract/SKILL.md` has no Debrief section (a file this mission does not touch).

## Review round

One pass by a fresh reviewer, nothing blocking, five points fixed in one round: a batch the server refuses whole is dropped and its files listed (it was resent forever), the staging requires whole-page chunks and a size under its cap and leaves nothing behind for a refused chunk, a file from the server is written beside and renamed (the temporary name is skipped by the pass), and a merged file is read again on every pass until it is on disk. Tests: `a_batch_the_server_refuses_whole_is_listed_and_does_not_hold_back_the_drive`, `a_file_cannot_be_spread_over_chunks_smaller_than_a_page`.

## Choices and limits

- Files are found by polling, not by a file watcher library: a drive is capped and a pass reads only changed files, so the tree gains no dependency.
- A file written again between the send and the answer is left dirty and not marked as merged, so its next change merges against the version the watcher knew, not one it has not read.
- `Watcher::unsynced` for `finish` (MIS-0271) is not here: it would be dead code until `finish` uses it.
- The runner does not start the watcher yet (MIS-0272).
- Two sessions that stage a file under the same batch id on one connection would mix; the batch id includes the session, so only a client that reuses ids does.

## Touches

Widened by Ely (2026-12-05 21:43 UTC), now listed in the mission: `client/**`, `main.rs`, the protocol crate's `src/**`, `server/src/sync.rs` and `sync/**`, `writer/files.rs`, `project/pages.rs`.

## Tests removed

None.
