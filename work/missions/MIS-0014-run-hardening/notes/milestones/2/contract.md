# Milestone 2 contract

| Requirement | Variants | Test (tests/cli/run.rs) | Guards a fix |
| --- | --- | --- | --- |
| Order: actor, agent role, mission id, store, board, turn, config and plan, then the timeout | wrong role; unknown mission; each with and without `--dry-run` | `run::an_absurd_timeout_does_not_hide_a_role_that_does_not_fit`, `run::an_absurd_timeout_does_not_hide_an_unknown_mission` | yes |
| Deadline from the instant just before the spawn | config read delayed by a FIFO | `run::the_deadline_starts_after_the_config_is_read` | yes |
| Clock refusal no longer says "centuries", gives a fix in seconds, same with `--dry-run`, launches nothing | dry and not | `run::the_clock_refusal_names_no_bound_in_years_and_launches_nothing` | yes |
| Existing timeout tests keep their assertions | - | `a_timeout_too_large_for_the_clock_is_refused_before_anything_launches` unchanged | no |
