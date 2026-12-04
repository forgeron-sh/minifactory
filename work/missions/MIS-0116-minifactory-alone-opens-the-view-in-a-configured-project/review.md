# Review, MIS-0116

Reviewed head: cd79b74 (branch mis-0116, base 29b7df9).
Verdict: valid.
Blocking findings: none.
Chores: none.

## Checks, case applied (DEC-0093)

Case 1: `notes/checks.md` is complete and names b39f571; the only commit after it (cd79b74) adds `report.md` and `notes/checks.md`, no code. No CI red reported. The whole suite was not rerun.

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy -p minifactory-cli --all-targets -- -D warnings`: exit 0.
- `cargo test -p minifactory-cli --test cli -- --test-threads=2 bare_ help:: no_notebook view::pty`: 37 passed, 0 failed, 3.6 s for the whole filter (no test near 10 s).
- `cargo test -p minifactory-cli --bin minifactory failure:: init::tests`: 8 passed.
- `git grep -n "open_project\|no project configured here" crates/minifactory-cli/src`: `init.rs` (function, text, tests), `view.rs:578` (the one call), plus `overview/screen.rs:223`, an unrelated private fn of the same name.

## Checklist

| Line | Covering test |
|---|---|
| bare on a pipe = `--help`, four places | `help::bare_without_a_terminal_prints_what_help_prints_where_it_runs`, `bare_with_an_agent_role_puts_the_agents_circle_first_as_help_does` |
| bare `--json` | `help::bare_with_json_prints_the_help` |
| usage errors unchanged | `help::an_unknown_command_or_option_is_still_a_usage_error`, existing `errors.rs`, `exit_codes.rs` |
| pty: bare after init, q exits 0 | `view::pty::bare_after_init_opens_the_view_and_q_ends_it_with_0` |
| pty: refusal without init, both commands | `view::pty::bare_and_view_in_a_repository_without_init_refuse_in_three_lines` |
| pty: outside a repository | `view::pty::bare_outside_any_repository_says_there_is_no_project_here` |
| pty: `also` line, missing and broken `projects.toml` | `view::pty::a_listed_project_adds_the_view_all_line_and_a_missing_or_broken_file_changes_nothing_else` |
| plain form with `also` | `view::pty::the_plain_form_of_the_refusal_is_one_line_with_also` |
| pure function, four combinations | `init::tests` (four tests) |
| `Failure` also, three forms | `failure::tests` (four tests) |
| one caller | grep above |
| view on a pipe refuses first; old pty tests | existing `view` tests, passing (37 above include them) |
| view help, instructions/init help | `help::the_help_of_view_names_the_pages_in_sidebar_order_and_the_bare_command`, `the_help_of_instructions_names_five_roles_and_init_names_what_it_sets_up` |
| notebook line | `notebook::no_notebook_drive_says_there_is_no_archive_and_points_to_notes` |
| docs | rows at `docs/getting-started.md` lines 211, 215, 271 |

## Attacks

- Bare outside any repository on a pipe, built binary: help, exit 0, stderr empty, byte-identical to `--help`. Held.
- `--bogus`: exit 2, `invalid command line`, fix `minifactory --help`. Held.
- `notebook` outside a repository: still the store failure, unchanged. Held.
- Check order in `view::run` (terminal, then project, then role marker): read in the diff, only the open call was replaced. Held.
- `Failure` without `also`: byte equality asserted by `failure::tests`; JSON key absent. Held.

## Process checks

Tests before code in each of the four milestones (commit order). Every changed file is inside `touches` (plus the mission folder). No dependency added. No assertion weakened: the one changed assertion (`notebook`) is the one the mission names; the pty setup was moved into helpers.

## Notebook candidates

None.

## Notebook upkeep

NB-0261 stays open, as the mission says.
