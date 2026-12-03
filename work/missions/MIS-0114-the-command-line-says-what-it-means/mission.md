+++
id = "MIS-0114"
title = "Command line: malformed identifiers exit 2, a hand `--launch` is refused, a merged dry run says so, and `tests-written` refuses uncommitted files"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0003", "DEC-0040", "DEC-0041", "DEC-0053"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0041-each-reader-gets-its-own-output.md",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/merge.rs",
  "crates/minifactory-cli/tests/cli/exit_codes.rs",
  "crates/minifactory-cli/tests/cli/coder.rs",
]
touches = [
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/failure.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/milestone.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/instructions/coder.md",
  "crates/minifactory-store/src/hash.rs",
  "crates/minifactory-store/src/lib.rs",
  "docs/getting-started.md",
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "crates/minifactory-cli/tests/cli/boundary.rs",
  "crates/minifactory-cli/tests/cli/clean.rs",
  "crates/minifactory-cli/tests/cli/coder.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/create.rs",
  "crates/minifactory-cli/tests/cli/diff.rs",
  "crates/minifactory-cli/tests/cli/exit_codes.rs",
  "crates/minifactory-cli/tests/cli/flow.rs",
  "crates/minifactory-cli/tests/cli/held.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/merge.rs",
  "crates/minifactory-cli/tests/cli/orchestrate.rs",
  "crates/minifactory-cli/tests/cli/orchestrate_steward.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/race.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/review.rs",
  "crates/minifactory-cli/tests/cli/roles.rs",
  "crates/minifactory-cli/tests/cli/rules.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_missions.rs",
  "crates/minifactory-cli/tests/cli/run_questions.rs",
  "crates/minifactory-cli/tests/cli/run_resume.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/tests/cli/steward.rs",
  "crates/minifactory-cli/tests/cli/worktree.rs",
  "work/notebook/NB-0184-tests-written-is-accepted-with-no-commit.md",
  "work/notebook/NB-0191-run-launch-still-launches-one-session.md",
  "work/notebook/NB-0195-small-output-defects-of-the-new-surface.md",
  "work/notebook/NB-0199-a-malformed-identifier-exits-1.md",
]
drives = []
+++

## Objective

Four notes of `work/notebook/` describe a command line that guesses or lets through what it should refuse, and DEC-0053 answered three of them: a malformed identifier exits 1 where it is a usage error (NB-0199), `milestone tests-written` accepts files that are not committed and a call naming none (NB-0184), the hidden `run --launch` launches a session for any caller (NB-0191), and small defects of the output of `run`, `list` and the docs (NB-0195). After this mission a malformed identifier exits 2 in every command that reads one through `shown::parse` and `shown::parse_any`; `run --launch` by hand is refused with exit 3 and `run` and `orchestrate` still launch through it; `run --dry-run` of a merged mission says `already-merged`; `tests-written` refuses a file that is untracked or differs from `HEAD`, and the coder's instructions (version 2.2.1) say to commit the tests first; the two fix hints that told a person to run `--launch` by hand name `--step`. The reviewer observes it through the commands' exit codes and output, and the note files. This mission replaces milestone 2 of MIS-0096 (now `problem`); MIS-0113 and MIS-0115 carry the rest. It does not depend on MIS-0113. It runs after MIS-0092 (`orchestrate.rs`, `docs/getting-started.md`, and `tests/cli/orchestrate_steward.rs`, whose stand-in agent also runs `tests-written`); MIS-0115 runs after this mission.

## Scope

**Out of scope.**
- NB-0186 (abandoning a `running` mission): closed before this mission by DEC-0053, which defers to DEC-0040 (built by MIS-0061). This mission does not touch `mission abandon`, `mission resolve` or `implementation-done` (DEC-0053 names `tests-written` only for NB-0184).
- The plain-form lines and JSON keys of every command, apart from the changes the milestones name: the plain form changes only with a decision (DEC-0041).
- `run --launch` launched by `orchestrate` from a non-Unix system checking its parent: see Accepted risks.
- The doc of `view::model::detail` (NB-0195's last point): it already says a mission's detail is the board part of `show` (rewritten since the note), and only its first line passes 100 columns, in `src/view/model.rs`, which MIS-0105 rewrites. NB-0195 closes with that point named as already settled.
- An `--lane` option for `run --step`: the hidden `--lane` stays with `--launch` (see Accepted risks).
- `orchestrate --dry-run`: DEC-0053 (NB-0192) keeps it absent.

**Accepted risks.**
- A caller that sets `MINIFACTORY_LAUNCHED_BY` to its own process id on purpose passes the refusal of milestone 4: the check stops a hand launch by mistake, not a forger, and every launch still goes through the turn and role checks of `run`. On a system without Unix process ids the variable's presence alone is checked.
- A malformed identifier is refused in the commands that read it through `shown::parse` and `shown::parse_any`; a command that parses an identifier by another path keeps its present result (milestone 1 lists those it found).

**Review focus.**
- A malformed identifier exits 2 and a missing well-formed one still exits 1, in each command of the checklist (milestone 1).
- `run --launch` refused by hand, with the variable missing and with a wrong value, for `coder` and `reviewer`, and accepted from `run` and `orchestrate` for each role; the agent's environment holds no variable (milestone 4).
- `milestone tests-written` with a modified, an untracked and a committed file, and with an empty directory (milestone 3).
- The mismatch hint names `--step`, the `{lane}` hint names no command, and no test still expects `--launch` in a hint (milestone 4).

## Milestones

1. **A malformed identifier is a usage error and a missing argument names itself, tests first.** `shown::parse` and `shown::parse_any` (exist) give a usage error, exit 2 with one line (`Failure::usage_error`, exists), for a malformed identifier, and `list <kind> --mission` with a malformed one too; a well-formed identifier that names nothing still exits 1. `list <kind> --mission <MIS-ID>` on a mission that does not exist exits 1 with `shown::missing`'s failure instead of `none <kind>`. A clap error for a missing argument keeps its names on its one line (`run` alone names `<MIS-ID>`), in `failure.rs`. End-to-end tests in `exit_codes.rs`, written first, for the commands of the checklist, plus the existing tests Notes names, each changed to its new result. Leaves the dry run to milestone 2. Closes NB-0199. If a command reads an identifier through neither parser and a test expects exit 1 for its malformed one, name it in the report and leave it.

2. **A dry run of a merged mission says so, and the docs say it, tests first.** `run --dry-run <MIS-ID>` of a `done` mission whose branch is merged prints `already-merged <MIS-ID>` (JSON `{ "mission": "<MIS-ID>", "phase": null, "already_merged": true }`), exits 0 and launches nothing, as `merge` says it (`already_merged` in `merge.rs` exists: reuse its wording; its JSON has other keys). The rows of the output table of `docs/getting-started.md`, found by their text: the `notebook` row lists `no drive named <name>; a human creates it: <command>`, and the `run, orchestrate` row lists `already-merged <id>` for a dry run. An end-to-end test in `tests/cli/run.rs`, in the plain and JSON forms, written first. Leaves `--launch` to milestone 4. Closes NB-0195.

3. **`tests-written` refuses files that are not committed, tests first.** `milestone tests-written` refuses, exit 1 with the first such path on one line and nothing written, when a file it would hash is untracked or differs from `HEAD` (the blob at `HEAD` for the same path must equal the working tree's: a commit that is then modified is refused), and when the paths given hold no file (an empty directory). The check sits beside `Store::content_hash` in `hash.rs` (exists). `implementation-done` is unchanged. `crates/minifactory-cli/instructions/coder.md` says to commit the tests before `tests-written`; `instructions/VERSION` becomes 2.2.1 (it is 2.2.0), `instructions/CHANGELOG.md` gains the 2.2.1 entry in the format of the 2.2.0 entry above it, and the version test of `instructions.rs` follows (`assert_eq!(version, "2.2.0")` and the `## 2.2.0` search after it). Every test that declares tests with no commit commits them first (Notes lists them). End-to-end tests in `tests/cli/coder.rs`, written first. Leaves `--launch` to milestone 4. Closes NB-0184. If the check needs a store change beyond `hash.rs` and `lib.rs`, stop and say so in the report.

4. **A hand `--launch` is refused and the hints name `--step`, tests first.** `run --launch <role>`, with or without `--dry-run`, refuses with exit 3 and one line naming `minifactory run <MIS-ID> --step`, before reading the store, unless `MINIFACTORY_LAUNCHED_BY` holds its parent's process id (on a system without Unix process ids, unless it is set). `orchestrate.rs` sets the variable on the `run` it spawns; `run --launch` removes it from the agent's environment. The two fix hints that named `--launch` are rewritten, in `run.rs`: the lane mismatch of `resolve_lane` now gives `minifactory run <MIS-ID> --step`; the `{lane}` issue (no lane, none given) gives no command and its fix says `remove {lane} from the prompt of agent.toml, or create the mission again with a lane in its plan`. Tests that launch by hand set the variable through one helper of `common.rs`. End-to-end tests written first: a hand launch with the variable missing and with a process id that is not the parent's, for `coder` and `reviewer`, writes nothing; `run` and `orchestrate` still launch each phase; the agent's environment holds no variable. The tests the hints make false are changed with it (Notes). Closes NB-0191.

## Checklist

- [ ] `run` with no identifier exits 2 with one line naming `<MIS-ID>`; `show`, `log`, `logs`, `diff`, `worktree` and `run` with `nonsense`, and `show` and `run` with `MIS-9`, exit 2 with one line; `show MIS-0042` on a repository without it still exits 1; `list sessions --mission nonsense` exits 2 and `list sessions --mission MIS-0042` exits 1 naming `MIS-0042`. Shown by end-to-end tests in `tests/cli/exit_codes.rs`.
- [ ] Each of the commands whose existing tests Notes lists for milestone 1 exits 2 for its malformed identifiers and 1 for the well-formed ones that name nothing. Shown by those tests, changed.
- [ ] `run --dry-run MIS-0001` on a done mission whose branch is merged prints `already-merged MIS-0001`, its JSON has `already_merged` true and `phase` null, it exits 0 and launches nothing; on a done mission not merged it prints what it printed before. Shown by end-to-end tests.
- [ ] `docs/getting-started.md`: the `notebook` row holds `no drive named <name>; a human creates it: <command>` and the `run, orchestrate` row holds `already-merged <id>`. Shown by `git diff`.
- [ ] `milestone tests-written` with a test file that is untracked, and with a committed file modified in the working tree, exits 1 naming that file and writes nothing; with a directory holding no file, exits 1 and writes nothing; with the files committed and unchanged, records the hash as before. Shown by end-to-end tests in `tests/cli/coder.rs`.
- [ ] The coder's instructions put `git commit` of the tests before `tests-written`; `instructions/VERSION` is `2.2.1` and `CHANGELOG.md` opens with `## 2.2.1 (`; `minifactory instructions coder` prints the new order. Shown by the instructions test in `instructions.rs` and `git diff`.
- [ ] `run MIS-0001 --launch <role>` by hand, without the variable and with it set to a process id that is not the parent's, exits 3 with one line naming `minifactory run MIS-0001 --step`, for `coder` and `reviewer`, with and without `--dry-run`, and writes nothing (`state_of` unchanged); `run` and `orchestrate` still launch each phase as before; the agent's environment holds no `MINIFACTORY_LAUNCHED_BY`. Shown by end-to-end tests and the existing `run` and `orchestrate` tests passing.
- [ ] The `{lane}` configuration issue for a mission with no lane and a prompt using `{lane}` has the fix `remove {lane} from the prompt of agent.toml, or create the mission again with a lane in its plan`, and the lane mismatch of `resolve_lane` has the fix `minifactory run MIS-0004 --step`; no fix hint of `run.rs` contains `--launch`. Shown by the unit tests of `run/tests.rs` (lines 374 and 417), the end-to-end test of `tests/cli/run.rs` (near line 1776), and `git grep -n 'launch' -- crates/minifactory-cli/src/run.rs` listing no hint.
- [ ] NB-0184, NB-0191, NB-0195 and NB-0199 each have `status = "fixed"` and a `disposition` naming MIS-0114 and DEC-0053 for NB-0184, NB-0191 and NB-0199; NB-0195's note says its last point is already settled; NB-0186 is unchanged. Shown by `grep -H '^status\|^disposition'` over the four and NB-0186.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from those of the behaviours this mission changes (exit 2 for a malformed identifier, the two hints, the launch variable, committed tests before `tests-written`, the version assertion of `instructions.rs`), each named in the report with its new result; the plain and JSON lines of every command other than those named are unchanged. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Start.** MIS-0092 changes `orchestrate.rs`, `docs/getting-started.md` and adds `tests/cli/orchestrate_steward.rs`, whose script also runs `tests-written` and is in `touches` here for that reason. Start once it is merged, from the base, and read its diff first. If it settled a point here, close the note `obsolete` naming that mission and say so in the report. MIS-0113 (the waits of the same test files) is independent: whichever merges second rebases and keeps both.

**Why the context entries are there.** DEC-0053 answers NB-0184, NB-0191 and NB-0199 (its rows are the decisions of this mission). DEC-0041 gives the exit codes (2 for a usage error, 1 for a refusal, 3 for a role) and says the plain form changes only with a decision. `shown.rs` holds `parse`, `parse_any` and `missing`; `merge.rs` the wording of `already-merged`; `tests/cli/exit_codes.rs` the tests of exit codes to extend; `tests/cli/coder.rs` the `tests-written` tests.

**Choices made by the author.**
- NB-0191: the parent's process id in a variable, because `run --launch` has no other way to know who started it without a new channel, and the hidden form must keep working from `run` and `orchestrate`. A dry run by hand is refused too: it is a launch form, and a human sees the next phase through `run --dry-run <MIS-ID>`, with no `--launch`.
- NB-0184: committed means the blob at `HEAD` for the same path equals the working tree's, so a commit that is then modified is refused. `implementation-done` is unchanged: DEC-0053 names `tests-written` only.
- The mismatch hint names `--step` and the `{lane}` hint names no command: the human chose this over leaving them (they would send a person to a command milestone 4 refuses), and a `--step` hint for a mission with no lane would loop on the same issue. `--lane` stays a hidden option of `--launch`; its use by `--step` is not added (Accepted risks).
- The `run --dry-run` of a merged mission keeps the keys `mission`, `phase`, `already_merged` as given, not `merge`'s `merged`.
- Each milestone sets the status and disposition of the notes it closes, in its own commit. NB-0195 closes with milestone 2, its last point named settled.

**Existing code to reuse.** `Failure::usage_error`, `shown::missing`, `shown::parse`, `shown::parse_any`; `merge.rs`'s `already_merged` wording; `Store::content_hash`; `run_form` of `common.rs`.

**Tests this mission makes false (DEC-0064).** Each is changed in the commit of the milestone that makes it false, with the new result below; the coder runs the whole `cli` target once at the end and names any other in the report.
- Milestone 1, malformed identifiers exit 2 (`git grep -n 'shown::parse(' -- crates/minifactory-cli/src` 23 hits and 7 more of its other forms, `parse_any` among them: every command that reads an identifier): `tests/cli/read.rs::an_unknown_or_malformed_identifier_is_refused_on_one_line` (the rows `MIS-12x`, `XYZ`, `MIS-0000`, the empty string, `log nope` and `show junk` expect exit 2; `MIS-0099` and `MIL-0099` stay exit 1: split the loop); the `list milestones --mission MIS-1` case of `tests/cli/read.rs` near line 217 (exit 2); `tests/cli/diff.rs::an_unknown_drive_and_a_malformed_identifier_exit_one_with_one_line` (`DRV-x`, `MIS-0001`, the empty string exit 2; `DRV-0009` stays 1); `tests/cli/create.rs` near line 105 (`decision accept DEC-1` and `decision accept MIS-0001` exit 2, `DEC-0009` stays 1); `tests/cli/initiatives.rs` near line 304 (`initiative activate|done|abandon` with `MIS-0001`, `DEC-0001`, `INI-1`, `nope` exit 2, `INI-0099` stays 1); `tests/cli/questions.rs` near line 482 (`list questions --mission MIS-1` exits 2; `--state closed` stays a parser refusal) and near line 349 (`answer QST-1 yes` exits 2; `QST-0009` stays 1). False hits: `tests/cli/notes.rs` lines 500 and 1080 (exit 3 by role, before any parse), `notes.rs:2434` (already a usage error), `sync.rs:167` (a JSON key `junk`), none in `touches`. Searches: `git grep -n -E '"(MIS|DEC|DRV|FIX|MIL|QST|SES|INI)-[0-9]{1,3}"|"(nope|nonsense|junk|XYZ)"' -- crates/minifactory-cli/tests/cli` 23 hits in `create.rs` 3, `initiatives.rs` 2, `notes.rs` 5, `questions.rs` 8, `read.rs` 4, `sync.rs` 1, besides the `diff.rs` rows (`("DRV-x", "DRV-x")`); `git grep -n 'cannot read identifier\|identifier such as'` 4 hits in `shown.rs` and 3 in `initiative.rs` and `note.rs` (other texts), none asserted by a test.
- Milestone 4, `--launch` by hand is refused: `git grep -n '"--launch"' -- crates/minifactory-cli/tests/cli` 55 hits in `exit_codes.rs` 5, `held.rs` 4, `marker.rs` 1, `run.rs` 30, `run_missions.rs` 2, `run_questions.rs` 2, `run_resume.rs` 2, `run_sessions.rs` 5, `steward.rs` 3 and `worktree.rs` 1: each runs `run <MIS-ID> --launch <role>` by hand and now sets the variable through the one helper of `common.rs`; `tests/cli/orchestrate*.rs` launch through `orchestrate` and need nothing (`orchestrate.rs:471` is a doc comment, a false hit).
- Milestone 4, the hints: `crates/minifactory-cli/src/run/tests.rs:374` (`assert_eq!(fix, "minifactory run MIS-0004 --launch reviewer")` becomes `"minifactory run MIS-0004 --step"`), `run/tests.rs:417` (`Some("minifactory run MIS-0002 --launch coder --lane light|full")` becomes `Some("remove {lane} from the prompt of agent.toml, or create the mission again with a lane in its plan")`) and `tests/cli/run.rs:1776` (`line.contains("minifactory run MIS-0001 --launch coder")` becomes `--step`; that test, `a_lane_flag_that_differs_from_the_missions_is_refused_and_launches_nothing`, launches by hand with `--lane light`, so it also sets the variable). Search: `git grep -n -e 'run {id} --launch' -e 'run MIS-[0-9x]* --launch' -e '--lane light' -- crates docs instructions .claude work/decisions` 5 hits: `run.rs:449` and `run.rs:798` (the two hints, changed), the three tests above; `run/tests.rs:738` to `1533` already assert `--step` hints and stay.
- Milestone 3, `tests-written` refuses files that are untracked or differ from `HEAD`: `git grep -n tests-written -- crates/minifactory-cli/tests/cli` 23 hits in ten files (`boundary.rs` 3, `clean.rs` 1, `coder.rs` 7, `common.rs` 1, `flow.rs` 1, `held.rs` 1, `marker.rs` 1, `orchestrate.rs` 3, `race.rs` 2, `roles.rs` 3), and `run_milestone` (24 hits in ten files: `boundary.rs`, `clean.rs`, `coder.rs`, `common.rs`, `held.rs`, `review.rs`, `rules.rs`, `run_questions.rs`, `run_resume.rs`, `run_sessions.rs`) and `in_review` (27 hits in eight files: `common.rs`, `held.rs`, `initiatives.rs`, `merge.rs`, `race.rs`, `review.rs`, `roles.rs`, `rules.rs`) reach it through `common.rs`. Most write `tests/a.rs` in the worktree and declare it with no commit: they commit the tests first (one `git add tests` and `git commit` in `run_milestone`, in `coder.rs`'s direct calls, and in the `half`, `rest` and `all` arms of the stand-in agent in `tests/cli/orchestrate.rs`, whose script `tests/cli/orchestrate_steward.rs` of MIS-0092 also runs). `coder.rs:243` (no `--files`, a usage error) is unchanged. `instructions.rs:509` and `:514` assert the version and the changelog heading.
- Closing check: every file outside `touches` that a `git grep` of the changed or removed symbols hits is a false hit named above. `git grep -n 'MINIFACTORY_LAUNCHED_BY'` has no hit today.

**Files shared with other missions.** With MIS-0092 (runs first): `orchestrate.rs`, `docs/getting-started.md`, `tests/cli/orchestrate_steward.rs`. With MIS-0113 (independent): `common.rs`, `merge.rs`, `orchestrate.rs`, `run.rs`, `run_resume.rs`, `run_sessions.rs` of `tests/cli/`: it changes their waits, this mission their launch calls and test commits. With MIS-0115 (runs after this one): `run.rs`, `run/tests.rs`, `orchestrate.rs` of `src/`, and `read.rs`, `run_resume.rs`, `run_sessions.rs` of `tests/cli/`; its new tests use the helper for hand launches that this mission adds to `common.rs`. MIS-0105 also changes `docs/getting-started.md`; this mission does not touch `src/view/**`, `src/view.rs` or `src/overview/**`.

**Stop conditions.** If the committed check of milestone 3 needs a store change beyond `hash.rs` and `lib.rs`, stop. If a test file must change for a reason outside the behaviours listed in the preserved-behaviour line, stop and say which. If a decision listed above looks wrong, stop and say so; do not edit it.
