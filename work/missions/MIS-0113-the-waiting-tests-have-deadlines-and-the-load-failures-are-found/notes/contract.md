# Contract, MIS-0113

| Requirement | Variants | Test / proof |
|---|---|---|
| every wait goes through `wait_with_deadline` | 28 `wait`/`wait_with_output` calls in 10 files; `logs.rs` `wait` | grep in report; `common::deadline_tests` |
| 14 `output()` calls | std `Command` (3: orchestrate `in_a_group`, queue signal, run_push suite helper) via `output_with_deadline`; assert_cmd (11) via `.timeout(WAIT)` | grep; helper test |
| polling loops bounded; `gate` exits 99 after 60 s | `gate` in orchestrate.rs; `hang`/`int` agents of run_push.rs bounded the same way | orchestrate tests |
| helper kills child and group, panics with label and both outputs | leads a group / does not | `a_child_that_never_ends_...` |
| helper returns output and code in time | | `a_child_that_ends_in_time_...` |
| `sweep` waits its grace and stops a child adopted in it | quiet group left alone after the grace | session unit tests (mutation with zero grace fails) |
| end behind the lock | Exited, no log ref, one warning, < 20 s, lock released, no other ref | `run_sessions::an_end_that_cannot_take_the_lock_...` (11.3 s) |
| three load runs | | load-runs/ |
| notes closed | NB-0146/0183 at the end of m3 | grep |

Rulings: the drive folder of the coder is removed in the NB-0213 test, because a saved drive waits for the same lock for 10 s before the end does, which would make the run last 20 s or more. `assert_cmd` calls use `.timeout`, which kills the child but not its group.
