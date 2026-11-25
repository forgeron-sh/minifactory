# Contract, MIS-0024

## Milestone 1: when to save (src/run/watch.rs, tests in src/run/watch/tests.rs)

| Requirement | Variants | Test |
| --- | --- | --- |
| no change is never due | same listing observed many times over a minute; absent folder staying absent | `a_folder_that_never_changes_is_never_due` |
| one change is due five seconds after it and not before | 4.9 s not due, 5 s due, 7 s due | `one_change_is_due_five_seconds_after_it_and_not_before` |
| three changes one second apart give one due point, five seconds after the last | due points scanned every 0.5 s over 15 s: exactly one rising edge, at last + 5 s | `a_burst_of_changes_gives_one_due_point_after_the_last` |
| a folder that appears, and one that disappears, are changes | None → Some(empty), None → Some(file), Some → None | `a_folder_appearing_or_disappearing_is_a_change` |
| after a save, nothing due until the next change | attempted then observed unchanged for a minute; then a change, due 5 s after | `after_a_save_nothing_is_due_until_the_next_change` |
| a refused save with no change is not retried | same as above, the attempt being refused: `attempted` takes no outcome | `a_refused_save_is_not_retried_without_a_change` |
| size change and mtime change count | size only, mtime only, path only | `a_change_of_size_or_of_modification_time_is_a_change` |
| scan every two seconds | 1.9 s no, 2 s yes | `a_scan_is_due_every_two_seconds` |
| intervals are constants 2 s and 5 s | `SCAN`, `QUIET` values | `the_intervals_are_two_and_five_seconds` |
| listing: recursive, no contents, no descent into links | nested file listed with its size; link listed itself, its target's files not; absent folder is None; a file's mtime and size change seen on disk | `the_listing_is_recursive_and_does_not_descend_into_a_link`, `an_absent_folder_lists_as_none`, `the_listing_sees_a_change_of_size_and_of_modification_time` |

## Milestone 2: run saves (src/run.rs, tests/cli/run_sessions.rs; fake agent in tests/cli/run.rs)

| Requirement | Variants | Test |
| --- | --- | --- |
| watched = own drive + declared drives that `may_save(role)` | own drive (writers coder, fixer); declared drive with coder; declared drive without coder | `only_the_drives_the_role_may_write_are_saved` |
| unreadable drive: not watched, one warning | declared id with no drive record | same test (one stderr line naming it) |
| save while running after 5 s quiet, message `<SES> while running`, content ref holds file before exit | agent writes, waits 9 s, records ref content | `a_file_left_unchanged_for_five_seconds_is_saved_while_the_agent_runs` |
| one `while running` save before the end save | content ref subjects: exactly one `while running`, end save writes nothing more (folder equal) | same test |
| end save on exit, message `at its end`, before the session's end | exit at once | `a_file_written_just_before_the_exit_is_saved_at_the_end` |
| end save on timeout, before the session's end | --timeout 1 with hang | `a_file_written_before_a_timeout_is_saved_at_the_end` |
| end save on interrupt and launch failure | read of run.rs: `Recorder::end` saves before writing the end, every ending path calls it | report, by code reading as the mission says |
| authority: saves reach it | content ref on bare equals local | `with_an_authority_the_drive_saves_reach_it` |
| unreachable authority: agent runs to end, exit code, one push warning | exit 5, one stderr line | `an_unreachable_authority_with_a_drive_warns_once` |
| refused save: one warning naming the drive, exit code unchanged, not retried | `.env` written, agent waits 8 s then exits 5: refused while running and at end, one line | `a_refused_save_warns_once_and_keeps_the_agents_code` |
| no drive on the mission: as before | mission with no drive at all; existing tests (drive without folder) | `a_mission_without_a_drive_runs_as_before` + existing suite |
| --dry-run saves nothing | folder with a file, refs equal | `a_dry_run_saves_no_drive` |

Rulings:
- "once per drive and cause": the cause is the failure's text; the warning is printed with the other warnings of run when it ends (as MIS-0021's).
- Push after a scan only when a save wrote a commit; the end write's push carries anything left.
- The order of the end save and the session's end is shown by a pre-receive hook of an authority logging each push in order (mtimes of loose refs proved too coarse).
- A save made as the session's role: `Actor::Agent(role)`; shown by code and by the excluded drive getting nothing.
