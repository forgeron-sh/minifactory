# Review 2 of MIS-0032

**Reviewed head:** `ea0a78d` (branch `claude/mis-0032-orchestrate`), after fix round 1. Lane: full. Standard: `fix-brief-1.md`.

**Verdict: not valid.** Two blocking findings. Fix brief: `fix-brief-2.md`. No chores.

| Item of brief 1 | Verdict |
| --- | --- |
| 1.1 Stop on an interrupt at any moment of the run | not fixed: the window "while the worktree is made" ends as an error, and the proof of done is not reliable |
| 1.2 Give every stop a next command | fixed |

## Blocking findings

**1. A signal that kills `git` while the worktree is made ends `orchestrate` with an error, not the stop "interrupted".**
- Blocks because: brief 1, item 1.1, Expected: "an INT, TERM or HUP that reaches `orchestrate` at any moment after it started (during a session, after an agent ended, while `run` exits, while the worktree is made, before the merge) leads to ... the stop "interrupted" with `minifactory orchestrate <MIS-ID>` as next, exit 1." DEC-0021: an interrupt stops the run.
- Cause: in `Live::launch`, `worktree::run(&self.text, false)?` returns the error of the killed `git` before the `watch.raised()` check that follows it can run. The same signal, landing just after that check, kills the new `run` before it records a session. The no-session path then tests only `spawn_and_wait`'s own flag, not the watch. The stop is then "minifactory run launched no reviewer session (exit code 130)" (review 1, note 3; brief 1 left it out "unless the fix removes it"; the watch now makes it a one-line fix).
- Evidence: the fixer's e2e test, coder case (signal to the group once the coder's `run` is gone), run as 6 parallel copies, 15 iterations per signal each (`notes/reviews/round-2/stress.patch`, test `review_after_coder`; output in `after-coder.txt`):
  ```
  196 / 270  stopped: interrupted; next: minifactory orchestrate MIS-0001
   72 / 270  (no stop line) minifactory: cannot create the worktree of MIS-0001: git worktree refused: no output
    1 / 270  stopped: minifactory run launched no reviewer session (exit code 130); ... next: minifactory run MIS-0001 reviewer --dry-run
    1 / 270  reviewer SES-0002 exited 0 | stopped: interrupted   (the helper's signal arrived only during the reviewer)
  ```
  Exit 1 and base unchanged in all 270, so nothing unsafe was started. But the stop line and the next command are missing, and the reason is wrong.
- Actor: the human presses Ctrl-C as a session ends, on a loaded machine. Normal use.
- In scope: the fix diff made the watch and the checks around `worktree::run`; `orchestrate.rs`.

**2. The fix round's e2e test is not reliable: `cargo test --workspace` and the five-run requirement fail.**
- Blocks because: mission checklist: "`cargo fmt`, `cargo clippy ...` and `cargo test --workspace` pass ... In the `full` lane, the `orchestrate` end-to-end tests pass five times in a row." Brief 1, item 1.1, proof of done: "the reviewer runs it five times."
- Evidence at `ea0a78d`: `cargo test --workspace` failed once (`a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing`, cli 323 passed, 1 failed); `cargo test -p minifactory-cli --test cli orchestrate` five times: 16, 16, 16, 15 (1 failed), 16. The failures, among others:
  ```
  reviewer SES-0002 exited 0 | stopped: git worktree refused: no output; next: minifactory merge MIS-0001
  reviewer SES-0002 exited 0 | stopped: git rev-parse refused: no output; next: minifactory merge MIS-0001
  ```
  Under the 6-copy stress, reviewer case (`after-reviewer.txt`): 206 of 270 "interrupted", 39 merge stops ("git rev-parse/rev-list/for-each-ref refused", base unchanged), 25 **merged, exit 0, base moved**.
- Cause: the reviewer case assumes the signal lands before `drive`'s check ahead of the merge. Nothing makes that true: `orchestrate` often has already started `merge::run` when the helper's `kill` lands, and the signal then kills a git child or arrives after the merge's last git command. Brief 1 asked for the coder case only. The fixer added the reviewer case, and the race is in that case. The coder case has its own race on the helper's latency (the one run above where the reviewer was launched before the signal).
- Actor: anyone running the suite (the coder, the reviewer, CI). Normal use.
- In scope: `tests/cli/orchestrate.rs`, added in this fix round.

A signal that lands during the merge is not a finding on its own. Brief 1 asked for "no merge started after it", and every merged case above started its merge before the signal, as far as reading `drive` shows: the flag is set in the handler and read (SeqCst) just before `merge::run`. This is a deduction from the code, not something I measured. See note 2.

## Commands at `ea0a78d`

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 142 passed; cli e2e 323 passed, **1 failed**, 1 ignored; others passed.
- `cargo test -p minifactory-cli --test cli orchestrate`, five runs: 16 (4.51 s), 16 (4.85 s), 16 (4.85 s), **15 + 1 failed** (4.89 s), 16 (4.89 s).
- Stress (scratch worktree at `ea0a78d`, own build directory, `notes/reviews/round-2/stress.patch`): 6 parallel copies of `review_after_coder` and of `review_after_reviewer`, as above.

## Brief 1, item by item

- **1.1.** Unit tests (4 new) pass and cover `drive`'s checks before each launch and before the merge. Review 1's reproduction, re-run (`review_sweep`: INT to the group 0 to 150 ms after the coder's agent exits, 3 runs per 10 ms, `sweep.txt`): 48 of 48 exit 1. There was no launch after the signal and no merge, and the base never moved (at `35f8734`: merged, exit 0, at 20 to 40 ms and 90 to 140 ms). 43 ended "interrupted". 3 (at 120 and 140 ms) ended "minifactory run launched no reviewer session (exit code 130)". 2 (at 110 ms) ended with the error "cannot create the worktree", no stop line (finding 1). The reviewer case, one at a time: 45 of 45 "interrupted". Under load: finding 2. Not fixed.
- **1.2.** `a_merge_failure_without_a_fix_gets_the_merge_command_as_next` and `a_merge_failure_with_a_fix_keeps_it` pass. Every merge stop seen in the stress runs reads `next: minifactory merge MIS-0001`. Fixed.

## What I tried to break

- Review 1's sweep, INT to the group after the coder: see 1.1.
- INT, TERM and HUP after the coder and after the reviewer, one at a time and under 6-way load: findings 1 and 2.
- A signal ignored at start: read only. `Watch::start` skips it, as `run` does; the bit arithmetic (`n - 1`) matches `/proc` `SigIgn`. Not run.
- Leftover handlers: the watch's flags are never unregistered, and the process ends with the run. No trap.

## Process checks

- Commits since `35f8734`: `3bdd6a3` (review 1, merged in), `b9c1b8d` (tests), `6ae12f6` (code), `ea0a78d` (fix-round-1.md).
- Tests first: at `b9c1b8d` (scratch worktree, own build directory), 5 of the 6 new unit tests fail, and `a_signal_after_...` fails (merged MIS-0001). `a_merge_failure_with_a_fix_keeps_it` passes there, as it should. `b9c1b8d` compiles alone (it stubs `interrupted()` and the new `stop_of` signature).
- Scope: the three files brief 1 allowed, plus the mission folder. No dependency added. No existing assertion changed: the e2e agent script gains `arm`, which does nothing unless `AGENT_SIGNAL_ROLE` is set, and `Script` gains a field.
- Code rules: no unwrap or panic outside tests; `unwrap_or(0)` on the bit shift is safe for 1, 2 and 15.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 2, note 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "ea0a78d"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A Ctrl-C during `merge::run` either kills one of its git commands, and the stop reads "git rev-parse refused: no output" (next `minifactory merge`, base unchanged), or it lands between commands, where only the watch sees it, and the merge completes with exit 0. Seen in review 2's stress run (`after-reviewer.txt`). Brief 1 required only "no merge started after it". DEC-0021 does not say whether a merge already under way should finish.

A human decides whether a merge under way finishes or stops; if it stops, `merge` would need the watch, and its failure would read "interrupted". Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 2, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "ea0a78d"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The `SigIgn` parser in `orchestrate.rs` duplicates `ignored_signals` in `session.rs` (the fixer's own candidate). A later mission that touches `session.rs` can expose one reader and drop the copy. Small.
```

## Notebook upkeep

- Review 1, note 3 (run killed before it records a session gives a misleading reason): still reproduced at `ea0a78d` (sweep, 120 and 140 ms). It is now part of fix brief 2, item 2.1. Mark it `fixed` when that item passes.
- Review 1, notes 1, 2 and 4: unchanged, stay `open`. Note 2 (a refused worktree add is an error, not a stop) is the general case. Finding 1 covers only the refusal caused by an interrupt.
- NB-0100 (`session.rs`): stays `open`.
