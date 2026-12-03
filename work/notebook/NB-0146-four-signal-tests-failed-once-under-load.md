+++
id = "NB-0146"
status = "fixed"
source = "MIS-0042 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "7121400"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0113 (DEC-0053)"
+++

In one `cargo test --workspace --no-fail-fast` run at the tests-first commit `5e9f3b0` (a run that took 319 s), four signal tests failed: `orchestrate::a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing`, `orchestrate::a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after`, `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` and `run::a_hangup_to_run_under_a_timeout_reaches_the_session`. The same tests pass at the reviewed head, in the full run and in five filtered runs. The run was the first build in a fresh worktree on a loaded machine, so a timing sensitivity under load is the likely cause; I did not reproduce it. Not caused by MIS-0042 (the commit holds only model tests).

A later mission could check the timeouts of the signal tests under load.
