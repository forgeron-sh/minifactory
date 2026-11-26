# MIS-0036 review 2

- **Reviewed head:** `0d6c92d` (branch `claude/mis-0036-signals`), lane `full`, after fix round 1.
- **Standard:** `fix-brief-1.md` (option a under DEC-0026, `run.rs` in touches) and the mission's checklist; fix diff since `6b377f0`.
- **Verdict:** `valid`.
- **Blocking findings:** none.
- **Chores:** none.

| Item | Verdict |
| --- | --- |
| 1.1 `run` finishes its closing writes | fixed |
| 1.2 `checks` ends an interrupted run with its summary | fixed, in the form the coder found (below) |
| 1.3 the queue's interrupt test allows a late signal | fixed |

## Commits since the reviewed head

- `787ee8e` supervisor's ruling, touches widened, fix brief 1 (with the MIS-0037 merge it carries); `cc5f480` conflict markers resolved in `tests/cli/merge.rs`, both sides kept.
- `6933628` tests: `tests/cli/checks.rs`, `orchestrate.rs`, `orchestrate_queue.rs`, `run.rs`.
- `9d22a04` code: `src/run.rs`, `src/checks.rs`.
- `0d6c92d` `fix-round-1.md`.

The store and `tests/cli/common.rs` changes in `6b377f0..0d6c92d` are MIS-0037's (`16bcb98`, `9d49e0e`), not this round's.

## Commands at `0d6c92d`

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: cli unit 169, cli end-to-end 354 passed and 1 ignored, model 247, store 195, doc tests 3 |
| `cargo test -p minifactory-cli --test cli -- orchestrate merge checks run`, five times in a row | 147 passed, 1 ignored, each time (78 s to 80 s) |

## Item 1.1: `run` finishes its closing writes

`run` now starts a `session::Watch` before `deadline` and `Recorder::start` and holds it until it returns. While the watch lives, `Listener`'s count stays above zero, so the conditional default action that `spawn_and_wait` installs never fires: a TERM after the agent's end sets the watch's flag and nothing else. The exit code still comes from the agent's status, so a signal caught only during the closing writes changes neither the ending nor the code. A signal seen before the spawn records `interrupted`, launches nothing and exits with the signal's code.

- **Review 1's reproduction** (`review_ctrl_c_end_record`, from `notes/reviews/round-1/stress.patch`, run through `drive.py`): alone, `REPRO missing end records: 0/20`; six copies in parallel, 0/20 in each copy (120 of 120 sessions ended, all `coder SES-0001 interrupted`, exit 1). At `6b377f0` it was 11/20. The coder saw six copies hang. They did not hang here: the run took 11 s.
- **Committed tests:** `orchestrate::one_ctrl_c_on_the_orchestrator_leaves_the_coders_session_ended_every_time` (the reproduction, 20 rounds) and `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` (slow authority, TERM in the last push wait, exit 5 and `Exited { code: 5 }`). Both pass in all five runs above.
- **The drive part of the proof.** The brief asked for a test with a drive that checks the end save. The committed `run` test has no drive. I checked this with a scratch test, not committed: `run_sessions`' `sessioned` setup, a logged authority whose hook sleeps 2 s, an agent that writes into `DRV-0001` and exits 5, and a TERM 500 ms after the agent's mark. Over 5 of 5 rounds: exit 5, `DRV-0001: SES-0001 at its end` saved, end `Exited { code: 5 }`, empty stderr. The behaviour holds; the missing assertion is a note (cheap to add).

## Item 1.2: `checks`, and the coder's deviation

The coder is right, and review 1's bypass note was wrong. At `6b377f0`, `checks::run` already starts a `Watch` (`checks.rs`, line 353) and passes `stop` to `run_all`, which asks it before each check (line 241). A signal between two checks did not kill the command. I checked this by reading `git show 6b377f0:crates/minifactory-cli/src/checks.rs`. Review 1 read only the diff and missed it.

The gap the coder found and fixed is real and lies inside the brief's expectation ("exit 130"). A check that exits 0 while a signal is caught was `Verdict::Interrupted(1)`. It is now the raised signal's code, `stop().unwrap_or(1)`. `merge` takes the same code through `run_all`. In the merge stress, all 180 runs exit 130.

- **Committed test:** `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`, 15 rounds. It passes in all five runs. The coder says it fails at `6b377f0` with exit 1; I did not rebuild that commit to re-check it.
- **Difference from the brief's proof:** the brief says "the second does not start". The test lets the signal land in the second check, a `sleep 5`, which is then interrupted, and instead asserts that the third check never runs. No check starts after the signal is seen, so the expectation holds. Note.

## Item 1.3: the queue test

The test now accepts nothing held, or the hold written first: `held, then interrupted`, or plain `held (…)` with MIS-0002 `interrupted`. In every case MIS-0002 gets no coder and stays ready and not held. Those assertions are kept from before (`fx.coders()`, `second.state`, `second.held`).

- **Stress** (`review_queue_stress`, INT/TERM/HUP × 15 × 6 copies, 270 runs). 157 nothing held, 110 `held, then interrupted`, and 3 `MIS-0001  held (the coder ended without moving the mission) | MIS-0002  interrupted`. The scratch test, written before the brief, still flags those 3 as failures. Under the brief's standard they are the accepted late case, and the committed test accepts them. In all 270 runs: one coder, MIS-0002 untouched, every session ended. **0 failures against the brief.**
- **Weakening check:** the old unconditional `MIS-0002  not reached (interrupted)` is kept on the not-held branch. On the held branch it is widened, as the brief asks.

## Stress driver at `0d6c92d`

Raw lines and the drive scratch test are in `notes/reviews/round-2/`. `drive.py` from `notes/reviews/round-1/` resets INT, TERM, HUP and QUIT before exec, with 6 copies. The scratch tests are applied from `stress.patch` to a temporary copy of the test files, which was then reverted. `CARGO_BIN_EXE_minifactory` points at the binary built from `0d6c92d`.

| Run | Result |
| --- | --- |
| Ctrl-C end record, 1 copy × 20 | 0 missing |
| Ctrl-C end record, 6 copies × 20 | 0 missing, no hang |
| Queue, 270 | 270 within the brief (3 late holds, above) |
| Merge (`review_merge_stress`), 180 | 180 OK: "interrupted", next `minifactory merge MIS-0001`, base unchanged, worktree kept, no later check, exit 130 |
| Single mission (`review4_stress`), 270 | 270 OK: no `run` forked after the kill, no merge, base unchanged |

## What I tried to break in the fix diff

- **A signal during the closing writes, with a drive:** the scratch test above. It held.
- **A signal between `watch.pending()` and the handlers of `spawn_and_wait_with`.** `run` reads the watch, builds `Relay { raised: watch.pending() }`, and only then does `spawn_and_wait_with` register its own flags. A signal in that gap sets only the watch's flag. Nobody reads that flag again, so the agent launches and the session does not end `interrupted`. The fix-round report says a signal "between that check and the fork" is passed on; that is true only up to the `pending()` read. The gap is a few instructions wide. I found it by reading and did not reproduce it. Note, kind `question`. Before the fix, a signal there killed `run` with its session open.
- **Code paths:** the launch error, the refused deadline and `--dry-run` keep their ends. The early `interrupted` return prints the session's warnings like the other paths. No `unwrap`, `let _ =`, `#[allow]` or `unsafe` was added.

## Process checks

- Tests `6933628` were committed before code `9d22a04`.
- Every file of this round is inside `touches` (widened by `787ee8e`).
- No dependency was added.
- No assertion was removed. The queue test's MIS-0002 assertion was widened on the held branch only, as item 1.3 asks.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0036 review 2, item 1.1"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "0d6c92d"
kind = "test"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Fix brief 1 asked for a `run` test with a drive and a slow authority, checking the end save as well as the `Ended` record after a TERM in the last push wait. `a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` has no drive. The behaviour holds: a reviewer's scratch test with `DRV-0001`, a hook that sleeps 2 s and a TERM 500 ms after the agent exits gave the end save and `Exited { code: 5 }` in 5 of 5 rounds.

Add the drive to that test, or a sibling test in `run_sessions.rs`: cheap.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0036 review 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "0d6c92d"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run` reads `watch.pending()` for the `Relay`, then `spawn_and_wait_with` registers its own flags. A signal that lands between the two sets only the watch's flag, which nobody reads again: the agent is launched and the session does not end `interrupted`. The window is a few instructions wide. The coder's candidate also stands: the creation-to-spawn path (`watch.raised()` before the spawn) has no deterministic test.

`spawn_and_wait_with` could take the watch, or re-read it after its handlers are set and before the fork: small, in `run.rs` and `session.rs`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0036 review 2, items 1.2 and 1.3"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "0d6c92d"
kind = "test"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Two tests are a little wider than fix brief 1's wording. The queue test, when MIS-0001 is held, accepts either form of MIS-0001's line with either form of MIS-0002's line. So it also accepts plain `held (…)` with `MIS-0002  not reached (interrupted)`, which was never observed (0 of 270). The `checks` test lets the signal land in the second check, a `sleep 5`, and asserts that the third never runs, where the brief said the second does not start. Neither lets a step start after the signal is seen.

Pair the lines in the queue test: a few lines.
```

Review 1's third candidate (`checks` holds no `Watch`) is withdrawn: `checks` held one at `6b377f0`.

## Notebook upkeep

- NB-0100 (a signal in the last poll): `fixed` by `a7ac07d`.
- NB-0116 (signals left ignored): `fixed` by `a7ac07d`, with the cost to `run` closed by `9d22a04`.
- NB-0122 (a signal before the fork): `fixed` by `a7ac07d` and `8edca45`. The gap left inside `run` is the second candidate above.
- NB-0120 (an interrupt during the merge): `fixed` by `8edca45`.
- NB-0128 (a hold after a signal): `fixed` by `8edca45`.
- NB-0119: stays open for the lane. Its pid-only signal part is `fixed` by `8edca45`.
- NB-0086 (a signal before the handlers leaves the session running, `run.rs`): `fixed` by `9d22a04`. The watch now starts before `Recorder::start`, so a signal during the creation push is caught, and the session ends `interrupted` without a launch.
- NB-0101 (an interrupted check that exited 0 reports code 1): changed, not fixed. The code is now the signal's (130 for INT), still not the check's own. It stays open.
- Review 1's candidates for finding 1 and finding 2: settled in this mission, nothing to file.
