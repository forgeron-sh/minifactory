# MIS-0073 review

Reviewed head: `905e70c` (base `065bc29`). Lane: full.

**Verdict: not valid.** One blocking finding (F1, a crashed session never appears). Fix brief: `fix-brief-1.md`. No chores.

## Blocking finding

**F1. A session left stale by a crash is never drawn, in the first frame or the last.**

- Line made false: "the screen opens with every session the mission has recorded, oldest first, each as a line ... a mark per how it ended".
- Evidence at `905e70c`: a coder session SES-0001 recorded with no end and a heartbeat 10 000 s old (what a killed agent or a lost host leaves; the shape of `run_sessions::a_stale_session_is_recorded_lost_and_the_run_launches`), then `run MIS-0001` through `script -qfc` (100 columns, fake agent). Every frame, first to last, lists `coder SES-0002`, `reviewer SES-0003`, `checks`, `merge`; SES-0001 is in none. `history` skips a session with no end (`live.rs`, `.filter(|session| session.end.is_some())`), `history_of` runs once on the first read, and the launch records the session lost only afterwards, so the line is never added.
- Actor: the human running `run` after an agent crash, a kill -9 or a lost machine. Normal use; it is why `lost` exists.
- In scope: introduced by the mission, fix inside `live.rs` and `orchestrate.rs`.
- The coder's report names this (point 2) as a ruling. The mission does not accept it; milestone 1 only says a *live* session is the running line, and a stale one is not live.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 473, cli integration 654 (1 ignored, as before), model 306, store 307, others 3; 0 failed.
- Unprivileged (`setpriv --reuid=65534 --regid=65534 --clear-groups`, binary and test binary copied to `/tmp`, run once with 8 threads while a build ran): 655 passed, 1 failed, 1 ignored. The failure is `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`, a test the mission does not touch; it passed 3 of 3 alone as the same user. A timing flake under load (note 3). Nothing in `run_screen` or `live` failed as non-root. Stderr empty, stdout only libtest's lines.

## Checklist

| Line | Test | Result |
| --- | --- | --- |
| Plain and JSON unchanged | existing tests, none modified (`git diff` touches `main.rs` by 4 added lines only) | pass |
| No large output to the runner's stdout/stderr | `run_screen.rs` drains the pty into memory; added lines hold no `println!`, `eprintln!`, `inherit` or `dbg!` | holds |
| fmt, clippy, tests, unprivileged | above | pass, one unrelated flake |
| `report.md` | present | ok |
| History from recorded sessions (milestone 1) | `live::history_tests` (12) | 10 of 11 failed on the stub at `f180cad`; pass now |
| Resumed case: first frame holds the coder's `✓` (milestone 2) | `run_screen::a_run_after_a_step_opens_with_the_coder_that_is_done` | fails on `065bc29` (first frame has no coder line), passes |
| Run from the start has each phase once | `run_screen::a_run_from_the_start_...` | passes on old code too: guards preserved behaviour |
| Every session recorded (Objective) | none for a stale session | **F1** |

## The coder's three points

1. **Tests and code in one commit (milestone 2).** True: `905e70c` holds milestone 2's tests and code, and also milestone 1's code and milestone 3. `implement-mission` asks for a tests commit before each code commit; the mission, `CLAUDE.md` and the decisions it lists do not. Not blocking, note 1. The resumed-case test does fail on the old code (shown above), so the test is not empty.
2. **Sessions with no end are left out, stale ones too.** Right for a live session, wrong for a stale one: F1.
3. **A stop with no session running draws no screen.** True when the stop comes from the plan before any launch (nothing calls `redraw`). It is false in the case you named: `run` on a mission whose coder waits on its answer. Replayed with `script`: `AGENT_CODER=ask`, then `run` again. The screen is drawn with the history, `✗ coder SES-0001 0s waiting`, then `● coder running`, `○ reviewer`, `○ checks`, `○ merge`, then the refusal (`cannot run MIS-0001 as coder`, the question, `→ minifactory answer QST-0001 <TEXT>`) and the stop. So the human does see the history there. The `● coder running` line is drawn by `redraw` before the launch is refused; unchanged by this mission, but it sits oddly under a history that says the coder waits (note 2). A stop decided before any launch (the plan stops) has no screen and no history; its reason and next command are printed and the human needs nothing from the history to act. Not blocking: the mission says the screen opens with the history, and no screen is drawn there today (note 2).

## Tried to break

- Replay through `script -qfc`, fake agent, 100 columns. `run --step` then `run`: first frame `✓ coder SES-0001 0s`, `● reviewer running`, `○ checks`, `○ merge`; then `✓ reviewer SES-0002`; last frame coder, reviewer, checks, merge once each, in order, then `✓ merged`. The live reviewer is not drawn twice and the coder is not either. Holds.
- Plain and JSON forms: existing tests unmodified and passing; `history_of` is called only when a screen exists. Holds.
- Order: sessions sorted by id, given out of order in a test. Holds (ids are allocated in start order).
- Merge before the call: `with_pending` adds nothing after a settled `✓ merge`, `with_ending` replaces it. Covered by two unit tests. Holds on reading; `run` on a merged mission goes straight to the merge step, as the report says.
- Stale session: broke it (F1).

## Process checks

- Touched files all inside `touches` (`live.rs`, `orchestrate.rs`, `tests/cli/**`, `docs/getting-started.md`, plus the mission's `report.md`). No dependency added. No existing assertion changed.
- `f180cad` compiles alone with a stub; 10 of its 11 tests fail there as the report says.
- Full lane: new tests run on `065bc29` in a worktree outside the repository with its own build directory: `a_run_after_a_step_opens_with_the_coder_that_is_done` fails, the other passes.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0073 review 1, note 1"
file = "crates/minifactory-cli/src/live.rs"
commit = "905e70c"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Milestone 2's tests, milestone 1's code and milestone 3 are in one commit (`905e70c`), against `implement-mission` ("each milestone has its tests commit before its code commit"). The tests are real: the resumed-case test fails on the old code.

A later mission would leave it, or the coder skill would say the check is the reviewer's, not the coder's report; no code.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0073 review 1, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "905e70c"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`redraw` draws `● coder running` before the launch is refused, so `run` on a mission whose coder waits on an unanswered question shows `✗ coder SES-0001 waiting` over `● coder running`, then the refusal. And a stop decided by the plan before any launch draws no screen, so no history. Reproduced with `script -qfc` and `AGENT_CODER=ask` run twice.

A later mission could draw the screen once at the start of every `run` in the human form, and not draw a running line until a session exists. Small to medium.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0073 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/checks.rs"
commit = "905e70c"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` failed once in a full cli run as an unprivileged user with 8 threads while a build ran, and passed 3 of 3 alone (line 435 assertion). A timing test under load; the mission does not touch it.

A later mission would give it a wait on the condition rather than a delay. Small.
```

## Notebook upkeep

No open note on `live.rs` or `orchestrate.rs` was named by the mission; none proposed.
