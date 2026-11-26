# MIS-0027 fix round 1

Brief: `fix-brief-1.md`, items 1.1 and 1.2. The reviewed head is `661a838`. Final commit `cb3676b`. The commands and outputs are in `notes/fixes/round-1/commands.md`.

## Item 1.1: a push holds the store lock only to read the refs

**What was wrong.** `Store::push` held the store-wide lock for the whole `git push`. When `run`'s push to a slow authority was in progress, the end save waited ten seconds for the lock and failed (REPRO-A). The lock of a push `run` gave up on stayed on disk and blocked every later writer (review 1, note 1).

**What changed (`cb3676b`).**
- `crates/minifactory-store/src/transport.rs`, `push` only. It takes the lock and reads each ref under `refs/minifactory/` with its object id (`snapshot_refspecs`). Under the same lock it leaves out the content ref of every cleaned drive. It then releases the lock and runs `git push --atomic --porcelain` with one `<oid>:<ref>` refspec per ref, without `+`. When there is no ref, it sends nothing and succeeds, as before.
  - The remote still moves every ref or none, refuses a ref that does not move forward, and compares and swaps against the value it advertised. All three are git's own behaviour for these refspecs.
  - A ref that moves during the push is sent by the next push.
- `sync` (`push_locked`) is unchanged. It holds the lock from the fetch to the end of its push.
- `crates/minifactory-cli/src/run.rs`: the warning of a push `run` gave up on no longer tells the user to remove a lock, because none is left. One comment in `Recorder::write` that named the old lock is updated.

**Tests (`5ca0259`), written first.**

| Test | At the reviewed code | At `cb3676b` |
| --- | --- | --- |
| `tests/store/sync.rs` `a_write_does_not_wait_for_a_push_in_progress`: the authority's `receivepack` touches a file, then sleeps 3 s. Once the push has reached it, `Store::writer` plus `allocate` completes in under 1 s while the push is still running | fails: the write waited for the whole push | passes |
| `tests/store/sync.rs` `a_push_sends_the_refs_as_they_were_when_it_began`: a ref written during that push is not on the authority afterwards, and the next push sends it | passes, because the old lock kept the write out until the push ended. It guards the snapshot semantics | passes |
| `tests/cli/run_sessions.rs` `the_end_save_is_made_while_a_long_push_runs` (REPRO-A): `core.sshCommand = "sleep 8; false"`, about 16 s per push. The agent writes the drive file, pauses 2 s and exits 3. Asserts exit 3, `run` under 15 s, the content ref subjects `["DRV-0001: SES-0001 at its end"]`, `Exited { code: 3 }`, no `.git/minifactory.lock` after `run`, and a `minifactory sync` right after whose stderr does not name the lock | fails: "DRV-0001 not saved by SES-0001: …minifactory.lock is held by another writer" | passes |

This settles review 1, note 1: the test above shows no lock is left after `run` gives up on a push.

**Siblings checked.**
- **Other callers of `Store::push`:** `run.rs` is the only one, through the pusher.
- **`sync` and `push_clean`:** both still run under the lock. They are untouched and their tests pass (store sync tests five times).
- **Cleaned content:** still left out, now by omission instead of a negative refspec. `tests/store/clean.rs` passes.
- **No ref to send:** `a_push_with_nothing_to_send_succeeds_and_moves_nothing` passes.

**Side effects checked.**
- **Symbolic refs:** a first version refused a symbolic ref, and four existing store tests that push one failed (`contents::bad_content_pushed_by_a_clone_stops_none_of_its_reads_or_transport` and three in `names.rs`). The old pattern push sent a symbolic ref as the object it leads to. `snapshot_refspecs` now does the same with `follow_to_object`, which does not peel an annotated tag. All 152 store tests pass, with no assertion changed.
- **A ref that cannot be read while listing:** this is now an error before anything is sent. Before, git reported it during the push. No test covers this path, and no existing test changed.

## Item 1.2: a drive save does not wait for the pusher

**What was wrong.** `Recorder::scan` skipped a due save while the pusher was busy. With a heartbeat push every second and a 6 s push, the pusher was never idle, so no save happened while the agent ran (REPRO-B).

**What changed (`cb3676b`).** `scan` saves a due folder whatever the pusher does, then asks for a push. Item 1.1 makes this safe, because a save no longer meets a lock held by a push. `Pusher::busy` is no longer called by `run`. It is kept for the assertion in `a_request_returns_at_once_while_a_push_sleeps`, with `#[cfg_attr(not(test), expect(dead_code, reason = ...))]`, as `session.rs` does for `Ignored::has`. Removing it would remove an assertion.

**Test (`5ca0259`), written first.** `tests/cli/run_sessions.rs` `a_folder_is_saved_while_running_whatever_the_pusher_does` (REPRO-B): `heartbeat_seconds = 1`, `core.sshCommand = "sleep 3; false"` (about 6 s per push). The agent writes the file and lists the content ref nine seconds later. Asserts that the listing holds the file and that the first save is `DRV-0001: SES-0001 while running`. At the reviewed code it fails: the listing is empty. At `cb3676b` it passes.

**Siblings checked.**
- **End save:** REPRO-A above.
- **Save under a reachable authority:** existing `with_an_authority_the_drive_saves_reach_it` and `saved_before_the_end` pass unchanged.

## Decisions

- Heartbeats and the end stay written with `Store::append`, without the lock (review 1, note 2). Now that a push holds the lock only for a read, taking it again would cost little. The brief does not ask for that change, so it stays out of this round.

## Commands on `cb3676b`

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 101, CLI end-to-end 262 passed and 1 ignored, model 236, store 0 and 152, doc tests 0, 1, 2 |
| `cargo test -p minifactory-cli --test cli run`, 5 runs | 78 passed, 1 ignored each run |
| `cargo test -p minifactory-store --test store sync::`, 5 runs | 10 passed each run |

## Commits since the reviewed head

- `f28f523` MIS-0027 review 1: not valid, needs a human (merged)
- `de71a66` and the commits before it on `claude/charming-keller-nq6s5p`: the human's ruling, widened mission, fix brief 1 (merged)
- `5ca0259` MIS-0027 fix round 1 tests
- `cb3676b` MIS-0027 fix round 1: a push holds the store lock only to read the refs
- this commit: fix-round-1.md and notes

## Not done

Nothing from the brief. `report.md` still describes the lock left behind as it was at `661a838`. This file supersedes that section.

## Notebook candidates

- Review 1, note 2 (writes outside a `Writer`) stays as the reviewer wrote it. Item 1.1 makes it cheap to settle either way.
- `Store::push` now fails before sending anything when a ref under `refs/minifactory/` cannot be read. Before, git reported that ref during the push. File `crates/minifactory-store/src/transport.rs`, commit `cb3676b`. It has no test.
