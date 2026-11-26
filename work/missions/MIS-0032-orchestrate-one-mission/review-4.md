# Review 4 of MIS-0032

**Reviewed head:** `4273801` (branch `claude/mis-0032-fix-3`), after fix round 3. Lane: full. Standard: `fix-brief-3.md`, plus the mission's checklist. Fix diff judged: `c1d10f1..4273801`.

**Verdict: valid.** No blocking finding. No chores.

| Item of brief 3 | Verdict |
| --- | --- |
| 3.1 Launch no session once the watch has seen a signal | fixed |

## Item 3.1

- **Test.** `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing` now kills from a `setsid` helper that records a tick forked after `kill` returned, has each agent record its parent `run`'s start tick, and asserts that no `run` tick is greater than the kill tick. `Fx::ticks` waits for the `killed` line and fails if it never comes, so the assertion cannot pass vacuously. The mission state assertion is back for the coder-only case. Every earlier assertion is kept.
- **Fix.** `Live::start_session` checks `self.watch.raised()` again after `drop(store)`, right before `spawn_and_wait`, and returns the same stop as the earlier check.
- **Proof, review 3's stress adapted to the new test** (6 parallel copies through `drive.py`, signals reset to default, 15 runs per signal each, the committed test body without panics; `notes/reviews/round-4/stress.rs`, scratch only, never committed to the crate):
  - Test of `4273801` on the code of `c1d10f1`: 11 of 270 runs fail, all on "run after kill", all reviewer launches ending `reviewer SES-0002 exited 0 | stopped: interrupted`, `run` one tick (10 ms) after the kill, for INT, TERM and HUP (`c1d10f1.txt`). 22 reviewer launches in all.
  - At `4273801`, twice: 270 of 270 OK each time, and 0 reviewer launches in 540 runs (`head-1.txt`, `head-2.txt`).

## Commands at `4273801`

Outputs in `notes/reviews/round-4/checks.txt`.

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`, three runs: 142, 324 (1 ignored), 237, 0, 185, 0, 1, 2 passed, 0 failed, each time.
- `cargo test -p minifactory-cli --test cli orchestrate`, five runs: 16 passed each.

## What I tried to break

- A `run` forked after the signal: the stress above, 540 runs at the head, none.
- The new early return leaving something open or half done: the store is already dropped, the worktree is the one the earlier check would also have left, and the returned stop is identical to the earlier check's. Every launching e2e test passes in the five runs. Not a finding.
- The test's own soundness: the kill tick is taken by a process forked after `kill` returned, in its own session, so it survives the signal; equal ticks pass, as the brief allowed. At `c1d10f1` the committed assertion is what fails, so it can fail.

## Process checks

- Commits since `c1d10f1`: `6a8eda1` (review 3 and fix brief 3), `91cf065` (test, `tests/cli/orchestrate.rs` only), `532d52b` (code, `src/orchestrate.rs` only, 5 lines), `4273801` (`fix-round-3.md` and `notes/fixes/round-3/`). Test before code. Both inside the brief's scope. No dependency added. No assertion weakened; one restored.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 4, note 1 (fixer's candidate)"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "4273801"
kind = "trap"
actor = "normal use"
evidence = "reproduced by the fixer, once in 180 calls"
disposition = "none"
+++

The test fixtures' `git commit` reads the machine's global git config, so a failing commit-signing setup fails a test before the code under test runs. Setting `commit.gpgsign=false` in the fixtures' git helper would make the suite independent of it. Cheap.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 4, note 2 (fixer's candidate)"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "4273801"
kind = "smell"
actor = "none"
evidence = "read only"
disposition = "none"
+++

The fake agent writes two log formats: four words per line in `AGENT_LOG` (`Fx::log`) and `<what> <tick>` in `ticks` (`Fx::ticks`). One tagged format would be simpler if the agent grows again.
```

## Notebook upkeep

- Review 3, note 1 (a signal between the last watch check and the fork): the window is now only the stretch between the check added by `532d52b` and the fork. Stays `open`; it needs `session.rs`.
- Review 3, note 2 (stress started with `&` ignores INT): unchanged, stays `open`.
- Review 2, notes 1 and 2, review 1, notes 1, 2 and 4, and NB-0100: unchanged, stay `open`.
