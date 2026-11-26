# Review 3 of MIS-0032

**Reviewed head:** `c1d10f1` (branch `claude/mis-0032-orchestrate`), after fix round 2. Lane: full. Standard: `fix-brief-2.md`, plus the mission's checklist.

**Verdict: not valid.** One blocking finding. Fix brief: `fix-brief-3.md` (round 3, for a fresh fixer). No chores.

| Item of brief 2 | Verdict |
| --- | --- |
| 2.1 Report an interrupt that kills a step's subprocess as "interrupted" | fixed |
| 2.2 Make the e2e proof of an interrupt between steps pass on every run | not fixed: the test no longer asserts "no session started after the signal", and under load a session is started after it |

## Blocking finding

**1. A signal that lands after the watch check and before the spawn still launches the next session, and the e2e test was relaxed to accept it.**

- Blocks because: brief 2, item 2.2, Expected: the test "asserts, for INT, TERM and HUP sent to the group once the coder's `run` is gone: exit 1, the stop "interrupted" ..., no merge, base unchanged, and no session started after the signal." Brief 1, item 1.1, Expected: the signal "leads to no further `run` launch and no merge started after it". Mission checklist: an INT "launches nothing more". DEC-0021: an interrupt stops everything.
- Cause: `Live::start_session` checks `self.watch.raised()` once after `worktree::run`, then opens the store, reads the worktree and the session ids, resolves its own binary and reads `/proc/self/status` before `spawn_and_wait`. A signal that lands in that stretch sets the flag but `run` is forked anyway. The signal was sent before the fork, so neither `run` nor its agent receives it: the agent does its whole step. In the fake, the reviewer runs `review valid` and ends `exited 0`; `drive` then stops "interrupted" before the merge. The test (0983d22) replaced `assert_eq!(fx.launched(), ["coder"])` with "a non-empty prefix of coder, reviewer" and dropped `assert_eq!(fx.mission().state, MissionState::Review)`, so it passes either way. Review 2 read the one such run it saw as the helper being late; the timings below show it is not.
- Evidence at `c1d10f1`, 6 parallel copies of the committed test body, 15 runs per signal each, signals reset to default by a Python driver (`notes/reviews/round-3/stress.patch`, `drive.py`):
  - Committed helper, with only a stamp written just before its `kill` (`head-plain.txt`): 270 of 270 pass the committed assertions; 14 of them launched the reviewer, and all 14 reviewers ended `exited 0`, so the signal never reached them.
  - Killer moved into its own session so that it can stamp after `kill` returns, and the agent logs the start tick of its parent `run` (`head-timed.txt`): 31 reviewer launches, all `exited 0`. Start tick of the reviewer's `run` minus a tick taken after `kill` returned: `+10 ms` 12 times, `+20 ms` once, `0` 17 times, `-10 ms` once. In 13 runs `run` was forked strictly after the signal had been delivered to the group.
  - Same stress with one more `watch.raised()` check placed just before `spawn_and_wait` (`pre-spawn-check.patch`, scratch only, `with-check.txt`): 1 reviewer launch in 270, and it started before the kill and ended `exited 130`.
- Actor: the human presses Ctrl-C at the terminal as the coder's session ends, on a loaded machine. Normal use.
- In scope: `start_session`'s body is this mission's; the fix fits in `orchestrate.rs` and `tests/cli/orchestrate.rs`.

## Commands at `c1d10f1`

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`, three runs: 142, 324 (1 ignored), 237, 185, 1, 2 passed, 0 failed, each time.
- `cargo test -p minifactory-cli --test cli orchestrate`, five runs: 16 passed each.
- The new test at `35f8734` (test file of `c1d10f1` on that code): fails, `merged MIS-0001 into master`.
- Stress at `ea0a78d` code with `c1d10f1`'s test (`ea0a78d.txt`): 97 of 270 fail (94 "git worktree refused: no output" with no stop line, 3 "minifactory run launched no reviewer session (exit code 129/130/143)"). At `c1d10f1`: 0 of 270 fail.

## Brief 2, item by item

- **2.1.** `Live::launch` wraps `start_session` and turns any `Err` into the stop "interrupted" when the watch is raised; the no-session path tests the watch too. Both failure shapes of review 2 are gone under the stress (0 of 270, against 97 of 270 at `ea0a78d`). No deterministic test per path; the fixer says why in `fix-round-2.md`, as the brief allowed. Fixed.
- **2.2.** The suite and the five runs pass, and the stress passes the committed assertions. The reviewer case was dropped, as allowed. But the Expected's last clause, "no session started after the signal", is neither asserted nor true: finding 1. Not fixed.

## What I tried to break

- Brief 2's stress, adapted to the new test, at the fix and at `ea0a78d`: above.
- Which side of the signal the reviewer's launch falls on: timed as above. That is finding 1.
- An `Err` with the watch raised that the signal did not cause is now reported "interrupted" (the fixer's own side effect). The run did stop on a signal, and the next command reruns it. Not a finding.

## Process checks

- Commits since `ea0a78d`: `aedc1b4` (review 2, merged in), `0983d22` (test), `167c344` (code), `c1d10f1` (fix-round-2.md and commands). Test before code.
- Scope: `0983d22` touches only `tests/cli/orchestrate.rs`, `167c344` only `src/orchestrate.rs`, both within brief 2. No dependency added.
- Assertions: `assert_eq!(fx.launched(), launched)` was relaxed to a prefix check and `assert_eq!(fx.mission().state, state)` was removed for the coder case. Brief 2 allowed replacing the fixed list of roles but kept "no session started after the signal", and its header says "Keep every existing assertion". Part of finding 1.
- `fix-round-2.md` says the workspace ran once, not three times; I ran it three times.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 3, note 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "c1d10f1"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Even with a check right before `spawn_and_wait`, a signal that lands between that check and the fork is not seen by the new `run`: it was sent to the group before the child existed. The window is then microseconds (1 launch in 270 under stress, and that one started before the signal). Closing it fully means forwarding a signal the watch saw to the child after the spawn, which `spawn_and_wait` in `session.rs` does not offer.

A later mission on `session.rs` could let the caller forward a raised flag to the child. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 3, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "c1d10f1"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A stress script started with `&` from a non-interactive shell runs its children with INT ignored, so the watch skips INT and the interrupt tests fail for the wrong reason (the fixer's candidate). A driver that resets INT, TERM and HUP to default before exec avoids it (`notes/reviews/round-3/drive.py`).

Nothing to fix in the code; worth a line in the reviewer's method if stress runs become routine.
```

## Notebook upkeep

- Review 1, note 3 (`run` killed before it records a session gives a misleading reason): `fixed` by `167c344`.
- Review 2, note 1 (a signal during `merge::run`): unchanged, stays `open`.
- Review 2, note 2 (duplicated `SigIgn` parser): unchanged, stays `open`.
- Review 1, notes 1, 2 and 4, and NB-0100: unchanged, stay `open`.
