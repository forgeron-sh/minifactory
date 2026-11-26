# Contract, MIS-0036

Rulings are in `report.md`. One row per checklist line and per variant.

| Requirement | Variants | Test | Guards a fix |
| --- | --- | --- | --- |
| After `spawn_and_wait` returns, INT/TERM/HUP are as before | two calls then INT (normal end) | `session::tests::children::a_second_interrupt_ends_a_caller_that_has_waited_for_two_sessions` | yes |
| | error and timeout paths | same `Listener` guard is dropped on every path of the function; no separate test (timeout path shares the return) | n/a |
| | caller started with a signal ignored | `Listener::new` and `catch` skip an ignored signal; covered by the existing `sig_ign_*` tests and the unchanged `run` e2e for nohup | preserved |
| A signal after the last poll gives `Interrupted` | | `...::a_signal_caught_after_the_last_poll_gives_interrupted` (delay injected through `tick`) | yes |
| A pre-raised signal reaches the child | | `...::a_signal_raised_before_the_spawn_reaches_the_child` | yes |
| `run` and `checks` unchanged | | whole existing e2e suite, assertions untouched | preserved |
| INT to `orchestrate`'s pid alone reaches the session and the agent | INT, TERM, HUP | `orchestrate::a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after` | yes |
| No hold once the watch is raised | before the write; after the write | `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` | yes |
| Merge: interrupt before the move leaves the base | before the checks; between two checks; before the move; during a check | `merge/tests.rs` (order), `checks/tests.rs` (stop), `merge::an_interrupt_*` (3 e2e) | yes |
| Move under way finishes: "merged, then interrupted", exit 1 | | `merge::tests::an_interrupt_once_the_move_has_started_lets_it_finish_and_is_reported_after` | yes |
