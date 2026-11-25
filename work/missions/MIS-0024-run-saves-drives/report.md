Complete: 10 of 10 checklist lines covered; format, lint and tests pass on 65b07d7.

## What was built

**Milestone 1, when to save (`crates/minifactory-cli/src/run/watch.rs`, declared `pub mod watch` in `run.rs`).** The constants `SCAN` (2 s) and `QUIET` (5 s). An `Entry` is a path, a size and a modification time, and a `Listing` is a sorted list of entries, or `None` for an absent folder. Four pure functions take the instants they need as arguments: `changed`, `scan_due`, `save_due`, and `Watch` with `new`, `observe`, `due` and `attempted`. `attempted` takes no outcome, so a refused save and a written one both wait for the next change. `list(folder)` walks the folder recursively with `symlink_metadata`. It reads no contents and does not descend into a link. A root that is missing or not a directory gives `None`.

**Milestone 2, run saves (`crates/minifactory-cli/src/run.rs`).** `Recorder` gains the session's role, the watched folders, the instant of the last scan and the warnings already given per drive and cause. `Recorder::watch(&Mission)` runs right after the session is created. It keeps the mission's own drive and its declared drives where `Drive::may_save(role)` holds. A drive that is missing or cannot be read gives one warning. `tick` now runs the heartbeat and then `scan`. When a scan is due, `scan` lists each folder and saves the due ones with `drive::save_folder` as `Actor::Agent(role)` and the message `<SES> while running`. It pushes when a save wrote a commit. `Recorder::end` is the one place every ending path already calls. It saves every watched folder that exists with `<SES> at its end`, pushes, and only then writes the end. `--dry-run` returns before the recorder exists.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Pure decisions: never due without change; due 5 s after the last change of a burst, not before; three changes 1 s apart give one due point; appearing or disappearing is a change; after a save attempt, nothing until the next change | `src/run/watch/tests.rs`: `a_folder_that_never_changes_is_never_due`, `one_change_is_due_five_seconds_after_it_and_not_before`, `a_burst_of_changes_gives_one_due_point_after_the_last`, `a_folder_appearing_or_disappearing_is_a_change`, `after_a_save_nothing_is_due_until_the_next_change`, `a_refused_save_is_not_retried_without_a_change`, `a_scan_is_due_every_two_seconds`, `the_intervals_are_two_and_five_seconds` | never due: absent, empty and one-file folders over 60 s. Single change: 4.9 s no, 5 s yes. Burst at 1, 2 and 3 s, polled every 0.5 s: due points exactly `[8000]`. Changes: None→empty, None→file, file→None, empty→None. After a save: points `[5000, 75000]` over 90 s. Refused: none for 60 s, then due after a new change | 10 of 12 fail on 50a336d (stubs). The two that pass there are the constants test and never-due, which a stub already satisfies. All 12 pass on 8447080 and 65b07d7 |
| Listing recursive, no contents, sees size and mtime, no descent into a link | `the_listing_is_recursive_and_does_not_descend_into_a_link`, `the_listing_sees_a_change_of_size_and_of_modification_time`, `an_absent_folder_lists_as_none`, `a_change_of_size_or_of_modification_time_is_a_change` | nested file listed with its size; link to an outside folder listed as `link`, never `link/far.md`; same size with another mtime; another size with the same mtime (both set on disk); absent folder → `None`, empty → `Some([])` | as above |
| While running: saved before exit, message `<SES> while running` | `tests/cli/run_sessions.rs`: `a_file_left_unchanged_for_five_seconds_is_saved_while_the_agent_runs` | The agent writes, sleeps 9 s, then reads the content ref: it holds the file. Subjects: exactly one `while running`, first. Anything after is `at its end` | Fails on 8447080 (the agent saw an empty ref), passes on 65b07d7, 5 runs |
| End, for exit and timeout: file in the content ref, `<SES> at its end`, saved before the session's end | `a_file_written_just_before_the_exit_is_saved_at_the_end`, `a_file_written_before_a_timeout_is_saved_at_the_end`; also `a_file_written_before_an_interrupt_is_saved_at_the_end`, `a_launch_that_fails_still_saves_the_drive_at_the_end` | exit 3, timeout 1 s with a hanging agent, forwarded TERM (143), a program that does not exist. The order comes from an authority whose pre-receive hook logs each push: the content ref's final head arrives in a push strictly before the session ref's final head | All 4 fail on 8447080. Moving the end save after the end write makes the exit, timeout and interrupt tests fail on the order check (mutation run, reverted). Pass on 65b07d7, 5 runs |
| Watched = own drive and declared drives allowing the role; excluded drive no save; saves as the role | `only_the_drives_the_role_may_write_are_saved` | MIS-0002 owns DRV-0004 (writers coder and fixer). It declares DRV-0002 (writer coder), DRV-0003 (writer reviewer) and DRV-0009 (does not exist). The agent writes in all three folders. DRV-0004 and DRV-0002 are saved `at its end`; DRV-0003 has no content ref; MIS-0001's DRV-0001 is untouched. One stderr line names DRV-0009 | Fails on 8447080, passes on 65b07d7. The role of a save is not observable from outside: see the rulings |
| Authority: saves reach it; unreachable: agent to its end, exit code, one push warning | `with_an_authority_the_drive_saves_reach_it`, `an_unreachable_authority_with_a_drive_warns_once_and_keeps_the_agents_code` | Reachable: 9 s after the write, the agent sees the file in the authority's content ref, which means the save made while running was pushed. At the end the authority's ref equals the local one. Unreachable: exit 5, exactly one stderr line naming `origin`, and the content saved locally | Both fail on 8447080, pass on 65b07d7 |
| Refused save: one warning naming the drive, not retried without change, run and exit code unchanged | `a_refused_save_warns_once_and_keeps_the_agents_code`; `a_refused_save_is_not_retried_without_a_change` (unit) | `.env` in the mission drive. It is refused while the agent runs (5 s after the write, the agent sleeps 9 s) and refused again at the end. There is exactly one stderr line, naming DRV-0001 and `.env`. Exit 5, no content ref, the session ended `exited 5`. That no retry happens without a change is shown by the unit test | Fails on 8447080, passes on 65b07d7 |
| Preserved: no drive as before; `--dry-run` writes nothing; existing tests of run, drive save and boundary saves unchanged | `a_mission_without_a_drive_runs_as_before`, `a_dry_run_saves_no_drive`, plus `tests/cli/run.rs`, `run_sessions.rs`, `drive.rs`, `boundary.rs` | A mission with no drive at all, created through the store: empty stderr, no drive-content ref. A dry run with a restored folder holding a file: refs identical | The two new tests pass on 8447080 as well, as expected since they guard behaviour that already held. All existing tests pass with their assertions unchanged (224 CLI end-to-end) |
| fmt, clippy, workspace tests; run e2e 5 times | commands below | — | all pass |
| Report maps each line to evidence | this table | — | — |

## Commands on the final commit (65b07d7)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warning |
| `cargo test --workspace` | CLI unit 93, CLI end-to-end 224, model 217, store 144, doctests 1 + 2: all pass, 0 failed |
| `cargo test -p minifactory-cli --test cli run`, five times | 63 passed, 0 failed, on each of the 5 runs |

## Tests run against the code before the change

- **50a336d** (milestone 1 tests, empty stubs). 10 of the 12 new unit tests fail. `the_intervals_are_two_and_five_seconds` and `a_folder_that_never_changes_is_never_due` pass there, because a stub already holds both properties.
- **127f29d** (milestone 2 tests, on the code of 8447080). 9 of the 11 new end-to-end tests fail, each for want of a save: an empty content ref, or a missing warning. `a_mission_without_a_drive_runs_as_before` and `a_dry_run_saves_no_drive` pass there, as expected: they guard preserved behaviour. The interrupt and launch-failure tests went beyond the mission's request, which asked only for a reading of the code.

## Commits that changed tests

- **127f29d**, `tests/cli/run.rs`. Setup only: the fake agent gains `AGENT_WRITE` (files to write first, before `AGENT_MARK`) and `AGENT_SAVED` (after 9 s, list the content ref locally and on the authority), each off unless set. No assertion changed.
- **65b07d7**, `tests/cli/run_sessions.rs`, the four end tests of this mission. In the first version, the order "end save before the session's end" was read from the modification times of the loose refs. One of five runs failed with two equal times, at the file system's granularity. The order is now read from the authority's pushes. The assertion is the same, strict order, and stronger, since it cannot tie. The four tests now run with a reachable authority, and still assert an empty stderr where they did before.

## Decisions where the mission left room

| Ruling | Why | Cost if wrong |
| --- | --- | --- |
| The "cause" of a save warning is the failure's own text, keyed with the drive | The same refusal while running and at the end gives one line. A different refusal gives a new one | A cause whose text varies, such as a changing file list, gives one line per variant |
| Save warnings are printed with `run`'s other warnings when it ends, as MIS-0021's push warning is | One channel for `run`'s warnings | A refusal during a long session shows only at its end |
| A push follows a scan's saves only when a save wrote a commit | Nothing new means nothing to push. A failed push is carried by the next heartbeat or end push, which push every ref | None expected |
| A folder that cannot be listed gives one warning per drive and cause, and is judged again at the next scan. At the start, it counts as absent | It never stops the agent, and the end save reads the folder anyway | A folder unreadable at the start and readable later is saved once more than needed, writing nothing if it is equal |
| A declared drive that does not exist counts as one that cannot be read: not watched, one warning | The mission names it, so silence would hide a broken link | None |
| Saves are made as `Actor::Agent(role)`. No test can show the role from outside: the drive's save commit does not record who saved, and a drive the role may not write is never watched | The watched set and the actor come from the same role, and `save_drive` refuses a role that may not save | If a later change passed the human, a drive excluded by `may_save` would still not be watched; only a drive the role may write would be saved by the human instead |
| The end save also runs when the second deadline check fails after the session was created (`--timeout` past the clock) | That path calls `Recorder::end` too, and saving there is harmless | None |

## Review focus, read at 65b07d7

Every ending path after `Recorder::start` goes through `Recorder::end`, which saves first: the second `deadline` refusal, a spawn or wait error, and the normal ending (exit, timeout, interrupt). These are the three `recorder.end(...)` calls in `run`. `spawn_and_wait` reports an interrupt as `Ended::Interrupted`, which reaches the same `recorder.end(ending(ended))`. The interrupt and the launch failure are also tested end to end (above).

## Assumptions that turned out false

- My first order check assumed that ref modification times differ between two writes milliseconds apart. They do not always. Fixed in 65b07d7.

## Not done, and why

Nothing.

## Notebook candidates

- When the spawn fails, `run` returns the launch failure and drops `recorder.warnings`, so a save or push warning from that session is not shown (`crates/minifactory-cli/src/run.rs`, the `Err(err)` arm after `spawn_and_wait`, at 65b07d7). This was the case before this mission for the push warning.
- A drive's save commit does not record the role that saved it (`crates/minifactory-store/src/drive.rs`, `save_drive_held`, at 65b07d7), so who saved a drive cannot be audited from its history.
