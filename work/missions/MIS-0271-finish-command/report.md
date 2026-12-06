# MIS-0271 report

`minifactory finish` ends a session. It runs the watcher until nothing waits to be sent (15 s at most), reads the facts of the session, and refuses with one line per reason while any stands: a drive file not synced or refused, a conflict copy still on disk, a milestone the coder left started or half done, the branch not on `origin` at the commit the worktree holds (coder and fixer), the mission's `report.md` missing (coder, where `work/missions/<MIS>-*/` exists in the worktree). A refusal exits 3 and the session lives. With nothing left it removes the skill `start` loaded and records the end of the session (`exited 0`).

The rules are `minifactory_model::finish::check` over `FinishFacts`, a pure function the runner can call for a session that ended without `finish` (MIS-0272). The command only gathers the facts.

## Checklist, line by line

- One model test per reason: `cargo test -p minifactory-model finish` (12 pass): `an_unsynced_file_refuses_and_is_named`, `a_conflict_copy_refuses_and_is_named`, `a_milestone_the_coder_left_open_refuses_at_each_open_state`, `a_branch_not_pushed_refuses`, `a_missing_report_refuses`, plus `every_reason_is_given_one_per_line` and `nothing_left_passes`.
- Nothing left removes the skill and ends the session: `cargo test -p minifactory-cli --test cli finish::`, test `with_nothing_left_the_skill_is_removed_and_the_session_ends`; and `a_branch_that_is_not_pushed_refuses_and_names_it_and_the_session_lives` for the refusal.
- A conflict file refuses, is named, and passes once removed and synced: `a_conflict_file_refuses_and_is_named_until_it_is_removed_and_synced` (binary and real server), and in the watcher `a_conflict_copy_is_listed_until_it_is_removed_and_the_removal_is_synced`.
- `Watcher::unsynced` (and `conflicts`, `flush`): `cargo test -p minifactory-cli --bin minifactory watch::` (14 pass), four new tests.
- `cargo fmt` done. Tests: model 950 pass; CLI `cli` integration 560 pass; CLI unit binary 741 pass, 2 fail for reasons outside this mission (`events::every_builtin_view_answers_on_an_empty_warehouse` needs the `duckdb` binary, absent here; CI installs it) and `help::every_command_is_in_one_circle...`, which I fixed afterwards by classing `finish` in the Agent circle (3 pass). Clippy is left to CI.

## Choices and limits

- `finish` ends the session itself, with no log (the runner keeps the log). MIS-0272 must not write a second end for a session `finish` ended: the server refuses a session that is over.
- The report rule is tied to the `work/missions/` convention of this repository; a project without that folder asks for no report.
- Conflict copies are recognised by the `.conflict-` the server puts in their name (DEC-0117).
- A drive the role cannot write holds nothing unsynced: its files are sealed and never sent.
- Milestones are not bound to a session, so a coder is held by any milestone of its mission left started, tests written or implementation done.

## Touches

Beyond the listed ones: `watch.rs` and `watch/tests.rs` (the mission asks for `Watcher::unsynced`, plus `conflicts`, `flush` and `left_after_flush`), `start.rs` (`unload_method`, which removes what `load_method` wrote), `help.rs` and `tests/cli/help.rs` (the command classed in the Agent circle).

## Tests removed

None.

## Review round

One pass by a fresh reviewer, nothing blocking. Fixed: the skill is removed only after the end is written, and an agent can end only a session of its own role. Left as they are: a coder with no mission folder under `work/missions/` asks for no report; every open milestone of the mission holds a coder (milestones are not bound to a session); a refused file is listed as not synced; `finish` opens its own watcher beside the runner's, which write the same record file without a lock (MIS-0272 should run the checks in the runner's watcher).
