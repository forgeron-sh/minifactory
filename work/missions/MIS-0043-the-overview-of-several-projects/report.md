Complete: 16 of 16 checklist lines covered; format, lint and tests pass on the final commit (hash in the message to the parent session).

## What was built

**M1.** `overview/projects.rs`: `location` (the directory of `run::config_location`, file name `projects.toml`, built as text on Windows), `path` (from the environment), `load`, `parse`, `missing`, and `Project { name, path }`. Each refusal is one `Failure` that names the file.

**M2.** `overview/model.rs`: `Line`, `Counts`, `read_all`, `open`. Each project is opened with `Store::discover` at every reading, then read by `view::model::read`; a failure becomes that project's `unreadable` line only. `overview::run` prints the lines (text, or `{"projects": [...]}` with `--json` or without a terminal) and opens no store from the current directory. `overview` is a subcommand in `cli.rs` and `main.rs`.

**M3.** `read::board_in` and `read::show_in` (`board` and `show` call them). `view::model::Snapshot` keeps `repository`, the directory its store was opened from; `view::model::detail(snapshot, id)` re-opens that repository. `App::open` and `App::refresh` pass the snapshot.

**M4.** `overview/screen.rs`: `Screen` (keys, confirmation, status line, drawing) and `overview_loop`. Enter runs `view::event_loop` read-only over a `World` (`Opened`) holding that project's store. `view::Exit::Interrupt` and `view::interrupts` are new; `view::run` treats `Interrupt` as `Quit`. `overview::screen` takes the terminal with `view::scoped` and a `Watch`, as `view::run` does.

## Checklist

| Line | Tests | Variants | Evidence |
|---|---|---|---|
| Location of `projects.toml` | `overview/projects_tests.rs`: `on_unix_the_file_is_in_xdg_config_home...`, `on_unix_with_home_only...`, `on_unix_with_neither...`, `on_windows_the_file_is_in_appdata...` | XDG, HOME only, relative XDG ignored, neither, Windows with and without a trailing `\`, exact paths | 13 tests in the file pass |
| Each refusal is one line naming the file | `projects_tests.rs` (missing, no project, relative, no path, unknown key in an entry and at top level, duplicate given/default, invalid TOML, wrong types); `tests/cli/overview.rs::each_refusal_of_the_file...` | each refusal, text and `--json`, through the binary | missing-file line holds the path and `[[projects]]` / `path = "/` |
| Printed overview, one line per project in file order | `tests/cli/overview.rs::it_prints_one_line_per_project...` (alpha: queued 2; beta: waiting 1; gone: unreadable); `model_tests::a_readable_project_has_the_counts_view_reads` | counts equal `view::model::read`'s; order; strays suffix | exact lines asserted |
| Missing path, outside a repository, failed read give one unreadable line, the others keep their counts | `model_tests::a_missing_path_a_path_outside_a_repository_and_a_corrupt_store...` (bad projects at the start, middle and between good ones), `tests/cli/overview.rs::a_path_outside_any_repository...` | the three causes | the corrupt store loses the object a mission ref points to; a junk ref would only be a stray (see surprises) |
| `--json` | `tests/cli/overview.rs::json_gives_one_object_per_project...`, `model_tests::the_json_of_a_line...` | readable and unreadable; every key present | error null when readable |
| Runs outside a repository | `tests/cli/overview.rs::it_runs_from_a_directory_outside_any_repository...` | outside any repository; inside another repository (not listed) | |
| Writes nothing | `tests/cli/overview.rs::it_writes_nothing...` (`state_of` of both projects, refs, files of the configuration directory and of a plain directory, text and `--json`); `screen_tests::every_act_key_pressed_in_an_opened_project_writes_nothing_anywhere` (refs of both projects) | printed form; screen with `a v x u d h 1 y`, Enter, Esc on 8 rows of each of 4 sections, on a fixture with a question, a draft, a held mission, a proposed decision, a problem mission and queued missions | |
| Enter opens read-only over its own store, `q` back, `q` quits | `screen_tests::enter_opens_the_project_read_only...`, `the_second_project_opens_over_its_own_store` | first and second project | header `minifactory view <dir>`, `read-only` in the footer |
| Detail from the project's `board` or `show` | `view/tests.rs::the_detail_is_read_from_the_repository_of_the_snapshot...`, `the_screen_opens_and_refreshes_a_detail...`, `screen_tests::a_detail_opened_in_a_project_that_is_not_the_process_directory...`; existing `the_detail_of_a_mission_is_the_text_of_board...` | mission and question; open and refresh; process directory in another repository | fail before the code commit (section 5) |
| Ctrl-C confirmation | `screen_tests::ctrl_c_asks_once...` | at the overview and in an opened project; second Ctrl-C, `y`, Esc, `q`, `x`, Down, Enter; refs unchanged; `view/tests.rs::ctrl_c_ends_the_loop_as_an_interrupt_and_q_as_a_quit` | `minifactory view` alone: see section 9 |
| Enter on unreadable, error while open | `screen_tests::enter_on_an_unreadable_project...`, `an_error_while_a_project_is_open...` | status line; other projects still shown | |
| Signal | `screen_tests::a_signal_ends_the_overview...` | INT, TERM, HUP; at the overview and in an opened project; terminal restored (alternate screen left, cursor shown) | codes 130, 143, 129 |
| `board` and `show` keep their output | `view/tests.rs::board_in_and_show_in_print_what_board_and_show_print`; `tests/cli/read.rs` unchanged | | passes in the tests commit already: it guards preserved behaviour |
| No new dependency | `git diff f251af7 -- '*Cargo.toml' Cargo.lock` is empty | | |
| `cargo fmt`, `clippy`, `cargo test --workspace`, five runs | section 4 | | |
| This report maps each line | this table | | |

## Commands on the final commit

| Command | Result |
|---|---|
| `cargo fmt --check` | no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | no output |
| `cargo test --workspace` | bin 270 passed; `cli` 374 passed, 1 ignored (as before); model and store 252 passed; 0 failed |
| five times in a row: `cargo test -p minifactory-cli --bin minifactory -- overview view::` and `--test cli -- overview view` | 5 of 5 runs passed: bin 84 passed each, `cli` 27 passed each, 0 failed |

## Tests run against the code before the change

New tests that fail before their code commit (run on each tests commit): M1 all 13 new tests; M2 the six end-to-end tests and the six model tests that read; M3 `the_detail_is_read_from_the_repository...` (shows the other repository's mission) and `the_screen_opens_and_refreshes...`; M4 all 12 screen tests and `ctrl_c_ends_the_loop_as_an_interrupt...`. `board_in_and_show_in_print_what_board_and_show_print` passes in its tests commit because the split is already complete there; it guards preserved behaviour. The old code was the stub of each tests commit, so no worktree was needed.

## Commits that changed tests

- M3 tests commit: two existing tests in `view/tests.rs` call `detail(&read_seeded(&f), id)` instead of `detail(id)`. Setup only; both assertions are unchanged.
- `model_tests.rs`: the helper that makes a store fail to read was rewritten after the tests commit, because a junk ref is read as a stray, not as a failure. It is a fixture change; no assertion was weakened.

## Decisions where the mission left room

- **JSON counts of an unreadable project are `null`**, and `error` is the line's text. Cost if wrong: a script that expects zeros.
- **A key other than `projects` at the top of the file is refused** like an unknown key in an entry. Cost: a person who adds a comment-like key is refused.
- **A project path is judged with `Path::is_absolute`** (a host path); only the location of the file uses the Windows rule. A root path with no last component is named by its whole text.
- **Ctrl-C is caught in `view::event_loop` before `App::press`**, so `app.rs` changes only in `open` and `refresh`. `Exit::Interrupt` is returned in every mode, which is what `press` already did with `Flow::Quit`. `view.rs` therefore changes more than visibility: the variant, `interrupts`, and the check in the loop.
- **`Store` is not `Clone`**, so the `Snapshot` keeps the directory and `detail` opens the store again, as the commands did.
- **The panic hook and the signal watch of `view::run` are repeated in `overview::screen`** (about fifteen lines) rather than moved into a shared function in `view.rs`, which the mission limits to visibility. Cost: two places to keep in step.
- Visibility changes in `view.rs`: `act`, `model` and `tests` are `pub(crate)`; `Fixture::path` is `pub`.

## Assumptions that turned out false

- The mission says the Snapshot can carry its repository; it does, as a path.
- A ref that holds no entity is not a failing store: `inbox` reports it as a stray (the overview shows `strays <n>`). A failing read needs a missing object.

## Not done, and why

- No pseudo-terminal test of `overview` (NB-0143 stays open): `view::run`'s mapping of `Exit::Interrupt` to a quit, and `overview::screen`'s wiring of raw mode and signals, are covered through `event_loop` and `overview_loop` with the test backend, not through a terminal.
- Windows is covered by the location test on any host; the screen itself was not run there.

## Notebook candidates

- `crates/minifactory-cli/src/overview/screen.rs` and `view.rs` repeat the panic-hook and `Watch` setup; a shared `view::with_terminal` would remove it (a later mission, since `view.rs` is shared with MIS-0041).
- The opened project's footer says `q quit` though `q` goes back (accepted risk in the mission).
