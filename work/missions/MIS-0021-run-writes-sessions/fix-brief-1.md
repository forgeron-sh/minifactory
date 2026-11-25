# MIS-0021 fix brief 1

Mission MIS-0021, reviewed commit `dae99e1`, round 1 of 3.

Items in working order: 1.1.

Everything not listed here is a note in the notebook (see `review.md`, "Notebook candidates") and is not to be touched in this round.

Keep every existing assertion.

### Item 1.1: Do not charge the time spent recording the session to the agent

- **Blocks because:** the checklist line "with an unreachable authority, the agent runs to its end, `run` returns its code" is false. The Objective says "a failed push never stops the agent".
- **Evidence:** at `dae99e1`, an ssh authority whose transport waits and then fails (`git config core.sshCommand "sleep 4; false"`), `heartbeat_seconds = 1`, an agent that sleeps 2 s and exits 5, `minifactory run MIS-0001 coder --lane full --timeout 6`:
  ```
  agent done
  minifactory: MIS-0001 coder session stopped: it timed out after 6 seconds, ...
  exit=124 elapsed=24s
  SES-0001  ended ... timed out
  ```
  With a push delay of 3 s, `--timeout 2` and an agent that exits at once: `exit=124`, session `timed out`. With a push that fails at once: `exit=5`, `exited 5`. Two causes in the code are one cause in effect. The deadline is computed before `Recorder::start`, so the push after creation spends the agent's time (`run.rs:661-662`). `tick` (the heartbeat write and push) runs between `try_wait` and the deadline check, so an agent that exited during a heartbeat push is judged timed out (`session.rs:129-134`).
- **Actor:** a human runs `run … --timeout N` while the authority is an ssh remote that does not answer (laptop offline, firewalled host), so ssh fails only after its connect timeout.
- **Expected:** however long the session's records take (the push after creation, a heartbeat's write or push, the store lock held by another writer during a heartbeat), an agent that exits on its own is recorded `exited` with its code and `run` returns that code. The `--timeout` counts the agent's own time from its spawn, not the time `run` spends recording.
- **Scope:** `crates/minifactory-cli/src/run.rs`, `crates/minifactory-cli/src/session.rs`, `crates/minifactory-cli/src/run/tests.rs`, `crates/minifactory-cli/tests/cli/run_sessions.rs`, `crates/minifactory-cli/tests/cli/run.rs`, `crates/minifactory-cli/tests/cli/common.rs`.
- **Proof of done:** these end-to-end tests are written first in `tests/cli/run_sessions.rs`. Each fails at `dae99e1` and passes after. Each uses an authority whose push waits about 3 s, then fails (an ssh remote with `core.sshCommand` set to `sleep 3; false` in the test repository).
  1. **Creation push.** `--timeout 2`, an agent that exits 5 at once: `run` exits 5, the session ends `Exited { code: 5 }`, one warning line.
  2. **Heartbeat push.** `--timeout 4`, an agent that sleeps about 1.5 s and then exits 5. A heartbeat push starts while it runs, and it exits during that push: `run` exits 5, the session ends `Exited { code: 5 }`.
  3. **Store lock held during a heartbeat.** No authority. A thread or a child process takes the store's writer lock for about 3 s while the agent runs, and the agent exits 5 inside that time with `--timeout 2`: `run` exits 5, the session ends `Exited { code: 5 }`. Take the lock with the store's own writer, as `run` does.
  4. **Timeout still enforced.** With the slow authority of test 1, an agent that hangs under `--timeout 2` still ends `timed out`, with exit 124.

  The next reviewer runs `cargo test -p minifactory-cli --test cli run_sessions` five times, then the full checks (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`), and the reproduction script `notes/review-1/slow_authority.sh` with the delays 4 and 3.
- **Non-goals:** a caught signal passed on late while a push runs (note 1 of `review.md`). The single-ref push (note 2). A signal before the handlers are installed (note 4). Settle any of these only if the fix covers it incidentally, and say so in `fix-round-1.md`.
- **Depends on:** none.

Suggestion: re-check `try_wait` after `tick` before judging the deadline, and start the deadline at the spawn. Pushing from a background thread would also free the signal forwarding (note 1). The fixer owns the design.
