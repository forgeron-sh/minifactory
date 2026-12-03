# Report, MIS-0116

`minifactory` alone now opens the view on a terminal in a configured project, refuses with exit 1 and the fix when there is none, and prints the help (exit 0, store unread) without a terminal or with `--json`. `minifactory view` refuses an unconfigured repository through the same function, `init::open_project`. The stale help words and the `notebook` line are changed. Eight commits, tests before code for each of the four milestones (`git log --oneline 29b7df9..HEAD`). The full run is in `notes/checks.md` (all green, commit b39f571).

## Checklist, line by line

1. Bare on a pipe prints what `--help` prints, in four places: `help::bare_without_a_terminal_prints_what_help_prints_where_it_runs` (configured, git without init, outside) and `bare_with_an_agent_role_puts_the_agents_circle_first_as_help_does` (role coder). Red before the code, green after.
2. `--json` alone: `help::bare_with_json_prints_the_help`.
3. Usage errors unchanged: `help::an_unknown_command_or_option_is_still_a_usage_error` (passes before and after: it guards preserved behaviour) and the unchanged `errors.rs`, `exit_codes.rs` (in the full run).
4. Bare after `init` on a pty, `q` gives 0: `view::pty::bare_after_init_opens_the_view_and_q_ends_it_with_0` (passes before the milestone 3 code too, since milestone 2 already routed bare to `view::run`: it guards the wiring).
5. Refusal in a git repository without `init`, both commands, three lines, exit 1, no alternate screen: `view::pty::bare_and_view_in_a_repository_without_init_refuse_in_three_lines`.
6. Outside a repository: `view::pty::bare_outside_any_repository_says_there_is_no_project_here`.
7. `projects.toml` listing one project, missing, invalid TOML: `view::pty::a_listed_project_adds_the_view_all_line_and_a_missing_or_broken_file_changes_nothing_else` (also checks `view` and outside a repository). `XDG_CONFIG_HOME` and `HOME` are a temporary directory.
8. Plain form, one line ending `; also: minifactory view --all`: `view::pty::the_plain_form_of_the_refusal_is_one_line_with_also`.
9. Pure refusal function, four combinations, exit 1: `init::tests::no_repository_and_no_project_listed`, `..._a_project_listed`, `no_project_drive_and_no_project_listed`, `..._a_project_listed`.
10. `Failure` with `also`, three forms, with and without: `failure::tests` (four tests; the without case passes before the change and guards the bytes).
11. One caller: `git grep -n "open_project\|no project configured here" crates/minifactory-cli/src` gives `init.rs` (the function, the refusal text, its tests) and `view.rs:578` (the one call). It also shows `overview/screen.rs:223`, an unrelated private `open_project` of the `view --all` screen that opens the selected project; it does not touch the refusal.
12. `view` on a pipe refuses for the terminal first: the existing tests of `tests/cli/view.rs` pass unchanged (the check stays first in `view::run`).
13. Existing pty tests pass unchanged (q, TERM, HUP, INT, closing the controller, `view --all`): `view::pty` in the full run. Only the setup was moved into the helpers `pty_pair` and `drain_of`, no assertion touched.
14. `view --help` names the pages in order, `Settings on ,`, says `minifactory` alone opens it, lacks the old phrase: `help::the_help_of_view_names_the_pages_in_sidebar_order_and_the_bare_command`.
15. `instructions --help` has `steward`; `init --help` and the `init` line of `--help` name the project drive and `rules.toml` (the top-level line says `authority, rules.toml and the project drive`): `help::the_help_of_instructions_names_five_roles_and_init_names_what_it_sets_up`.
16. `notebook` without the drive: `notebook::no_notebook_drive_says_there_is_no_archive_and_points_to_notes` (renamed, assertion replaced as the mission says; its JSON assertions are unchanged).
17. Docs: `git grep -n "no notebook archive\|no project configured here" docs/getting-started.md` gives lines 211 (new `minifactory` row), 215 and 271 (the two `notebook` rows).
18. fmt, clippy and tests: see `notes/checks.md`.
19. This report.

## Rulings

- Bare with a JSON form chosen by the environment (`MINIFACTORY_FORM=json`) also prints the help on a terminal, as `--json` does: `json` is computed once. Cost if wrong: a script that sets the variable and expects the view gets help.
- The help of bare is produced by parsing `--help` with the same command, so it is the same bytes as `--help` by construction.
- An error reading the drives is `cannot read the project drive` (fix none), exit 1. No test: a corrupt drive ref would need a hand-written ref, the same case as NB-0261.
- A StoreError other than `NoRepository` in `open_project` is matched by one variant, the other variants all giving `cannot open the git repository`, the safe answer (comment in the code).

## Reviewer notes

- The `view` help names Notes, Project and Settings on `,` before MIS-0117 builds them, as the mission accepts.
- `Failure` gained one field, so `Failure::new` and `store_or` are the only constructors; no other literal exists.
- The scratchpad of this session is shared with the other coder: my result files were overwritten by me only.

## Notebook candidates

None.
