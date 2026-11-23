# MIS-0009 review

Reviewed head: `2da4c526a274a2aede190462e68104844b736f93` of `claude/mis-0009-flaky-lock-test` ("MIS-0009: report (the 30-run count to follow)").

## Verdict: not valid, one blocker

The cause, the test and the fix are sound and match the CI evidence. The only blocker is that the checklist line "Thirty runs of `cargo test -p minifactory-store` in a row pass" has no count at this head: the report says the loop is in progress. Once the report gives a count of thirty consecutive passes, nothing else blocks and the verdict becomes `valid`.

## Blocking findings

1. **The thirty-run count is missing.** `work/missions/MIS-0009-flaky-lock-test/report.md`, checklist table, row "Thirty runs...". Milestone 3 and the checklist ask for the count in the report; it reads "In progress". Blocks until filled.

## Command results (local, git 2.43.0, rust 1.93.0)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: all pass. CLI unit 9, CLI integration 72, model 153, store 85, doc tests 1 and 2.

CI (git 2.55.0):

- Run 45283731956 on `ba8b7f6` (tests only, store code as on `main`): job 138074671759 failed only `sync::a_push_with_nothing_to_send_succeeds_and_moves_nothing`, at `sync.rs:313` (the first `a.push`), with `Rejected { command: "push", reason: "fatal: the remote end hung up unexpectedly; error: failed to push some refs to '/tmp/.tmpfztYR9/authority.git'" }`. 84 passed, 1 failed. The same message as in the mission.
- Run 45284192412 on `aa4be97` (the fix): cancelled by the next push, so it proves nothing on its own.
- Run 45284325589 on `2da4c52` (head, fix included): attempt 2 succeeded. Attempt 3 was queued when this review was written.

## Checks asked by the launch message

- **The diagnostic is gone from the final head.** The three diagnostic commits (`8e387f2`, `d7117f9`, `7ed7e2d`) were reverted by `c2e1a49`, `18f5071` and `41a2ee8`. `git diff 9ec1429 41a2ee8` is empty, so the tree was back to `main` before the test commit. From `main` to the head only `transport.rs`, `tests/store/sync.rs` and `report.md` change, and `lock.rs` is identical to `main`.
- **The new test fails before the fix on git 2.55.** Shown by run 45283731956 above.
- **The fix passes.** Locally, and in CI run 45284325589 attempt 2.
- **The cause matches the log.** The diagnostic job 138072419757 (run 45283117341, `d7117f9`, git 2.55.0) printed for `git push --atomic --porcelain --end-of-options origin refs/minifactory/*:refs/minifactory/*` exit status 256 (code 1), empty stdout, and stderr "No refs in common and none specified; doing nothing. / Perhaps you should specify a branch. / fatal: the remote end hung up unexpectedly / error: failed to push some refs". The packet trace shows the authority advertising only `capabilities^{}` and both sides sending a flush and nothing else: the client gave up, the authority did nothing wrong. This is exactly the report's account. I ran the same push here on git 2.43.0 against an empty bare authority: same three lines, exit 0. The boundary "since 2.49" is not in the log, which can only show 2.55; it comes from `Documentation/RelNotes/2.49.0.adoc`, which I read: "`git push --atomic --porcelain` used to ignore failures from the other side, losing the error status from the child process, which has been corrected." The claim is consistent with all three sources.

## Checklist

| Checklist line | Covering evidence | Holds |
| --- | --- | --- |
| The report names the cause with evidence from a failing run | Report "The cause" and "How it was found", with the dump of job 138072419757, checked against the CI log above | yes |
| A new or changed test fails before the fix and passes after | `sync::a_push_with_nothing_to_send_succeeds_and_moves_nothing`: fails on `ba8b7f6` in CI (git 2.55), passes on the head. It cannot fail on git 2.43, which the report says | yes |
| Every assertion of `a_push_during_group_writes_never_sends_part_of_a_group` is kept, and `half_group` still runs against every state | `crates/minifactory-store/tests/store/lock.rs` is byte-identical to `main` (`git diff 9ec1429 HEAD -- .../lock.rs` empty) | yes |
| Thirty runs of `cargo test -p minifactory-store` in a row pass | No count in the report at this head | **no (blocker)** |
| `fmt`, `clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass | Local runs above | yes |

## What I tried to break

The riskiest invariant is the new early return in `push_locked` (`transport.rs:375`): if `has_local_refs` misses a ref, a push silently sends nothing and reports success. I wrote a probe crate outside the repository, against the public `Store` API, on git 2.43:

- **Refs only in `packed-refs`** (`git pack-refs --all`, loose file checked absent): the push sent the ref. Holds.
- **Store opened before the ref existed, ref then created by another process**: the second push sent it. Holds, so gix does not serve a stale ref list from the open handle.
- **Same handle, a further ref created and then packed after open**: both refs reached the authority. Holds.
- **A clone holding only `refs/heads/main`**: push succeeds and the authority stays empty. Correct, only `refs/minifactory/` is the store's.
- **`push` to an unknown remote from an empty clone**: returns `Ok(())`; `sync` to the same remote still fails on the fetch with one line. As the report says; see the notebook.

The check runs under the store-wide lock (`push` and `exchange` take it before `push_locked`), so a group write cannot land between the check and the push.

## Process

- Tests before code: `ba8b7f6` (test only) precedes `aa4be97` (fix only). Yes.
- Touches: every commit, diagnostic included, changes only `crates/minifactory-store/**`, plus the mission's `report.md`. `Cargo.lock` unchanged. No dependency added.
- No assertion weakened, no retry, no skip.

## Notebook candidates

- **An empty clone's `push` to an unknown remote now succeeds silently** (`transport.rs:375`). Nothing in the CLI calls `push` alone, and `sync` still reports it through the fetch, so it does not matter today. A future caller of `push` alone would lose that error.
- **The thirty local runs happen on git 2.43, where the bug never reproduced.** They show the change breaks nothing, not that the flake is gone. The real proof is repeated CI runs on 2.55, which run 45284325589 is accumulating (attempt 2 green, attempt 3 queued). A few more green CI attempts on the head would say more than the local count.
- **The store's `reason` drops the lines that name a push failure's cause** (`remote:` lines, porcelain stdout, plain stderr such as "No refs in common"). Agreed with the report that it belongs in its own mission.
- **Pin or record the CI git version.** The flake came from CI running git twelve minor versions ahead of the agents' machine; nothing in the repository says which git the store is tested against.
