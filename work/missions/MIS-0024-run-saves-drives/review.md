# MIS-0024 review

Reviewed head: `33273fd` on `claude/mis-0024-run-drive-saves`. The standard is `mission.md` at that head. Lane `full`.

Review finished 2026-11-25 20:10 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands. Its "Commands" table names `65b07d7`. The only commit after it (`33273fd`) touches the mission folder alone, and the results below are at `33273fd`.

## Commands

At `33273fd`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI 93 unit and 224 end-to-end, model 217, store 0 unit and 144 integration, doc tests 0, 1 and 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run`, 5 runs in a row | 63 passed each run; 36.2, 36.4, 36.5, 36.4, 36.4 s |

## Checklist

W is `crates/minifactory-cli/src/run/watch/tests.rs`, E is `crates/minifactory-cli/tests/cli/run_sessions.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Pure decisions: never due without change, due 5 s after the last change of a burst, one due point for three changes, appear/disappear is a change, nothing after an attempt until the next change; tests fail before | W `a_folder_that_never_changes_is_never_due`, `one_change_is_due_five_seconds_after_it_and_not_before`, `a_burst_of_changes_gives_one_due_point_after_the_last`, `a_folder_appearing_or_disappearing_is_a_change`, `after_a_save_nothing_is_due_until_the_next_change`, `a_refused_save_is_not_retried_without_a_change`. Run by me on the stubs of `50a336d`: 10 of 12 fail; `the_intervals_are_two_and_five_seconds` and `a_folder_that_never_changes_is_never_due` pass there, as the report says (a stub holds both) | yes |
| Listing recursive, no contents, sees size and mtime, no descent into a link | W `the_listing_is_recursive_and_does_not_descend_into_a_link`, `the_listing_sees_a_change_of_size_and_of_modification_time`, `an_absent_folder_lists_as_none`, `a_change_of_size_or_of_modification_time_is_a_change`. All fail at `50a336d`. `list` uses `symlink_metadata` and recurses only on `is_dir()` of that metadata | yes |
| While running: saved before exit, `<SES-ID> while running` | E `a_file_left_unchanged_for_five_seconds_is_saved_while_the_agent_runs`. Fails at the code of `8447080` | yes |
| End, exit and timeout: file in the content ref, `<SES-ID> at its end`, before the session's end | E `a_file_written_just_before_the_exit_is_saved_at_the_end`, `a_file_written_before_a_timeout_is_saved_at_the_end`, plus the interrupt (TERM) and launch-failure tests. All four fail at `8447080`. The order is read from a pre-receive hook on the authority: the content ref's final head arrives in a strictly earlier push than the session ref's | yes |
| Watched = own drive and declared drives allowing the role; excluded drive no save; saves as the role | E `only_the_drives_the_role_may_write_are_saved`. Fails at `8447080`. "Saves as the role" is held by reading (`Actor::Agent(self.role)` in `Recorder::save`) and only partly by the test: see note 1 | yes |
| Authority: saves reach it; unreachable: agent to its end, exit code, one push warning | E `with_an_authority_the_drive_saves_reach_it`, `an_unreachable_authority_with_a_drive_warns_once_and_keeps_the_agents_code`. Both fail at `8447080` | yes |
| Refused save: one warning naming the drive, not retried without change, exit code unchanged | E `a_refused_save_warns_once_and_keeps_the_agents_code` (fails at `8447080`), W `a_refused_save_is_not_retried_without_a_change` | yes |
| Preserved: no drive as before, `--dry-run` writes nothing, existing tests unchanged | E `a_mission_without_a_drive_runs_as_before`, `a_dry_run_saves_no_drive` (both pass at `8447080`, as guards should); full suite passes | yes |
| fmt, clippy, tests, code rules; run e2e 5 times | Commands above. The added non-test code has no `unwrap(`, `expect(`, `panic!`, `let _ =`, `_ =>` or `#[allow]`. No dependency added (no change to any `Cargo.toml` or `Cargo.lock`) | yes |
| Report maps each line to its proof | `report.md`, "Checklist, line by line" and "Commands" | yes |

## Review focus, read at `33273fd`

- **End save on every ending.** `run` has three `recorder.end(..)` calls after `Recorder::start`: the second `deadline` refusal, the `Err` of `spawn_and_wait` (launch or wait failure), and the normal ending, which `ending(ended)` maps from `Exited`, `TimedOut` and `Interrupted`. `Recorder::end` saves and pushes before it writes `Ended`. Confirmed end to end for exit, timeout, TERM and launch failure.
- **A drive the role may not write.** `Recorder::watch` keeps a drive only when `Drive::may_save(self.role)` holds, and every save goes through `drive::save_folder` with `Actor::Agent(self.role)`, which checks again.
- **A refused or failed save or push stopping the agent.** `tick` cannot fail (`spawn_and_wait`'s contract). `save` turns every error into `save_warning`, and `push` keeps MIS-0021's single warning. The exit code comes only from `ended`.
- **A burst giving more than one save.** `Watch::observe` moves `changed_at` on each change, `attempted` clears it.

## What I tried to break

New tests in a worktree of `33273fd` outside the repository (`$scratchpad/attack`, own target directory), through the binary:

| Attempt | Class | Result |
| --- | --- | --- |
| Agent appends to the notes file every second for 8 s, then exits 3 s later | normal use, burst | content ref subjects `["DRV-0001: SES-0001 at its end"]`: no save while running. Held |
| Agent appends 4 times a second apart, then stays quiet 10 s | normal use, burst then quiet | subjects `["DRV-0001: SES-0001 while running"]`, exactly one. Held |
| Agent writes `.env` (refused), waits 9 s, removes it and writes a valid file, waits 9 s, exits 4 | plausible misuse, then fix | exit 4, one stderr line naming DRV-0001 and `.env`; subjects `["… while running"]`: the new change was saved. Held |
| `kill -INT` to `run`'s own pid while the agent sleeps 60 s | misuse | `run` did not pass the INT on, and the agent ran its 60 s. This is MIS-0021's design: without `--timeout` the agent shares `run`'s group, so only TERM aimed at `run` is passed on (`session.rs`, `forward`). Not a MIS-0024 matter; the end save still ran |

Old code: every new test run against the code before its change, with tests from `65b07d7`, in a separate worktree and target directory. Milestone 1 at `50a336d`: 10 of 12 unit tests fail. Milestone 2 at `8447080`: 9 of 11 new end-to-end tests fail. The no-drive and dry-run tests pass there, as guards of preserved behaviour should.

Public API: `run::watch` is `pub` inside the binary crate only. No second path reaches `save_folder` with another actor.

## Process checks

- Tests before code: `50a336d` (tests, stubs) before `8447080`; `127f29d` (tests) before `4e42afb`. `65b07d7` changes tests after the code. The order check moves from ref mtimes to authority pushes. The assertion stays strict order and can no longer tie. The four tests now have a reachable authority, and their stderr assertions are unchanged. Not weakened.
- Existing tests: `tests/cli/run.rs` only gains the opt-in `AGENT_WRITE` and `AGENT_SAVED` in the fake agent. The only removed lines in `crates/` are imports and two doc comments. No assertion weakened.
- Touches: every changed code file is in `touches`; the rest is the mission folder.
- Commits since the base `9afee7a`: `50a336d`, `8447080`, `127f29d`, `4e42afb`, `65b07d7`, `33273fd`.

## Notebook candidates

```markdown
+++
id = "NB-0088"
status = "open"
source = "MIS-0024 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The checklist line "every save is made as the session's role, shown by an end-to-end test" is held by reading `Recorder::save` (`Actor::Agent(self.role)`). No test can fail if the actor became the human: a drive's save commit does not record who saved it, and the human may save the drives the test uses. A save as another agent role would be caught, because `save_drive` refuses a role that may not save.

A later mission could record the saving actor in the drive's save commit (store), which would make the line testable. Small, but outside this mission's touches.
```

```markdown
+++
id = "NB-0089"
status = "open"
source = "MIS-0024 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

When `spawn_and_wait` fails after the session was created, `run` returns the launch failure and drops `recorder.warnings`. A save or push warning from that session's end save is not shown. Reported by the coder; MIS-0021's push warning was already lost the same way.

Print the warnings on that path too. A few lines in `run.rs`.
```

```markdown
+++
id = "NB-0090"
status = "open"
source = "MIS-0024 review 1, note 3"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The end save saves every watched folder that exists, so edits a human left unsaved in a restored drive folder before `run` are committed by the session, with the message `<SES-ID> at its end` and as the agent's role. The watch takes the folder's state at the start as no change, but the end save reads the whole folder. This matches the mission's text, but who wrote what is lost.

A decision could say whether `run` refuses to start, or warns, when a watched folder differs from its head. Small.
```

```markdown
+++
id = "NB-0091"
status = "open"
source = "MIS-0024 review 1, note 4"
file = "crates/minifactory-cli/tests/cli/run_sessions.rs"
commit = "33273fd"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_file_left_unchanged_for_five_seconds_is_saved_while_the_agent_runs` and `with_an_authority_the_drive_saves_reach_it` give the save 9 s. The save is due between 5 and 7 s after the write (2 s scan, 5 s quiet), plus the save and the push, so the margin is about 2 s. On a loaded machine they may fail. They passed in 5 of 5 runs here.

If they flake, wait for the content ref with a deadline in the fake agent instead of a fixed sleep.
```

```markdown
+++
id = "NB-0092"
status = "open"
source = "MIS-0024 review 1, note 5"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

A save warning is printed only when `run` ends, with its other warnings, so a refusal while running stays invisible for a long session. The coder ruled this. The cause key is the failure's own text, so a refusal whose text changes (another file list) prints one line per variant.

Fine for now; revisit if sessions grow long or if warnings move to a live channel.
```

## Notebook upkeep

Open notes on files this mission touched (`crates/minifactory-cli/src/run.rs`):

- NB-0065 (configuration path through XDG/HOME): untouched by this mission. Stays `open`.
- NB-0083 (pushes on the poll loop): out of scope by the mission, and the drive pushes add to it as accepted. Stays `open`.
- NB-0086 (a signal before the handlers): untouched. Stays `open`.

None is fixed or obsolete at `33273fd`.
