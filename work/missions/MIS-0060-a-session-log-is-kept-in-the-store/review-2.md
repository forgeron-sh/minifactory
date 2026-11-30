# Review of MIS-0060, round 2 (the supervisor's addition to round 1)

- Reviewed head: `a73dcc6` (on `claude/mis-0060-coder`, base `9add8cd`). Standard: the supervisor's request after review 1, candidate 2 of `review.md`, not a brief.
- Verdict: **valid**. No blocking finding, no chore.
- Commits since the reviewed head of review 1 (`9add8cd`): `7610e3a` (test), `a73dcc6` (code and `fix-round-1.md`).

## Items

| Request | Result |
| --- | --- |
| A diverged unrelated ref no longer stops the session ref or its log ref | **fixed**. `cli/run.rs::the_end_push_sends_the_session_and_its_log_though_an_unrelated_ref_diverged`: the authority's `DEC-0001` is moved to an unrelated commit before `run`; after it, the authority holds the session ref and the log ref at the local values, exit 0. Passes five times in a row (0.24 to 0.29 s each). |
| Nothing else is pushed | **fixed**. The same test lists the refs that changed at the authority: exactly `LOG_REF` and `sessions/SES-0001`; the diverged decision ref is unchanged. `store/logs.rs::push_session_sends_the_session_and_its_log_only`: the session alone before a log exists, then the session and its log, never an unrelated mission ref. In the code, `push_session` builds at most two refspecs from `ref_of(id)` and `log_ref(id)`. |
| The new tests failed before | CLI test: **yes**. At `7610e3a` (tests only, own build directory) it fails at `common.rs:45` on the `git rev-parse` of the log ref at the authority, which has none. Store test: it cannot fail separately, it calls `Store::push_session`, which is added in the same commit as the test (`a73dcc6`), so it does not compile before. |

## Checks at the reviewed head (merged into the review branch, `e61fff7`)

- `cargo fmt --all -- --check`: no change. `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace --no-fail-fast`: 378 + 601 (1 ignored) + 283 + 286 + 1 + 2 passed, 0 failed. Same as `fix-round-1.md`.
- Every changed file is inside `touches`. Test diffs only add lines: no assertion weakened.

## Diff read (`9add8cd..a73dcc6`, sources only)

- `run.rs`: the push thread calls `push_session` for plain pushes; the end asks for `push()` instead of `push_save()` when a log was kept. A drive save still asks for a full push (DEC-0020), as before.
- `transport.rs`: `push_session` reads both heads under the lock as `push_one` does, with the same error mapping, then pushes outside it, atomically. With no log ref, its refspec equals `push_one`'s, so heartbeats are unchanged. The earlier plain push (requested when the end is written) and the one after `keep_log` are both honoured: the pusher sets `requested` again, and `finish` waits for it. Five runs of the test show no lost log.

## What I tried to break

- **Diverged unrelated ref** (the case of review 1, now a test): both refs arrive. Before the fix the same input left the log missing.
- **A log ref diverged at the authority** (same session id in two clones): it would stop the atomic push of the session ref too. Not reachable by normal use (the session id would be copied); in that case the session ref is already refused as non-fast-forward, so the push loses nothing it had before. Left as the coder says; note below.
- **Heartbeats before the log exists**: covered by the existing `run_push` and `run_sessions` tests, which pass.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0060 review 2, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "a73dcc6"
kind = "design"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Store::push_session` sends the session ref and its log ref in one atomic push, so a log ref that diverged at the authority (two clones that ran the same session id) stops the session ref's push as well. The session ref would already be refused in that case. Only the copied-id case reaches it.

A later mission that touches `sync.rs` for `Named::Log` may also split the two refs into separate pushes if that case ever turns up. Small. `push_one` is now unused by `run` (the coder says so); a cleanup may remove it.
```

## Notebook upkeep

- Candidate 2 of `review.md` (the full push at the end of a session fails on any diverged ref) is **fixed** by `a73dcc6`; it was not yet in the notebook. NB-0084 stays `fixed`: its behaviour is back, the end of a session sends its own refs only.
- Candidates 1, 3 and 4 of `review.md` stand as written.
