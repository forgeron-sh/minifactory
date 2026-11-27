+++
id = "MIS-0043"
title = "overview: minifactory overview lists the projects of projects.toml, one read-only line each, and opens each project's view read-only"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0013", "DEC-0019", "DEC-0021", "DEC-0026", "DEC-0027", "DEC-0028", "DEC-0030"]
context = ["CLAUDE.md", "work/decisions/DEC-0030-the-overview-of-several-projects.md", "work/decisions/DEC-0028-the-view-acts-through-the-commands.md", "crates/minifactory-cli/src/view.rs", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-cli/src/view/app.rs", "crates/minifactory-cli/src/view/screen_tests.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/run.rs"]
touches = ["crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/overview.rs", "crates/minifactory-cli/src/overview/**", "crates/minifactory-cli/src/view.rs", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-cli/src/view/app.rs", "crates/minifactory-cli/src/view/tests.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/tests/cli/overview.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

DEC-0030 builds the hypervision of DEC-0019 point 2 as `minifactory overview`. Today `minifactory view` shows one repository, the one of the current directory. A human with several projects opens one terminal per project.

After this mission:
- `minifactory overview` reads the projects listed in `projects.toml`, in the user's configuration directory.
- It shows one line per project: running sessions, items waiting on the human, queued missions, strays.
- A project that cannot be read shows one `unreadable` line, and the others are shown as usual.
- Enter opens the selected project's `view` screen, read-only, over that project's store. `q` comes back.
- Without a terminal, or with `--json`, it prints the overview once.
- It writes nothing, in any project and in the configuration directory.

This is the whole of DEC-0030. Fetching, acts from the overview, and commands that edit `projects.toml` are later decisions.

## Scope

**Out of scope.**
- Acts in the overview or in an opened project: DEC-0030 keeps it read-only.
- `fetch`, `sync`, the network, the GitHub API: DEC-0030 reads local refs only.
- Starting, stopping or watching a session or the orchestrator.
- Commands that write `projects.toml`, and `~` expansion in its paths.
- Detecting two entries that are worktrees of one repository.
- Reading projects in parallel threads.
- Showing the project's path in the opened project's header: the overview line shows it.
- `session.rs`, `run.rs`, `inbox.rs`, `orchestrate.rs`: used as they are.
- NB-0142 and NB-0143: MIS-0041 takes them.

**Accepted risks.**
- A project written while it is read may show a half-written group for one reading: the store's readers take no lock, as `view` already accepts. The next reading shows the end state.
- With many projects one reading pass may exceed two seconds; the screen then refreshes less often (DEC-0030).
- The opened project's footer says `q quit`, though `q` goes back to the overview.

**Review focus.**
- A write anywhere: a ref, a lock file, `projects.toml` or another file, in any project (milestones 2 and 4).
- A detail read from the process directory instead of the opened project's store (milestone 3).
- One unreadable project that hides, empties or stops the others (milestone 2).
- The Windows path of `projects.toml` computed with Unix separators (milestone 1).
- A terminal left in raw mode or the alternate screen after leaving a project, an error inside a project, or a signal (milestone 4).

## Milestones

1. **The projects file, tests first.** A new module `overview/projects.rs` gives the location of `projects.toml` and its list of projects. The location is the directory `run::config_location` (exists, pub) gives for `agent.toml`, with `projects.toml` as the file name, built as text so the Windows form keeps `\` on any host. A `Project` has a `name` and an absolute `path`. The file is TOML with an array `projects` of tables with `path` (required) and `name` (optional, the last component of `path` by default), in file order. Refusals, each one `Failure` line naming the file: the file is missing (the line names the path and shows a one-entry example of the format); the file has no project; a `path` is relative; a key other than `path` and `name`; two projects with the same name, given or by default (the line names both paths); the TOML does not parse. Unit tests written first: the location on Unix with `XDG_CONFIG_HOME`, with `HOME` only, and on Windows with `APPDATA`, as exact paths; a valid file with two projects, one named and one by default; each refusal above. Leaves the reading of projects to milestone 2.

2. **Each project read on its own, and the printed overview, tests first.** A new module `overview/model.rs` reads every project of the list at the clock `now`. For each, it opens the store with `Store::discover` on its `path` at every reading, then calls `view::model::read` (exists, reuse it), and keeps one `Line`: name, path, and either the counts (running, waiting, queued, strays) or the error. The text of a readable line is `<name>  running <n>  waiting <n>  queued <n>  <path>`, with `  strays <n>` before the path when there are any. An unreadable one is `<name>  unreadable: <error and cause on one line>  <path>`. A path that does not exist, a directory outside any repository, and a store that fails to read each give an unreadable line; every other project is still read. `minifactory overview` is added to `cli.rs` and `main.rs`. When stdout is not a terminal or `--json` is given, it prints the lines once and exits 0; `--json` gives `{"projects": [...]}` with `name`, `path`, `running`, `waiting`, `queued`, `strays` and `error` (null when readable). It opens no store from the current directory. Unit tests on stores made as `view/tests.rs` makes them; end-to-end tests in `tests/cli/overview.rs` with `XDG_CONFIG_HOME` set for the child: two seeded projects and one missing path; a path outside any repository; each refusal of milestone 1 through the binary; a run from a directory outside any repository; the output of `git for-each-ref` and the list of files in each project and in the configuration directory identical before and after. Leaves the screen to milestone 4.

3. **The view's detail read from its own store, tests first.** `read::board` and `read::show` (exist) are split into `read::board_in(store, input)` and `read::show_in(store, input)`, which they call, with their output and their tests unchanged. The view's detail no longer opens the store of the process directory: `view::model::detail` reads from the repository the screen's `Snapshot` was read from, which the `Snapshot` keeps. `App::open` and `App::refresh` (exist in `view/app.rs`) pass it. `minifactory view` shows the same detail as before. Tests written first: a detail of a mission and of a question read while the process directory is another repository, equal to `board` and `show` run in the fixture's repository; the existing detail tests of `view/tests.rs` keep their assertions. If the `Snapshot` cannot carry its repository without changing what `view` draws, stop and say so in the report.

4. **The screen and opening a project, tests first.** In a terminal, `overview` takes the screen with `view::scoped` and a `session::Watch`, as `view::run` does (exists, follow it). The overview draws a header (`minifactory overview`, the number of projects, the time of the reading), one line per project as in milestone 2, a status line and a footer with its keys. Up and down move, `r` reads every project now, the loop reads every `view::REFRESH`, `q` quits. Ctrl-C, at the overview or in an opened project, shows DEC-0030's confirmation line; a second Ctrl-C or `y` ends the overview with code 0, any other key removes the line and writes nothing. To tell Ctrl-C from `q` in an opened project, `view::Exit` gains a variant for the Ctrl-C key (for example `Exit::Interrupt`); `minifactory view` alone treats it as `Exit::Quit`, so its behaviour and tests stay unchanged. Enter on a readable project runs `view::event_loop` (exists, reuse it) read-only, over a `World` for that project's store, until it returns: `Exit::Quit` comes back to the overview, the Ctrl-C variant shows the confirmation over the overview, `Exit::Signal` ends the overview with its code, and an error comes back with the error on the status line. Enter on an unreadable project opens nothing and puts its error on the status line. `view.rs` changes only the visibility of what the overview reuses. Tests written first, with ratatui's `TestBackend` and a scripted `Input` as in `view/screen_tests.rs`: the drawn lines with one unreadable project; Enter, the opened project's header, `q` back, `q` out; Ctrl-C then Ctrl-C, Ctrl-C then `y`, and Ctrl-C then Esc, at the overview and in an opened project; Enter on an unreadable project; every act key of DEC-0028 pressed in an opened project, with its refs byte-identical; an error while a project is open; a raised signal ending with the code `run` gives and the terminal given back; a detail opened in a project that is not the process directory showing that project's board.

## Checklist

- [ ] The location of `projects.toml` is exact on Unix with `XDG_CONFIG_HOME`, with `HOME` only, and on Windows with `APPDATA`, shown by unit tests (milestone 1).
- [ ] Each refusal of the file (missing, no project, relative path, unknown key, duplicate name, invalid TOML) is one line naming the file, and the missing-file line names the path and the format, shown by unit tests and through the binary.
- [ ] `minifactory overview` without a terminal prints one line per project in file order, with the counts of `view::model::read` for each, shown by an end-to-end test on two seeded projects whose counts differ.
- [ ] A missing path, a path outside any repository, and a store that fails to read each give one `unreadable` line, and the other projects keep their counts, shown by tests that fail if one bad project stops the reading.
- [ ] `--json` gives one object per project with `name`, `path`, `running`, `waiting`, `queued`, `strays` and `error`, shown by an end-to-end test.
- [ ] `overview` run from a directory outside any repository works, shown by an end-to-end test.
- [ ] `overview` writes nothing: the refs and the files of each project, and the files of the configuration directory, are identical before and after, in the printed form and in the screen with every act key pressed in an opened project, shown by tests.
- [ ] Enter opens the selected project's view read-only over its own store, `q` comes back, and `q` at the overview quits, shown by a drawing test.
- [ ] A detail opened in a project shows that project's `board` or `show`, not the process directory's, shown by a test with the process directory in another repository; `minifactory view`'s detail is unchanged, shown by its existing tests.
- [ ] Ctrl-C at the overview or in an opened project shows the confirmation line; a second Ctrl-C or `y` quits with code 0 and the terminal given back; any other key stays and writes nothing; `minifactory view` alone still quits on one Ctrl-C, shown by tests.
- [ ] Enter on an unreadable project, and an error while a project is open, leave the overview running with the error on the status line, shown by tests.
- [ ] A signal ends the overview, opened project or not, with `run`'s exit code and the terminal given back, shown by a test.
- [ ] `read::board` and `read::show` keep their output, shown by their existing tests with their assertions unchanged.
- [ ] No new dependency, shown by the diff of the `Cargo.toml` files.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `overview` and `view` tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0030 is the design. DEC-0028 says what `--read-only` does.
- `view.rs`, `view/model.rs`, `view/app.rs` are the code to reuse: `scoped`, `Keys`, `event_loop`, `REFRESH`, `model::read`, the read-only `App`.
- `view/screen_tests.rs` shows the scripted `Input` and the `TestBackend` tests to follow.
- `read.rs` holds `board` and `show`, which milestone 3 splits.
- `run.rs` holds `config_location`, `ConfigVars` and `Platform`, used as they are.

**Choices made by the author.**
- One module `overview` with `projects.rs` and `model.rs`, because the view's files are shared with MIS-0041.
- The opened project is the view's own loop, so its keys, read-only mode and signals cannot drift from `view`.
- The store is opened again at each reading, so a project created after the start shows up without a restart.
- The printed form exists so the command is tested end to end without a pseudo-terminal.

**Existing code to reuse.** `view::model::read`, `view::event_loop`, `view::scoped`, `view::Keys`, `session::Watch`, `run::config_location`, `view/tests.rs`'s `Fixture`: all exist. Making a module or an item `pub(crate)` in `view.rs` is the only change there.

**Stop conditions.**
- If `run::config_location` cannot give the Windows path of `projects.toml` without changing `run.rs`, stop and say so.
- If a new dependency is needed, stop and say so.
- If a change is needed outside `touches`, stop and say so.
- If DEC-0030 is still `proposed` when you start, stop: the mission waits for it.

**Notebook.** No open note is settled here. NB-0143 (no pty test) stays open: the printed form tests the binary, not the terminal wiring.

**Parallel work.**
- MIS-0041 (NB-0140 to NB-0143) may change `view/app.rs` (the hold key on a done mission), `view.rs` or its tests, and the author's skill. This mission changes `view/app.rs` only in `open` and `refresh`, and `view.rs` only in visibility. Run it after MIS-0041 is merged.
- MIS-0042 (DEC-0029, lane, difficulty and model in the store) changes `show` in `read.rs` and the reading of `agent.toml` in `run.rs`, and may change `cli.rs` and `main.rs`. This mission adds one subcommand, splits `board` and `show` without changing their text, and calls `run::config_location` without changing it. Run it after MIS-0042 is merged, and keep the line MIS-0042 adds to `show`.
