# milestone 1 notes
status: tests committed
next: stub orchestrate.rs, write tests, see them fail, commit tests
counts: 19 new unit tests, 18 fail on the stub (assertion), 1 passes: merge_is_called_only_for_a_done_mission guards "never merge" and a stub never merges
surprise: the mission says seven sessions at most; the rounds make eight (coder, 4 reviews, 3 fixers); evidence: MAX_FIX_ROUNDS = 3 in minifactory-model progress.rs, next_round in flow.rs
next: write next_step and drive, commit code
