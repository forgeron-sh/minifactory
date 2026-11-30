# MIS-0060 report

The log of a session is now kept in the store when the session ends, travels with `push` and `sync`, and `logs` reads it when the file is not on this machine (DEC-0039). All four milestones are done.

## What was built

**Milestone 1, the store.** `layout` names `refs/minifactory/logs/<SES-ID>` (`log_ref`, `log_file`, `log_session`). `Store::write_log` stores the bytes as one blob in a parentless commit whose tree holds `<SES-ID>.log`, under the store lock, with the `Written-by:` line of the session's role (DEC-0032). A log already on the ref is refused with `StoreError::Conflict` (expected none, found the head); `Store::read_log` returns the bytes or none. `fetch` accepts a log ref by exact name; any other name under `refs/minifactory/logs/` is a misnamed ref, kept out as before. Tests (`tests/store/logs.rs`, 8): write and read back (bytes with non-UTF-8), empty log, second write refused and ref unchanged, absent ref, actor line for three roles, stale lock stops the write, push then fetch in another clone, misnamed refs refused.

**Milestone 2, `run`.** `Recorder::keep_log` runs inside `Recorder::end`, just after the end is recorded and before the last push, so after `capture.finish()` on every path that launched an agent (exit, non-zero, timeout, interrupt, question, spawn failure). This is not the order the mission gives (before the end); see the first ruling. No file or an empty file: nothing, no warning. A read or store failure is one warning naming the session and `minifactory logs <SES-ID>`, and the exit code is unchanged. The push at the end of the session sends only the session's ref (`push_one`), so when a log was kept `end` asks for a full push (`push_save`), the same push a drive save uses. Tests (`tests/cli/run.rs`): the ref holds the same bytes as the file for exit 0, exit 3 and timeout 124; no output keeps no ref; a file deleted by the agent keeps no ref; a refused write is one warning and exit codes 0 and 3 stay; an authority holds the ref at the same commit and the same bytes after `run`.

**Milestone 3, `logs`.** Local file first, else the ref, else the "no log" failure as before. `-f` with only the ref prints the last lines and exits 0, on a session that has not ended. `--json` carries `"source": "file" | "store"`. Tests (`tests/cli/logs.rs`): read from the store (session and mission id, `-n`), file wins over the ref, `-f`, `--json` source, neither file nor ref, and a clone that ran `sync` reads the log of a session run in another clone (with `source` `store`).

**Milestone 4, guide.** The paragraph next to the session log says the log is kept in the store at the end, sent by `sync`, and that a secret an agent prints reaches the authority. The `logs` row of the command table says the same in a line.

## Rulings

- **The log is kept just after the end is recorded, not before.** The mission puts it before, but the write takes the store lock (DEC-0039, DEC-0034) and DEC-0034, which the mission lists as decided, says the end of a session is never held up by another writer; the existing test `run_records_heartbeats_and_its_end_while_another_process_holds_the_lock` failed with the log first (the end waited ten seconds for the lock). With the end first that test passes. Cost: a reader that sees the end on this machine may not yet see the ref; the file is there, and `logs` reads it first. Elsewhere the end and the log arrive in the same full push.
- **`Named` has no log variant.** `layout::named` is matched without `_` in `crates/minifactory-cli/src/sync.rs`, which is outside the touches, so a new variant would not compile. Logs are recognised by `layout::log_session` instead, and every caller of `named` keeps treating a log as a ref it does not know. Cost if wrong: a later mission that wants the variant edits `sync.rs` and the matches in one go.
- **`--json` `path` is null for a log read from the store.** The key stays, so a reader that expects it does not break. Cost: a script that assumes a string must check.
- **A refused second write is `StoreError::Conflict`, no new variant,** because `error.rs` is outside the touches.
- **A diverged log ref is left to `sync`'s generic report** (no fix line is printed for it, as `sync.rs` knows no log). A log is written once per session, so two clones writing the same session's log needs a copied session id.

## Points outside the mission

- A full push at the end of a session carries every ref, so a ref diverged elsewhere fails the end push as a whole, where the old push of the session's ref alone would have gone through. That is the behaviour of a drive save today; the warning says `minifactory sync` sends the rest. Worth a look if a session with a log and a diverged ref turns out common.
- The local file stays after the log is stored, as DEC-0039 says; nothing removes either.

## Checks

On the final commit: `cargo fmt --all` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace`: 378 (model) + 600 (cli, 1 ignored as before) + 283 + 285 (store) + 3 others, 0 failed. The lock tests (`while_another_process_holds_the_lock` three times, the store `lock::` tests once) pass. No test writes captured output to the runner's stdout or stderr: the new tests read the log through files and refs.
