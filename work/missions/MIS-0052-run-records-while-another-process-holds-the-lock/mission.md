+++
id = "MIS-0052"
title = "run writes its heartbeats and its end while another process holds the store lock"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0016", "DEC-0020", "DEC-0034"]
context = ["CLAUDE.md", "work/decisions/DEC-0034-which-writes-take-the-store-lock.md", "work/notebook/NB-0104-run-writes-records-outside-a-writer.md", "crates/minifactory-store/src/lock.rs", "crates/minifactory-store/tests/store/sessions.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/src/run.rs"]
touches = [
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/tests/store/sessions.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
]
drives = []
+++

## Objective

DEC-0034 (accepted) says `Store::append` of one record takes no store lock, and that `run` writes its session's heartbeats and end with it, so a push or a save in progress never holds them up. The code already does this: `Recorder::write` in `crates/minifactory-cli/src/run.rs` calls `Store::append` outside any `Writer`. No test fails if a later change makes one append take the lock (NB-0104). The one existing test near it, `an_agent_that_exits_while_the_store_lock_is_held_ends_exited` in `tests/cli/run_sessions.rs`, checks the end only after the lock is released, so it passes even when the end waits for the lock.

After this mission two tests fail when `Store::append` takes the store lock: a store test that appends to a session while another `Store` holds a `Writer`, and a binary test in which the test process holds the lock while `minifactory run`, a separate process, records several heartbeats and its end. The module comment of `lock.rs` states the rule with DEC-0034. This mission settles NB-0104. It adds tests and one comment; no behaviour changes.

## Scope

**Out of scope.**
- Any change to `crates/minifactory-cli/src/run.rs` or `crates/minifactory-cli/src/session.rs`: other missions edit them in parallel (DEC-0033, DEC-0035, DEC-0036). The comment in `Recorder::write` stays as it is, without a DEC-0034 citation.
- The records of lost sessions. DEC-0034 lists them among `run`'s records "never under the lock", but `Recorder::start` writes them through the `Writer` that allocates the new session. This mission neither tests nor changes that; the gap is reported to the human (see Notes).
- `run` with an authority or with a drive folder present: its pushes and saves take the lock by DEC-0034 and would wait for it. The binary test has no authority and leaves DRV-0001's folder absent, so neither happens.
- A helper binary to hold the lock: the test process itself is the other process (see Notes).
- Changing or removing `an_agent_that_exits_while_the_store_lock_is_held_ends_exited`: it stays unchanged.
- Any change to the code of `lock.rs`, `write.rs` or any other store source file. The temporary edit that shows the tests red is reverted before the commit.

**Accepted risks.**
- The binary test depends on timing: a heartbeat every second, an agent that sleeps 5 seconds, at least 3 heartbeats required while the lock is held, and a hold of at most 10 seconds. A machine so loaded that `run` misses three of five heartbeat periods fails it. Accepted: `an_agent_of_three_seconds_leaves_at_least_two_heartbeats` already relies on the same margin.
- The store test holds the lock from another `Store` value in the same thread, not from another process. Accepted: the lock is a file created exclusively in the repository's common directory, and `holds_lock` belongs to each `Store` value, so a second `Store` meets exactly what another process's `Writer` leaves. The binary test covers the separate process.

**Review focus.**
- A binary test that reads the heartbeats or the end after the lock is released, so it passes when `append` waits for the lock (milestone 2).
- A red demonstration that does not run, or a temporary edit left in place (milestones 1 and 2).
- A store test whose appends go through the `Store` that holds the `Writer`, or through `Writer::append`, which would not test the unlocked path (milestone 1).
- A binary test that restores DRV-0001 or sets an authority, so the end waits for a save or a push that takes the lock (milestone 2).

## Milestones

1. **The store shows that one append takes no lock, and `lock.rs` says why.** In `tests/store/sessions.rs`, one test, with `created`, `heartbeat` and `exited` (exist): SES-0001 is created through store A, then store A takes `Store::writer()` and keeps it; store B, a second `Store::open` of the same repository, appends a heartbeat and then the end of SES-0001 with `Store::append`; each append returns `Ok` and takes less than 2 seconds (the store waits `LOCK_WAIT`, 10 seconds, before it reports a held lock); the history of SES-0001 then holds the creation, the heartbeat and the end; `.git/minifactory.lock` still exists after both appends and is gone once the writer is dropped. The test passes against the code as it is. Red: temporarily make `Store::append` in `crates/minifactory-store/src/write.rs` take `self.lock()` when its `Store` holds none (so `Writer::append` keeps working), run the test, see it fail, revert; put the edit, the command and the failing output in the report. Then the module comment of `lock.rs` states that one append on one ref takes no lock, since its compare-and-swap is enough and a send never sees half of it, and cites DEC-0034; no code line of `lock.rs` changes.

2. **`run` records its heartbeats and its end while the test process holds the lock.** In `tests/cli/run_sessions.rs`, one test, with `sessioned`, `wait_for`, `heartbeats`, `sessions`, `end_of`, `ses` (exist) and `Setup::config_env` (exists in `tests/cli/run.rs`): `minifactory run MIS-0001 coder` is spawned as a child, as in `an_agent_that_exits_while_the_store_lock_is_held_ends_exited`, with `AGENT_MARK`, `AGENT_PAUSE` 5 and `AGENT_EXIT` 5, no authority and DRV-0001's folder absent. Once the mark exists (the session is created before the agent starts), the test process takes `Store::writer()` and keeps it until it reads an end on SES-0001 or until 10 seconds have passed since it took it, whichever comes first, polling the store meanwhile. Read while the writer is still held: at least 3 heartbeats of SES-0001, its end `Exited { code: 5 }`, and `.git/minifactory.lock` present. After the writer is dropped and the child waited for: exit code 5 and empty stderr (no "cannot record" warning). The test passes against the code as it is. Red: with the same temporary edit as milestone 1, run it, see it fail, revert; report the command and the output. If the test cannot pass without a change to `run.rs`, stop and say so in the report.

## Checklist

- [ ] While store A holds a `Writer`, `Store::append` through store B of the same repository writes a heartbeat and the end of SES-0001, each in under 2 seconds, and the history holds the creation, the heartbeat and the end; the lock file exists after both appends and is gone after the writer is dropped. Shown by a store test in `tests/store/sessions.rs` (milestone 1).
- [ ] While the test process holds the store lock through `Store::writer()`, `minifactory run MIS-0001 coder` (heartbeat every second, agent of 5 seconds exiting 5, no authority, no drive folder) records at least 3 heartbeats and its end `Exited { code: 5 }`, both read before the lock is released; `run` then exits 5 with empty stderr. Shown by a binary test in `tests/cli/run_sessions.rs` (milestone 2).
- [ ] With `Store::append` temporarily taking the store lock when its `Store` holds none, both tests above fail; the report shows the edit, the commands and the failing output, and `git diff --stat` at the commit lists no file of `crates/minifactory-store/src/` other than `lock.rs` (milestones 1 and 2).
- [ ] `grep -n "DEC-0034" crates/minifactory-store/src/lock.rs` prints a line of the module comment, which states that one append takes no lock; `git diff crates/minifactory-store/src/lock.rs` changes comment lines only (milestone 1).
- [ ] The existing tests of `tests/store/sessions.rs`, `tests/store/lock.rs`, `tests/store/writer.rs` and `tests/cli/run_sessions.rs` pass unchanged, `an_agent_that_exits_while_the_store_lock_is_held_ends_exited` included (milestones 1 and 2).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0034 is the rule the tests pin; NB-0104 is the note they settle. `lock.rs` shows how the lock is taken: `gix::lock::Marker` creates `minifactory.lock` in the common git directory exclusively, waits up to `LOCK_WAIT` (10 seconds), and `holds_lock` is per `Store` value. `tests/store/sessions.rs` holds the session helpers milestone 1 reuses. `tests/cli/run_sessions.rs` holds the helpers and the existing lock test milestone 2 follows. `run.rs` is read only: `Recorder::start` (creation under a `Writer`, dropped before the spawn), `Recorder::write` (the unlocked append), `Recorder::end` (saves only folders that exist, then writes the end).

**Choices made by the author.**
- How the lock is held from another process: the test process takes `Store::writer()` while `run` runs as a child. The lock is a file, not tied to a process, and `run` is a process of its own, so this is literally another process holding it, through the same acquisition `run` uses. A helper binary or a second child would add a binary target for nothing.
- A store-level test as well: it pins DEC-0034 on `Store::append` itself, fails in seconds with a clear cause, and does not depend on `run`'s timing. A thread-free second `Store` is enough there (see Accepted risks).
- What proves "not held up": the heartbeats and the end are read while the lock is still held. The hold lasts at most 10 seconds, so an append that waited for the lock cannot be counted. Three heartbeats out of about five periods leaves margin under load; the end must be `Exited { code: 5 }` so a default or failed ending does not pass.
- The red: one temporary edit of `Store::append` (lock taken when its `Store` holds none) fails both tests, keeps `Writer::append` working, and stays out of `run.rs`. Both tests pass on the current code, so "fails before the change" does not apply; the temporary edit is the red.
- The lock.rs comment cites DEC-0034, because the decision now carries the rule the comment stated alone.

**Existing code to reuse.** `created`, `heartbeat`, `exited`, `ses` in `tests/store/sessions.rs`; `sessioned`, `wait_for`, `heartbeats`, `sessions`, `end_of`, `ses` in `tests/cli/run_sessions.rs`; `Setup::config_env` and the fake agent's `AGENT_MARK`, `AGENT_PAUSE` and `AGENT_EXIT` in `tests/cli/run.rs` (not in `touches`: use, do not edit). `Repo::store()` in the test commons gives a fresh `Store` for each read.

**Stop conditions.** Stop and say so in the report when:
- either test fails against the current code;
- a test needs a change outside `touches`, `run.rs` included;
- an existing test must change to pass.

**Lost sessions.** DEC-0034's `run` paragraph names the lost sessions among records "never under the lock"; the code writes them under `Recorder::start`'s `Writer`. This mission leaves both as they are; do not stop on it, mention it in the report.

**Notebook.** This mission settles NB-0104.
