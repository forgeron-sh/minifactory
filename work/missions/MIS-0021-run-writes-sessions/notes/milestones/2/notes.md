status: closed
tests commit: 82bd023   code commit: 731ca7c
counts: 9 new end-to-end tests in tests/cli/run_sessions.rs; 8 fail on 82bd023, the dry-run guard passes; 48/48 run tests pass 5 runs in a row on 731ca7c
ruling: a launch that fails ends the session Exited { code: 1 }; why: the model has no launch-failed ending and the model is outside touches; if wrong: a model variant later
ruling: push is Store::push, every Minifactory ref in one atomic push; why: the store has no single-ref push and is outside touches; if wrong: a push refused for another diverged ref warns although the session ref could have moved
ruling: one warning line per kind (push, store write), at the end of run; why: "one warning line" with a heartbeat every second
next: none
