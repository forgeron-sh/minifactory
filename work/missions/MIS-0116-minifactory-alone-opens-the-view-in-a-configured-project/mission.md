+++
id = "MIS-0116"
title = "Command line: `minifactory` alone opens the view in a configured project, says so when there is none, and the stale help and notebook words go"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0068", "DEC-0041", "DEC-0030", "DEC-0052", "DEC-0046", "DEC-0051"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/decisions/DEC-0041-each-reader-gets-its-own-output.md",
  "work/spikes/2026-12-03/view-model-delta.md",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
]
touches = [
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/failure.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
  "crates/minifactory-cli/tests/cli/help.rs",
  "crates/minifactory-cli/tests/cli/notebook.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Today `minifactory` with no subcommand is a usage error, exit 2, whose reason is the `about` text (`cli.rs:14`, `main.rs:360-376`, `failure.rs:140-166`), and a git repository where `minifactory init` never ran opens the view as an empty project. After this mission, `minifactory` alone opens the view on a terminal in a configured project (a repository whose store holds the project drive, DEC-0052), refuses with exit 1 and the fix when there is none, and prints the help with exit 0 without a terminal; `minifactory view` refuses an unconfigured repository with the same words, through the same function. The stale words outside the view go too (DEC-0068 "Words" and its sidebar bullet): the `view`, `instructions` and `init` help, and `minifactory notebook` no longer tells a human to create a notebook drive. The human observes it by typing `minifactory` in a project, in a plain git repository and outside any repository.

## Scope

**Out of scope.**
- Every change inside the view's screen: Notebooks to Notes, the Project page, Settings on `,`, the warning line under the project selector, the stale words in the view's code comments (`view.rs:1-2`, `view/model.rs`): MIS-0117. This mission edits `view.rs` only in `run`.
- The configured-project check on any command other than bare `minifactory` and `minifactory view` (single project): DEC-0068 says the other commands are unchanged. `status`, `list`, `notes` and the rest still open any git repository.
- `minifactory view --all`, and a project opened from the view's selector or from `view --all` that has no project drive: they open as today (DEC-0030 keeps `view --all`'s screen).
- `minifactory note import`'s refusal without a `notebook` drive (`note/import.rs:859-860`): it still names `drive create --name notebook`, since importing needs that drive; the constant `notebook::CREATE` stays for it.
- The audit's other gaps (the next command, acts, phases, tickets): MIS-0117 to MIS-0121.

**Accepted risks.**
- A project drive whose ref cannot be read is skipped by `Store::project_drive` (NB-0261), so such a repository reads as unconfigured and the refusal names `minifactory init`, which creates a second project drive: accepted, only a hand-written or corrupted ref does this, and NB-0261 stays open for its own mission.
- The `view` help names the pages of DEC-0068's table (Notes, Project, Settings on `,`) while MIS-0117, in the same wave, builds them: until both merge, the help may be ahead of the screen. Accepted, DEC-0068 is the authority and the two land in the same wave.
- `minifactory --json` alone on a terminal prints the help, not the view: a choice of this mission (Notes), not a contradiction of DEC-0068, which speaks of `minifactory` alone.

**Review focus.**
- The order of the checks in `view::run`: terminal first, then the project, then the role marker; `view` outside a repository without a terminal still refuses for the terminal (milestone 3).
- The bare command without a terminal must never read the store: help, exit 0, even outside a repository (milestone 2).
- The extra `→ minifactory view --all` line appears only when `projects.toml` lists at least one project, and a missing or broken `projects.toml` changes nothing else (milestones 1 and 3).
- The plain and JSON forms of a failure with no second fix are byte for byte unchanged (milestone 1).
- Tests that read `projects.toml` set `XDG_CONFIG_HOME` and `HOME` to a temporary directory, so the developer's own file never decides a result (milestone 3).

## Milestones

1. **The refusal for no configured project, as a pure function, tests first.** A `Failure` may carry one more command after its fix, the `also` line: the human form prints it as one more `  → <command>` line after the fix, the plain form appends `; also: <command>` after `; fix: <command>`, and both JSON forms (`json_flat` and `json_value`) gain the key `"also"` only when it is set; a failure without it prints exactly what it prints today in all three forms. A pure function in `init.rs` builds the refusal from two facts, why there is no project (no git repository, or a repository without the project drive) and whether `projects.toml` lists a project: no repository gives what `no project here`, why `not a git repository`, fix `cd into a project, or git init then minifactory init`; no project drive gives what `no project configured here`, why `this repository has no project drive`, fix `minifactory init`; a listed project adds the `also` line `minifactory view --all`; the exit code is 1 in all four combinations. Unit tests in `failure.rs` (the three forms, with and without `also`) and in `init.rs` (the four combinations), each failing before the code. Leaves reading the store and `projects.toml` to milestone 3.

2. **`minifactory` with no subcommand, without a terminal, prints the help, tests first.** With no subcommand, and stdout not a terminal, `minifactory` prints on stdout exactly what `minifactory --help` prints in the same environment (the agents' circle first when the role marker names an agent role, as `help::command` decides) and exits 0, with nothing on stderr and without opening the store, so it does the same outside any repository. `minifactory --json` with no subcommand does the same, terminal or not. The parse of every other command line is unchanged: an unknown option or command still exits 2 with `invalid command line`. End-to-end tests in `tests/cli/help.rs`, written first and failing before the code: bare in a configured project, in a git repository without `init`, outside any repository, and with `MINIFACTORY_ROLE=coder`, each compared with `--help` from the same directory and environment; `--json` alone; and `no-such-command` still exiting 2. Leaves the terminal path to milestone 3.

3. **On a terminal, `minifactory` alone and `minifactory view` open a configured project or refuse, through one function, tests first.** One function in `init.rs`, `open_project`, opens the store of the current directory and returns it when the store holds the project drive (`Store::project_drive`, exists, reuse it), else the refusal of milestone 1; it reads `projects.toml` with `overview::projects::path` and `load` (exist, reuse them), and any error there, or an empty list, means no `also` line. A store error other than no repository is the existing `cannot open the git repository` failure, and an error reading the drives is a failure naming the project drive, exit 1. `view::run` calls it after its terminal check and before reading the role marker, in place of `init::open`. `minifactory` alone with stdout a terminal calls `view::run` as `minifactory view` does (not a copy of it). End-to-end tests on the pseudo-terminal of `tests/cli/view.rs` (its `pty` module exists, reuse it), each with `XDG_CONFIG_HOME` and `HOME` on a temporary directory, written first: bare after `init` draws the view and `q` exits 0; bare and `view` in a git repository without `init` print `no project configured here` and `→ minifactory init`, exit 1, without entering the alternate screen; bare outside any repository prints `no project here`; with a `projects.toml` listing one project the refusal ends with `→ minifactory view --all`; with `MINIFACTORY_FORM=plain` the refusal is one line ending `; also: minifactory view --all`. If the pseudo-terminal cannot show the refusal (the child writes nothing the drain reads), stop and say so in the report.

4. **The stale words go, tests first.** The `view` help names its pages in sidebar order (Home, Inbox, Initiatives, Missions, Sessions, Drives, Notes, Decisions, Questions, Project, and Settings on `,`), says that `minifactory` alone opens it in a configured project, and no longer says "what is queued and what was done"; its `--all` sentences stay. The `instructions` argument help names five roles: author, coder, reviewer, fixer or steward. The `init` help in `cli.rs` and its summary in `help.rs` say what `init` sets up: the authority, the `/.minifactory/` exclusion, `.minifactory/rules.toml` when missing, and the project drive, and so does the module comment of `init.rs`. `minifactory notebook` with no drive named `notebook` prints, in every form but JSON, the one line `no drive named notebook: this project has no notebook archive; minifactory notes lists the notes`, exit 0, its JSON unchanged. `docs/getting-started.md` gains a row `minifactory` above the `minifactory view` row, saying what milestones 2 and 3 do, and its two `notebook` rows (the command table and the plain-form table) give the new line. End-to-end tests in `help.rs` and `notebook.rs`, each failing before the change.

## Checklist

- [ ] With stdout a pipe, `minifactory` with no subcommand prints on stdout what `minifactory --help` prints in the same directory and environment, exit 0, stderr empty, in a configured project, in a git repository without `init`, outside any repository, and with `MINIFACTORY_ROLE=coder`; shown by end-to-end tests in `tests/cli/help.rs` that fail before the change.
- [ ] `minifactory --json` with no subcommand prints the help on stdout, exit 0; shown by an end-to-end test in `tests/cli/help.rs`.
- [ ] Still unchanged: `minifactory no-such-command` and `minifactory --no-such-option` exit 2 with `invalid command line` and the fix `minifactory --help`; shown by the existing tests in `tests/cli/errors.rs` and `exit_codes.rs` passing unchanged, plus one end-to-end test for `no-such-command` in `tests/cli/help.rs`.
- [ ] On a pseudo-terminal, after `minifactory init`, `minifactory` alone enters the alternate screen, draws the view, and `q` ends it with exit 0 and the terminal restored; shown by an end-to-end test in the `pty` module of `tests/cli/view.rs`.
- [ ] On a pseudo-terminal, in a git repository without `init`, both `minifactory` alone and `minifactory view` print `✗ no project configured here`, `this repository has no project drive` and `→ minifactory init`, exit 1, and never write the escape that enters the alternate screen; shown by end-to-end tests in the `pty` module.
- [ ] On a pseudo-terminal, outside any git repository, `minifactory` alone prints `✗ no project here`, `not a git repository` and `→ cd into a project, or git init then minifactory init`, exit 1, without entering the alternate screen; shown by an end-to-end test in the `pty` module.
- [ ] On a pseudo-terminal without `init`, with a `projects.toml` listing one project, the refusal has a last line `→ minifactory view --all`; with no `projects.toml`, and with a `projects.toml` that is not valid TOML, it has no such line and is otherwise the same; shown by end-to-end tests in the `pty` module, each with `XDG_CONFIG_HOME` and `HOME` on a temporary directory.
- [ ] With `MINIFACTORY_FORM=plain` on a pseudo-terminal without `init` and with a listed project, the refusal is one line `minifactory: no project configured here: this repository has no project drive; fix: minifactory init; also: minifactory view --all`; shown by an end-to-end test in the `pty` module.
- [ ] The refusal is built by one pure function in `init.rs` from the two facts, and its four combinations (no repository or no project drive, a project listed or not) give the what, why, fix and `also` above, exit 1; shown by unit tests in `init.rs`.
- [ ] A `Failure` with an `also` command prints it as one more `→` line in the human form, `; also: <command>` in the plain form, and an `"also"` key in both JSON forms; a `Failure` without one prints, in each of the three forms, the same bytes as before (no `also` key in JSON); shown by unit tests in `failure.rs`.
- [ ] `minifactory` alone and `minifactory view` reach the configured-project check through the one function `init::open_project`, the only caller of the refusal; shown by `git grep -n "open_project\|no project configured here" crates/minifactory-cli/src`, whose hits are the function, its tests, and its one call in `view::run`.
- [ ] Still unchanged: `minifactory view` and `minifactory view --read-only` with stdout a pipe refuse with `view needs a terminal`, exit 1, inside and outside a repository, before any store read; shown by the existing tests of `tests/cli/view.rs` passing unchanged.
- [ ] Still unchanged: every existing `pty` test of `tests/cli/view.rs` (q, TERM, HUP, INT, closing the controller, `view --all`) passes on a repository after `init`.
- [ ] `minifactory view --help` names Home, Inbox, Initiatives, Missions, Sessions, Drives, Notes, Decisions, Questions, Project and Settings, says that `minifactory` alone opens the view, and does not contain `what is queued and what was done`; shown by an end-to-end test in `tests/cli/help.rs`.
- [ ] `minifactory instructions --help` contains `steward`, and `minifactory init --help` and the `init` line of `minifactory --help` name the project drive and `rules.toml`; shown by end-to-end tests in `tests/cli/help.rs`.
- [ ] `minifactory notebook` in a project with no drive named `notebook` prints the one line `no drive named notebook: this project has no notebook archive; minifactory notes lists the notes`, exit 0, and no longer contains `drive create`; its `--json` output is unchanged; shown by the updated `no_notebook_drive_says_how_to_create_it` in `tests/cli/notebook.rs` (renamed to say what it now checks).
- [ ] `docs/getting-started.md` has a `minifactory` row saying what the bare command does on a terminal, without one, and in a repository without the project drive, and its two `notebook` rows give the new line; shown by `git grep -n "no notebook archive\|no project configured here" docs/getting-started.md`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Context.** DEC-0041 gives the three forms of a failure that milestone 1 extends: its JSON "only adds fields", which is why `also` is a new key present only when set. The audit (`work/spikes/2026-12-03/view-model-delta.md`, sections "`minifactory` with no subcommand" and "No project configured, precisely") verified today's outputs and where each comes from. `main.rs` holds the parse and the usage path; `view.rs` holds `run` and its terminal check; `tests/cli/view.rs` holds the pseudo-terminal harness (`Viewer`), which runs `init` and waits for a first drawing, so the refusal tests need a sibling helper that waits for the exit and returns the code and everything the terminal received.

**Choices made by the author** (each a point DEC-0068 leaves open):
- The second fix is a field `also` of `Failure`, printed as a second `→` line, `; also:` in the plain form and an `"also"` key in JSON only when set: DEC-0068 asks for "one more line", and DEC-0041 allows JSON to add fields only.
- The why of the second case is `this repository has no project drive`: DEC-0068 gives the what (`no project configured here`) and the fix, and every failure has a why.
- "On a terminal" means stdout is a terminal, the test `view::run` already makes; the form of the refusal is the reader's as for any failure (human on a terminal, `MINIFACTORY_FORM` in tests).
- `minifactory --json` with no subcommand prints the help whatever the terminal: `--json` asks for printed output, and a script must never open a screen.
- `view::run` checks the terminal first, then the project, then the role marker, so `view` outside a repository without a terminal still answers `view needs a terminal` (the existing `view_refuses_before_it_reads_the_store` stays true).
- `projects.toml` "lists projects" when `load` returns at least one project; a missing, unreadable or invalid file gives no `also` line and no error, since the refusal is about this repository.
- The `notebook` line keeps its start `no drive named notebook`, so the tests that assert that start (`tests/cli/forms.rs:224`, `tests/cli/notebook.rs:484`, `tests/cli/note_import.rs:783,796`) stay true.
- The new tests live in existing modules (`view.rs`, `help.rs`, `notebook.rs`, and unit tests in `failure.rs` and `init.rs`), so `.github/workflows/ci.yml` does not change.

**Existing code to reuse.** `Store::project_drive` (`crates/minifactory-store/src/drive.rs`), exists. `overview::projects::{path, load}`, exist. `init::open`, exists: `open_project` builds on it and the other 60 callers keep it. The `usage` function in `main.rs` already prints help on stdout with exit 0 for `DisplayHelp`; the bare path prints the same text. The `pty` module of `tests/cli/view.rs`, exists.

**Tests this mission makes false**, with their new result:
- `tests/cli/notebook.rs:335` `no_notebook_drive_says_how_to_create_it`: asserts `minifactory drive create --name notebook`; now asserts the new line and the absence of `drive create`, renamed to say so.
- No test asserts today's exit 2 for bare `minifactory`: `git grep -n 'run(&\[\])' crates/minifactory-cli/tests` has 0 hits, and `git grep -n "MissingSubcommand\|requires a subcommand" crates` has 0 hits.

**Searches run, with their hits:**
- `arg_required_else_help`: 1 (`cli.rs:14`). `cli\.command`: 2 (`main.rs:93`, `:102`), both in touches.
- `view needs a terminal`: 1 (`view.rs:572`). `init::open()`: 61 hits across `src/`; only `view.rs`'s changes, the others are false hits (DEC-0068: the other commands are unchanged).
- `a human creates it`: 3 (`notebook.rs:251`, changed; `note/import.rs:860`, false hit: out of scope; `docs/getting-started.md:270`, changed). `drive create --name notebook`: 3 (`notebook.rs:22` the constant, kept for import; `tests/cli/notebook.rs:356`, changed; `docs/getting-started.md:214`, changed). `no drive named notebook`: 5 in tests, all stay true.
- `Record the authority remote`: 2 (`cli.rs:27`, `help.rs:20`). `author, coder, reviewer or fixer`: 1 (`cli.rs:143`). `what is queued and what was`: 2 (`cli.rs:113`, changed; `view.rs:2`, a comment left to MIS-0117).
- `json_flat()\|json_value()`: 5 (`failure.rs`, `output.rs:58`, `:217`, `orchestrate.rs:1063`, one test file): none changes, since `also` is absent unless set.
- Mechanical check: every file outside `touches` hit by these searches is named above as a false hit with its reason.

**Shared files.** MIS-0117 runs in the same wave and also touches `view.rs` (its module comment) and `docs/getting-started.md` (the `minifactory view` row): keep this mission's hunks to `view::run` and to a new row above the `view` row and the two `notebook` rows.

**Stop conditions.** If `Store::project_drive` cannot tell "no drive" from "cannot read the drives" for a repository after `init`, stop and say so. If a test needs a file outside `touches`, stop and say so.

**Notebook notes.** NB-0261 (`project_drive` skips an unreadable drive ref) applies and stays open: do not settle it here.
