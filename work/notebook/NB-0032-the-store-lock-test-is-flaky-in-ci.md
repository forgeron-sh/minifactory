+++
id = "NB-0032"
status = "fixed"
source = "PR 15 CI run 45240907646"
file = "crates/minifactory-store/tests/store/lock.rs"
commit = "c91776c"
+++

lock::a_push_during_group_writes_never_sends_part_of_a_group failed once in CI with "the remote end hung up unexpectedly" and passed on re-run. Make it deterministic (wait on a marker file, not on timing) in a store mission.
