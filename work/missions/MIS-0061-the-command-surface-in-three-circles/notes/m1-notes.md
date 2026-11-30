status: closed
tests commits: b9fa433, 1fb5663   code commit: 48f665f
counts: 15 new tests (run_missions.rs), workspace crate cli: 347 unit + 512 integration pass
ruling: session child is the hidden `run <MIS-ID> --launch <ROLE>` (also hidden `--lane`); why: orchestrate re-executes itself so signals and process groups stay as tested; if wrong: rename or gate the option
ruling: `--lane` is not on the human form of run; why: DEC-0040 lists only --step/--timeout/--dry-run; if wrong: add it back for one mission
ruling: usage errors exit 2 now (main.rs USAGE), tests that asserted exit 1 for a parse error changed to assert_usage_error; why: M2 needs exit 2 for `orchestrate MIS-ID`
ruling: --step exit 0 after a phase that ran, also when the next is the human's; 1 when nothing could run or the session did not move the mission
ruling: `run --dry-run` from the main tree says nothing about the worktree (warn_outside false)
surprise: DEC-0040 says orchestrate keeps --dry-run; it never had one; not added (mission asks only --timeout there)
next: M2 tests: queue::next unit tests, orchestrate_queue.rs second mission validated during the run
