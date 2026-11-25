# Milestone 2 contract

| Requirement | Variants | Test | Guards a fix |
|---|---|---|---|
| Each command of the written set refuses `Coder`, exit 1, one line naming the value, `state_of` unchanged | the 19 commands of the mission's list; no other call site at 08a2820 (grep `from_env\|owned_by`) | `marker.rs` `every_command_that_derives_its_actor_refuses_a_malformed_marker_and_writes_nothing` | yes |
| `decision accept` refuses each value of milestone 1 | the 7 values | `marker.rs` `decision_accept_refuses_each_malformed_marker` | yes |
| Unset: `decision accept` passes as the human | - | `marker.rs` `with_no_marker_decision_accept_still_passes_as_the_human` | no (preserved) |
| `MINIFACTORY_ROLE=Coder list missions` exits 0, same output | - | `marker.rs` `a_read_command_ignores_a_malformed_marker` | no (preserved) |
| `run` unset: child gets exact word; `Coder` refused before launch | unset; "", agent:coder, Coder, human | `run.rs` `the_session_runs_in_the_current_directory_with_the_exact_role_marker`, `dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker` | yes |
| Old-rule tests rewritten | roles.rs, run.rs (two tests) | same | - |
| Agent words keep their rights | existing roles.rs, drive.rs, diff.rs | unchanged | no |
