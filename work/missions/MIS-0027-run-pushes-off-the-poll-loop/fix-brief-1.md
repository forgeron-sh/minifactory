# MIS-0027 fix brief 1

Mission MIS-0027, reviewed commit `661a838`, round 1 of 3. Review 1 was `not valid, needs a human`. The human ruled on 2026-11-26: the store's push changes, and DEC-0020 stands. The orchestrator wrote this brief from review 1's findings. `touches` is widened in `mission.md`.

Items in working order: 1.1, 1.2.

Keep every existing assertion.

### Item 1.1: a push holds the store lock only to read the refs

- **Blocks because:** DEC-0020 says `run` saves each watched drive at the session's end. With a push that outlasts ten seconds, the end save waits for the store lock that `Store::push` holds for the whole git process, then fails (review 1, finding 1, `notes/review-1/repro.rs`, REPRO-A). The lock of an abandoned push also stays on disk and blocks every later writer (review 1, note 1).
- **Expected:**
  - `Store::push` (`crates/minifactory-store/src/transport.rs`) takes the store-wide lock only while it reads what to send: each local ref under `refs/minifactory/` with its object id, and the cleaned drives' exclusions. It then releases the lock and runs `git push --atomic` with one explicit refspec per ref (`<oid>:<ref>`, no `+`) and the same exclusions.
  - A ref that moves during the push is sent by the next push.
  - The rules of today's push are unchanged: atomic, forward only, compare-and-swap against the advertised value, nothing sent when there is no ref, cleaned content never sent.
  - `sync`, which holds the lock from the fetch to the end of its push, is unchanged.
- **Proof of done, tests written first:**
  - In `tests/store/sync.rs`, while a push to a slow remote runs (a transport that sleeps), a write through the store's `Writer` completes without waiting for the push.
  - The pushed refs equal the values read when the push began.
  - In `tests/cli/run_sessions.rs` (or `run_push.rs`), review 1's REPRO-A becomes a test: a 16 s push, an agent that writes a drive file and exits after 2 s. `run` exits within 15 s, and the content ref holds the save `<SES-ID> at its end`.
  - After `run` gives up on a push, no `minifactory.lock` is left: a `minifactory sync` run right after does not fail on the lock.
- **Scope:** `transport.rs` (`push` only), `tests/store/sync.rs`, `run.rs`, `run_push.rs`, `run_sessions.rs`.

### Item 1.2: a drive save does not wait for the pusher

- **Blocks because:** DEC-0020 says a folder that changed and then stayed unchanged for five seconds is saved. `Recorder::scan` skips the save while the pusher is busy, so a heartbeat push every second leaves no save while the agent runs (review 1, finding 2, REPRO-B).
- **Expected:** once item 1.1 holds, a save no longer meets a lock held by a push. `scan` therefore saves when the folder is due, whatever the pusher is doing, then requests a push.
- **Proof of done, test written first:** REPRO-B as a test. With `heartbeat_seconds = 1` and a 6 s push, a file written and left for five seconds is in the content ref with `<SES-ID> while running` before the agent exits.
- **Scope:** `run.rs`, `run_sessions.rs` or `run_push.rs`.

Notes 1 and 2 of review 1 go to the notebook. Note 1 is settled by item 1.1 if the test above holds; say so in `fix-round-1.md`.

The next reviewer runs the `run` end-to-end tests five times, the store sync tests five times, then the full checks.
