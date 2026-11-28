# MIS-0053 notes

- Milestone 1: tests 3e7... see `git log`; `parse_proc_stat` reads after the last `)`.
- Milestone 2: `Subreaper` guard in `imp`, set only with a deadline, cleared on drop; switch `fail_next_subreaper`.
- Milestone 3: `stop_group` takes a `reap` closure; `sweep` runs after it; adoption is told by group, waits are by pid only.
- Milestone 4: help comment, `tests/cli/run_detached.rs`, declaration in `main.rs`.
- Ruling: the warning line names the subreaper and the cause on one line (`cannot set the child subreaper, ...: <errno>`).
- Ruling: after KILL an adopted child that is not reaped within one grace is an error (`NotWaited`), not an endless wait.
- Surprise: in this container init reaps an orphan slowly, so test (e) fails on the old code here (3 s); it guards the zombie-in-group case.
- next: verify, report, push.
