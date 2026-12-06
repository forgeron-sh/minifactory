# MIS-0274 report

## What was built

**Protocol** (`pages.rs`). `ClientMessage::FilesPage(FilesRequest)` answers with `ServerMessage::FilesPage(FilesPage)`: the files after a cursor (`after`, the last path of the previous page), in path order, with `since` as in a batch. A page holds at most `PAGE_BYTES` (256 KiB) of content, each entry costing `ENTRY_COST` more so a drive of many empty files still fills pages, and always at least one entry so a load makes progress. A file larger than a page is not in the page: `LargeFile` names it with its size, its number of chunks and its SHA-256, and `ClientMessage::FileChunk(ChunkRequest)` answers with `ServerMessage::FileChunk(FileChunk)`, one numbered chunk of `PAGE_BYTES`. `Transfer` reassembles: a repeated chunk is ignored, a chunk of another file or version or past the count is refused, a missing chunk fails the transfer naming the file and the index, and a hash that does not match fails it naming the file. The conflicts after `since` come on the last page.

**Server** (`project/pages.rs`). `Project::files_page` and `Project::file_chunk` are reads on the readers' connections, so they never wait for the writer and take no `syncId`. Both check the human gate and that the actor may read the drive. A drive over its caps (DEC-0018) is refused with the reason before any page. The two messages are handled in `sync.rs`.

**Client** (`client/load.rs`). `load_drive` asks for pages until `next` is none, fetches each large file's chunks through `Transfer`, and returns the files, the conflicts, the first page's `syncId` (the `since` for catching up on what changed during the load) and the page count. The transport is the `Remote` trait, so the sync thread of MIS-0270 and the tests use the same loader. A server that sends the same page again is an error instead of a loop.

## Dependencies

`sha2` 0.11 in `minifactory-protocol`: the SHA-256 that checks a file reassembled from chunks. MIT or Apache-2.0, already a dependency of the server and the events crate.

## Touches widened (authorized by Ely, 2026-12-05 21:43 UTC)

- `Cargo.lock` (the `sha2` dependency of the protocol crate), now listed in the mission's touches.
- `ServerMessage` is matched exhaustively in `client/cache.rs` and `client/sync.rs`: one arm each, so the new messages are ignored there until the watcher reads them.

## Checklist

- A drive of 3 MiB in many files loads in several pages, none over the cap: server `a_drive_of_three_mebibytes_in_many_files_loads_in_pages_none_over_the_cap` (every page under 700 KiB as JSON and 256 KiB of content) and client `the_client_loads_three_mebibytes_in_many_files_and_one_of_five_in_chunks`.
- A file of 5 MiB crosses in chunks with the same hash: server `a_file_of_five_mebibytes_crosses_in_chunks_with_the_same_hash`; a repeated chunk is ignored and a missing chunk fails with the file named: protocol `chunks_reassemble_to_the_same_hash_and_a_repeated_chunk_is_ignored`, `a_missing_chunk_fails_the_transfer_and_names_the_file`, `a_chunk_that_changed_on_the_way_fails_the_hash_and_a_foreign_chunk_is_refused`, and client `a_chunk_that_never_arrives_fails_the_load_and_names_the_file`.
- A drive over its caps is refused with the reason before any page: server `a_drive_over_its_caps_is_refused_before_any_page`.
- Review round: one pass, one fix: the cost of a page entry counts the length of its path (test `a_page_of_files_with_long_paths_stays_under_the_message_cap`).
- Gates: `cargo fmt`; `cargo clippy -p minifactory-protocol -p minifactory-server -p minifactory-cli --all-targets -- -D warnings` clean; `cargo test -p minifactory-protocol`: 7 passed; `cargo test -p minifactory-server --test server -- files:: pages:: sync::`: 27 passed; `cargo test -p minifactory-cli --test load --test sync --test client`: 2, 14 and 13 passed.

## Tests removed

None.

## Limits and follow-ups

- The upload side is not wired: the chunk and `Transfer` shapes are reusable for a change sent by the watcher, but a `FilesBatch` still carries a file whole, so a file above about 750 KB cannot be sent yet. MIS-0270 needs a chunked upload (a staged chunk message and an assembled change) before the watcher can send large files.
- A page is not a snapshot: files that change during a load are caught up with `since` set to the first page's `syncId`, then a batch with no change to become a holder.
- A conflict list is not paged; it is small beside the files.
- A chunk of a file replaced between its page and its chunk request is refused as not found and the load fails; MIS-0270 should retry the load.
