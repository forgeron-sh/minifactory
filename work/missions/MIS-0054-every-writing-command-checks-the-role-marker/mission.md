+++
id = "MIS-0054"
title = "cli: every command that writes refuses a malformed role marker"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0012", "DEC-0035"]
context = ["CLAUDE.md", "work/decisions/DEC-0035-every-writing-command-checks-the-role-marker.md", "work/decisions/DEC-0012-an-unknown-role-marker-is-refused.md", "crates/minifactory-cli/src/actor.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/tests/cli/marker.rs"]
touches = [
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/agents.rs",
]
drives = []
+++

## Objective

Today a `MINIFACTORY_ROLE` that is set but is not exactly `author`, `coder`, `reviewer` or `fixer` is refused only by the commands that derive their actor (DEC-0012, `Actor::from_env` in `actor.rs`, called inside each command's function). Six commands that write derive no actor and still run with such a marker: `init`, `agents` (without `--check`), `sync`, `checks`, `decision propose` and `mission new` (NB-0061). DEC-0035 (accepted) widens the rule to every command that writes. After this mission the binary reads the marker once at dispatch, in `main.rs`, before any command in the writing set below runs, and refuses a malformed marker there with the same line and exit code as today's refusal; read commands behave as they do today. `tests/cli/marker.rs` shows it with one table-driven test, one row per command.

**The writing set** (DEC-0035, subcommands from `cli.rs`), 32 commands:
- `init`; `agents` without `--check`; `sync`; `checks`;
- `decision propose`, `decision accept`, `decision reject`, `decision supersede`;
- `mission new`, `mission ready`, `mission resolve`, `mission hold`, `mission release`;
- `milestone start`, `milestone tests-written`, `milestone implementation-done`, `milestone done`;
- `review valid`, `review not-valid`; `fix start`, `fix done`;
- `question ask`, `question answer`;
- `drive create`, `drive save`, `drive restore`, `drive clean`, `drive caps`;
- `run`, `worktree`, `merge`, `orchestrate`.

**The read set** (DEC-0035), 11 commands: `list`, `show`, `search`, `log`, `board`, `inbox`, `overview` and `agents --check` derive no actor and ignore the marker; `notebook`, `diff` and `drive status` derive their actor for the readers' rule and refuse a malformed marker today, as DEC-0012 says.

`view` is in neither set (see Scope).

## Scope

**Out of scope.**
- `view` and its acts. `view::run` (`view.rs`) already reads the marker with `Actor::from_env` before the screen is taken, in both modes, and every act of `view/act.rs` receives that `Actor` value: no act can run under a malformed marker. A binary test of `view` needs a terminal, which the test harness has not. `view` answers "no" to the dispatch check (its own read stays), and `view.rs` is not in `touches`.
- Removing the reads of `Actor::from_env`, `owned_by` and `require_human` inside each command's function: they give the actor whose rights the command checks, and the environment does not change during a process. They stay, untouched.
- Any change to `actor.rs`, to the refusal's text, or to any command file (`decision.rs`, `mission.rs`, `run.rs`, `session.rs` and the others). Other missions edit `run.rs` and `session.rs` in parallel.
- A new error for a non-UTF-8 marker: `Actor::from_env` already refuses it, shown lossily (exists).
- The `MINIFACTORY_ROLE` that `run` sets in its child: unchanged (DEC-0012, consequence 3).

**Accepted risks.**
- The order of errors changes for the 26 writing commands that already derive their actor: with a malformed marker and another fault (an unknown id, a repository not initialised, no authority), the marker's refusal now comes first. Accepted: DEC-0035 wants the mistake surfaced at the first write, and either error writes nothing.
- A later command added to `Command` is classed by the exhaustive match of milestone 1, so the compiler asks for its answer; a later flag that turns a read command into a writing one (as `--check` does for `agents`) is caught only by review. Accepted: DEC-0035 says a later writing command follows this rule, and the match is the one place to look.

**Review focus.**
- A command of the writing set missing from the check, or a read command added to it (milestone 1, the table and milestone 2).
- `agents` and `agents --check` classed the same way (milestones 1 and 2).
- A refusal that differs from today's line, code or `--json` value, or that writes something before refusing, `sync` sending to the authority included (milestone 1).
- An exact agent role or an unset marker refused by the new check (milestone 2).

## Milestones

1. **The writing set refuses a malformed marker at dispatch, tests first.** In `tests/cli/marker.rs`, the table `DERIVING` (exists) becomes a table `WRITING` with one row per command of the writing set, 32 rows, with arguments a human could run it with in `repository()` (exists); every row of `DERIVING` stays in it except `drive status` and `diff`, which move to milestone 2. One test runs every row with `MINIFACTORY_ROLE=Coder` through `refused` (exists): exit 1, one stderr line naming `MINIFACTORY_ROLE="Coder"`, `state_of` (exists: refs, files under `.git`, git config, working tree) equal before and after. `refused` gains one assertion: stderr equals byte for byte the stderr of `decision accept DEC-0001` under the same marker, and stdout is empty. The `sync` row runs in a repository whose authority is a bare repository holding the repository's refs (as `Pair` in `common.rs`, exists, use it), and the authority's refs (`Pair::refs`, exists) are equal before and after too. A second test runs `decision propose` under each value of `MALFORMED` (exists) through `refused`. A third runs `decision propose` with `--json` and `MINIFACTORY_ROLE=Coder` and asserts stdout equals that of `decision accept DEC-0001 --json` under the same marker. These tests fail before the change for at least the six commands named in the Objective; the report shows that output. Then `Command` in `cli.rs` gains a method that says whether a command writes, by an exhaustive match without `_` over `Command` and over each subcommand enum, answering "writes" for exactly the writing set and "does not" for the read set and `view`; `execute` in `main.rs` calls `Actor::from_env` (exists) for a writing command before dispatching it, and returns its refusal through the existing failure path (`fail`), so the line, exit code 1 and the `--json` value are those of today's refusal.

2. **Read commands and correct markers unchanged, tests first.** In `tests/cli/marker.rs`: `a_read_command_ignores_a_malformed_marker` (exists) runs, instead of `list missions` alone, every command of the read set that derives no actor (`list missions`, `show DEC-0001`, `search` of a word of a decision title, `log`, `board MIS-0001`, `inbox`, `overview` with `XDG_CONFIG_HOME` and `HOME` inside the test's temporary directory, `agents --check`) with the marker unset and with `Coder`, and asserts equal exit code, stdout and stderr. A test runs `notebook --all`, `diff DRV-0001` and `drive status DRV-0001` through `refused` with `Coder`: they still refuse, as today. A test runs `init` and `agents` with `MINIFACTORY_ROLE=coder` and with the marker unset, each in a fresh `repository()`, and asserts exit 0, equal stdout, and `AGENTS.md` written by `agents` in both. `with_no_marker_decision_accept_still_passes_as_the_human` (exists) passes unchanged, and so does every test of `tests/cli/roles.rs` (exact roles: gates, owned steps, proposing and planning open to every role).

## Checklist

- [ ] With `MINIFACTORY_ROLE=Coder`, each of the 32 commands of the writing set (listed in the Objective, `agents` without `--check`, every subcommand of `decision`, `mission`, `milestone`, `fix`, `review`, `question` and `drive` except `drive status`) exits 1 with one stderr line equal byte for byte to the refusal of `decision accept`, naming `MINIFACTORY_ROLE="Coder"`, empty stdout, and `state_of` unchanged: no ref moved, no file under `.git` or in the working tree written. Shown by one table-driven binary test in `tests/cli/marker.rs`, one row per command, which fails before the change for `init`, `agents`, `sync`, `checks`, `decision propose` and `mission new` (milestone 1).
- [ ] With `MINIFACTORY_ROLE=Coder` and an authority holding the repository's refs, `sync` leaves the authority's refs and the local state unchanged. Shown by the `sync` row of that test (milestone 1).
- [ ] `decision propose` refuses each value of `MALFORMED` (`""`, `human`, `human via mcp`, `Coder`, `" coder"`, `"coder "`, `agent:coder`) the same way, and with `--json` prints on stdout the same failure value as `decision accept --json` under the same marker. Shown by binary tests in `tests/cli/marker.rs` (milestone 1).
- [ ] The check is one exhaustive match without `_` over `Command` and its subcommand enums in `cli.rs`, called once in `main.rs` before dispatch; `git diff --stat` of the mission touches no file outside `main.rs`, `cli.rs` and `tests/cli/marker.rs` (milestone 1).
- [ ] With `MINIFACTORY_ROLE=Coder`, `list`, `show`, `search`, `log`, `board`, `inbox`, `overview` and `agents --check` give the same exit code, stdout and stderr as with the marker unset; `notebook`, `diff` and `drive status` still refuse it as before. Shown by binary tests in `tests/cli/marker.rs` (milestone 2).
- [ ] With `MINIFACTORY_ROLE=coder` and with the marker unset, `init` and `agents` still exit 0 with the same stdout, and `agents` writes `AGENTS.md`; `with_no_marker_decision_accept_still_passes_as_the_human` and the tests of `tests/cli/roles.rs` pass unchanged. Shown by binary tests (milestone 2).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0035 is the rule and lists both sets; DEC-0012 is the refusal it reuses. `actor.rs` holds `Actor::from_env` and the refusal text, unchanged. `main.rs` is where the check goes; `cli.rs` holds `Command` and the subcommand enums the match covers. `tests/cli/marker.rs` holds `DERIVING`, `MALFORMED`, `repository()` and `refused`, which this mission extends.

**Choices made by the author.**
- One check at dispatch rather than one per command: six command files would otherwise change (`init.rs`, `agents.rs`, `sync.rs`, `checks.rs`, `decision.rs`, `mission.rs`), some of them edited by missions running in parallel, and a later writing command would need its author to remember the call. The exhaustive match makes the compiler ask for each new variant's answer.
- The match lives on `Command` in `cli.rs`, next to the variants, and is called from `execute` in `main.rs`. `agents` answers "writes" when `check` is false, "does not" when it is true.
- `view` answers "does not" at dispatch: it is in neither set of DEC-0035, and it reads the marker itself after its terminal check (`view.rs`, exists). Classing it as writing would only move its refusal before "view needs a terminal".
- `drive status` and `diff` leave the table of milestone 1 for the read group of milestone 2: they are read commands in DEC-0035 and refuse through their own read, which this mission keeps.
- DEC-0035 asks "a test per command". A table-driven test with one row per command, each row asserting the full refusal and the unchanged state, meets it: a failing row names its command in the assertion message (`{args:?}`, as `refused` does today). Thirty-two separate tests would repeat the same body.
- The exit code is 1 and the line is today's, because the refusal goes through the same `Failure` and the same `fail` function. No new text.

**Existing code to reuse.** `Actor::from_env` (`actor.rs`); `fail` and `Failure::from_error` (`main.rs`); `repository`, `refused`, `MALFORMED` (`tests/cli/marker.rs`); `state_of`, `run_as`, `step`, `Pair`, `Pair::refs`, `Run::assert_one_line_error` (`tests/cli/common.rs`, use, do not edit). The overview tests of `tests/cli/overview.rs` show how to point the configuration directory at a temporary one.

**Stop conditions.** Stop and say so in the report when:
- a row of the writing set cannot be refused at dispatch without a change outside `touches`;
- an existing test of `tests/cli/roles.rs`, or any test outside `tests/cli/marker.rs`, must change to pass (one asserting the old order of errors under a malformed marker, for instance);
- a command of `cli.rs` is in neither set and is not `view`.

**Notebook.** This mission settles NB-0061.

**Amendment (supervisor, 2026-11-28).** `tests/cli/agents.rs` is added to `touches`, for `no_actor_is_derived` only. That test asserts that `agents` without `--check` runs under `human` and `bogus`. DEC-0035 now refuses `human` and `bogus` there. The test changes as follows: `agents --check` still exits 0 under every value of its list; `agents` without `--check` still exits 0 under the four agent roles (`coder`, `reviewer`, `author`, `fixer`); `agents` without `--check` under `human` and `bogus`, which are not agent roles (DEC-0012), is refused with the marker refusal. Nothing else in `agents.rs` changes.
