# MIS-0052 review

**Reviewed head:** 0cfdce938b2d6f65c5dcbc08f0a5ad0a45eb4a65 (base c92ea7d). Lane: full.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 290, 412 (1 ignored), 270, 0, 248, 0, 1 and 2 tests pass; none fail.
- Both new tests, five runs in a row at the head: store test 0.02-0.04 s, binary test 5.13-5.28 s, all pass.

## Checklist

| Line | Covering test or command | Result |
| --- | --- | --- |
| Store append under another store's `Writer`, lock file kept then gone | `an_append_while_another_store_holds_the_lock_is_not_held_up` (appends go through `other`, a second `Store`, with `Store::append`) | passes; timing and lock-file asserts read |
| `run` records 3+ heartbeats and `Exited { code: 5 }` while the lock is held, exit 5, empty stderr | `run_records_heartbeats_and_its_end_while_another_process_holds_the_lock` (reads taken before `drop(writer)`; no authority, no drive folder) | passes |
| Both fail with `append` locking | my own red, below | both fail |
| `lock.rs` cites DEC-0034, comment only | `git diff` shows 4 added `//!` lines; `grep -n DEC-0034` hits line 6 | holds |
| Existing tests unchanged | diff only adds lines; workspace run green | holds |
| fmt, clippy, tests | above | holds |
| Report maps lines to proofs | report.md | holds |

## Red, reproduced (full lane, steps 1, 2, 5)

In a worktree outside the repository with its own `CARGO_TARGET_DIR`, at 0cfdce9, I inserted before `append_unchecked` in `Store::append`: `let _red = if self.holds_lock.get() { None } else { Some(self.lock()?) };`.

- Store test: `Err(Locked { file: ".../.git/minifactory.lock" })` at `tests/store/sessions.rs:364`, after 10.13 s.
- Binary test: `0 heartbeats while the lock was held` at `run_sessions.rs:1377`, after 10.26 s.

The worktree was removed; nothing of this edit is in the branch. Both tests pass on the unedited code, so the mission's red is this edit, as the mission says.

## What I tried to break

- A test that reads after release: the binary test reads `beats`, `end` and `lock_held` before `drop(writer)`. The red shows it fails when the end would have to wait.
- A store test through the holder or `Writer::append`: appends use `other`, never `holder`. Not found.
- Binary test with authority or DRV-0001 restored: it uses `sessioned()` with no authority and does not create the folder. Not found.
- Public API bypass (step 4): the test-visible path is `Store::append` only; no new API.

## Process checks

- Tests committed first (20c44bb), then the `lock.rs` comment (ea00700), then the report. The tests commit compiles alone (it touches test files only).
- Every changed file is inside `touches`; `run.rs`, `session.rs` and every store source file other than `lock.rs` are untouched. No dependency added. No existing assertion changed.
- Report says the `lock.rs` comment adds "three lines"; it adds four with the blank `//!` line. Not worth a chore.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0052 review 1, finding 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "0cfdce9"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

DEC-0034 lists the records of lost sessions among `run`'s records "never under the lock", but `Recorder::start` writes them through the `Writer` that allocates the new session, so a lost-session record waits for another process's lock. The mission names this gap and leaves it; no test pins either behaviour.

A later mission would either align the decision with the code or move the write out of the writer, with a test like the two added here; small.
```

## Notebook upkeep

- NB-0104 (run writes records outside a writer): propose `fixed`, by 20c44bb (tests) and ea00700 (`lock.rs` comment).
