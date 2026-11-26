# Report, MIS-0036

Commits (oldest first): milestone 1 tests `2d01f02`, code `a7ac07d`, TERM adjustment after it; milestone 2 tests `daca92d`, code `8edca45`; contract notes. Final checks ran on `8edca45` plus notes: `cargo fmt --check` ok, `cargo clippy --workspace --all-targets -- -D warnings` ok, `cargo test --workspace` ok (cli unit 169, cli end-to-end 350 with 1 ignored, store 193, model 247, others 3). The `orchestrate`, `merge` and `checks` end-to-end filter (60 tests) passed five times in a row.

Blocked: none for the whole mission, but two lines are only partly met because the change they need is outside `touches` (see "Stops").

## What changed

- `session.rs`: a process-wide guard (`Listener`) counts who listens for signals. One default action per signal is set the first time anyone listens (`signal_hook::flag::register_conditional_default`, no unsafe); it ends the process as the default would while nobody listens. So when `spawn_and_wait` returns, by any path, a caller that did not ignore INT, TERM or HUP has the default again, and a caller that ignored one keeps it ignored (nothing is registered for an ignored signal). `spawn_and_wait` reads the caught flags once more after the session ended, so a signal caught after the last poll gives `Interrupted`.
- New argument, named here as asked: `Relay { raised: Raised, all: bool }` on `spawn_and_wait_with`. `spawn_and_wait` keeps its signature and passes `Relay::default()`, so `run.rs` and `checks.rs` calls did not change.
- `session::Watch` replaces the private watch of `orchestrate.rs`; `merge` and `checks` use it too.
- `orchestrate.rs`: passes the signals raised between its last check and the fork, and every signal caught while a session runs. No hold is written once the watch is raised. A merge or a hold that finished when a signal was seen is summarised "merged, then interrupted" or "held, then interrupted (reason)", and a last mission merged then interrupted makes the run fail.
- `merge.rs`: `proceed` fixes the order (interrupt before the checks, after the checks, then the move, which finishes, then the report). `checks::run_all` takes a `stop` that is asked before each check; a stop ends the run with that check `Interrupted`, not started, its log made and empty. A move under way gives "merged, then interrupted", exit 1.

## Checklist

| Line | Proof |
| --- | --- |
| Disposition restored after `spawn_and_wait` | `session::tests::children::a_second_interrupt_ends_a_caller_that_has_waited_for_two_sessions` (a re-executed test binary calls it twice, then gets INT and dies of it). Failed before the change. |
| Signal after the last poll gives `Interrupted` | `...::a_signal_caught_after_the_last_poll_gives_interrupted`, delay injected through `tick`. Failed before. |
| Pre-raised signal reaches the child | `...::a_signal_raised_before_the_spawn_reaches_the_child`. Failed before. The child may die of the signal before its trap is set, so the test accepts a record in the file or death by TERM. |
| `run` and `checks` unchanged | every existing test passes, no assertion changed. |
| Signal to `orchestrate`'s pid alone reaches the session | `orchestrate::a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after` (INT, TERM, HUP). Failed on `243b0c7` (the agent never got it, run timed out at 300 s). |
| No hold once raised | `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted`. It passes on the old code too: the window is not deterministic, so it accepts "nothing held" or "held, then interrupted" and guards the report, not the window. |
| Base unchanged on an interrupt in or after the checks | `merge::an_interrupt_during_a_check_...` (passes on old code, guards preserved behaviour), `merge::an_interrupt_that_comes_with_a_check_stops_the_next_check_and_the_move` and `merge::an_interrupt_that_comes_with_the_last_check_leaves_the_base_unchanged` (both failed on old code); order in `merge::tests` (4 tests), stop in `checks::tests::a_check_is_not_started_once_the_stop_says_so_and_ends_in_interrupted`. |
| Move under way finishes, "merged, then interrupted", exit 1 | `merge::tests::an_interrupt_once_the_move_has_started_lets_it_finish_and_is_reported_after` (unit test of the step order). |
| Existing tests | one fixture line changed, no assertion: the fake agent's `hang` trap in `tests/cli/orchestrate.rs` now also records `got` and traps TERM. |
| fmt, clippy, tests, five runs | see top. |

## Rulings

- **TERM, not the same signal.** `run` passes only a TERM on to its agent when it has no group; an INT aimed at it alone is flagged and ignored. So a signal the orchestrator catches is passed to its session as TERM (pre-raised ones too). Cost if wrong: on a terminal Ctrl-C the agent gets the terminal's INT and a TERM together.
- "Held, then interrupted" is built in `orchestrate.rs` (`line_of`), because `Fate::line` lives in `orchestrate/queue.rs`, outside `touches`. The JSON `result` stays `held`.
- A check ended by the stop before it starts is `Interrupted(code)` with its code from the raised signal (INT 130, TERM 143, HUP 129).

## Stops (outside `touches`)

- `run.rs`: now that `spawn_and_wait` restores the default, a signal reaching `run` after its session ended, during its closing writes, kills it where it used to be swallowed and the writes finished. One `Watch` held in `run` until it exits would close this. Not done.
- `run.rs`: forwarding INT and HUP to its agent when `run` is signalled alone would make the TERM ruling unnecessary.

## Not done

- The MIS-0032 stress driver was not run: `drive.py` needs a `review4_stress` test that is not in the repository. The reviewer is to run it on the queue and on the merge.

## Notebook candidates

- `run` should hold a `Watch` across its final writes (above).
- `Fate` should carry "then interrupted" itself (queue.rs).
