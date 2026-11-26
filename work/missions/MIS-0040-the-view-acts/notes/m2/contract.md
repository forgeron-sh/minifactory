# Milestone 2 contract

| # | Requirement | Variants | Test |
|---|---|---|---|
| 1 | draw input line after `a` and a digit | answer, hold | `screen_tests::the_input_line_*` |
| 2 | draw confirmation with exact command | each of 8 acts | `the_confirmation_line_shows_the_exact_command` |
| 3 | result line | success, error | `the_result_line_*` |
| 4 | footer lists keys of selected item | each kind | `the_footer_lists_the_keys_of_the_selected_item` |
| 5 | footer counts strays when any, not when none | 0, n | `the_footer_counts_the_strays` (+ model: Snapshot.strays equals inbox strays) |
| 6 | `--read-only`: no act key bound, footer says read-only | every act key x every item kind; refs identical; CLI flag parses | `read_only_binds_no_act`, cli help test |
| 7 | detail keeps naming outside commands | run/orchestrate/merge named for a queued mission | `the_detail_names_the_commands_kept_outside` |
| 8 | TERM/HUP/INT: no new act, act in flight finishes, terminal restored, code | each of INT 130, TERM 143, HUP 129; raised before a key, raised during an act | `a_raised_signal_*`, restore through `scoped` |
| 9 | wake within 250 ms | Keys polls in slices of at most 250 ms (constant tested) | `the_poll_slice_is_at_most_250ms` |
| 10 | e2e TERM under a pty | no pty without new dependency: unit test with raised World instead; real pty run by hand with `script`, output in the report | as 8 |
| 11 | `Fixture::here` restores cwd after a panic | panic in closure | `here_restores_the_directory_after_a_panic` |
| 12 | no new dependency | Cargo.toml diff empty | `git diff --stat -- '*Cargo.toml'` |
