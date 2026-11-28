# Review of MIS-0055

**Reviewed head:** b8a7c9b7453dc9eff9a9fe33f598c00e19c37a1b (base 9ed3673b3b67350745ff47862fa60ac10f5d5b9d). Lane: full.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: all pass (cli binary 315; cli integration 438, 1 ignored; model 278; store 263; doc 1 and 2).
- Old code, own worktrees and build directory:
  - `0a69b23` (store tests, code before): 7 of 11 `actor::` tests fail (every W1 to W6 path, the `Writer` twin test); the 4 that pass are the `None`-reading, the milestone 1 positive-read and the save tests, which guard preserved behaviour (the positive read passes because the test only writes the line itself).
  - `45021f0` (CLI tests, code before): the 5 unit tests of `read.rs`/`actor.rs` fail; in `--test cli`, `clean::drive_create_caps_and_clean_name_the_human`, `questions::a_question_names_the_agent_that_asked_it_and_the_human_that_answered`, and five `roles::` tests (including `log_ends_each_event_line_with_its_actor`) fail.
  - The two `run_sessions` tests pass at `45021f0` because milestone 2 already wrote the line and `run` already passed `human`; the report says so and says they failed on `0a69b23`. I did not rerun that.

## Checklist

| Line | Covering test |
| --- | --- |
| No line / non-role / `Saved-by:` reads `None`, rest of record unchanged | `actor::a_commit_that_names_no_role_in_its_last_paragraph_has_no_actor`, `reading_the_actor_changes_nothing_else_of_a_record` |
| Line outside the last paragraph `None`, inside it the role | same file, the `\n\n` case and `a_commit_that_names_a_role_in_its_last_paragraph_has_that_actor` |
| One shared rule, `drives.rs` passes | `role_in_last_paragraph` (`write.rs`) called by `saved_by` and `log_from`; forging test and all of `drives.rs` pass, with only actor arguments added |
| W1 to W6 on `Store`, W1 to W5 on `Writer`, distinct roles | `actor::an_allocation_...`, `an_append_...`, `a_group_...`, `a_mission_created_with_its_drive_...`, `a_clean_...`, `cleaning_several_drives_...`, `a_writer_writes_the_actor_of_its_caller_on_every_path` |
| Save keeps `Saved-by:`, no `Written-by:` | `actor::a_save_keeps_its_saved_by_line_and_gains_no_written_by_line`; `save_drive` has no diff |
| `log` text and JSON | unit tests in CLI `read.rs`; `roles::log_ends_each_event_line_with_its_actor` |
| Each command writes its actor, counters included | `roles::` (five tests), `questions::a_question_names_...`, `clean::drive_create_caps_and_clean_name_the_human` |
| `run` records and counter `human`, save `Saved-by: coder` | `run_sessions::a_runs_session_records_and_counter_name_the_human_and_its_save_the_session_role`, `the_lost_record_of_a_stale_session_names_the_human` |
| Existing tests pass with only actor arguments | whole workspace passes; report: `0a69b23` is setup only |
| `Recorder` doc comment | `run.rs` diff: `UNSAVED_SHOWN` and its doc moved above the `Recorder` doc, one hunk |
| fmt, clippy, tests, code rules | run above; no unwrap, panic or `_` match seen in the source diff |
| Report maps lines to proofs | present |

## What I tried to break

- Review focus, line outside the last paragraph or a non-role value read as an actor: the reader is the former `saved_by` body moved unchanged; the tests cover the five messages. No failure.
- A write path writing a fixed role: read the diff of every call of `write_commit`, `write_record`, `append_unchecked`, `clean_locked` and the `_held` twins; each passes its caller's `actor`. The only `write_commit_of` call without it is the save path, by design. No failure.
- Commands that pass `human` where an agent role is due, or the reverse: read the CLI diff of `decision`, `drive`, `fix`, `milestone`, `mission`, `question`, `review`. `propose` and `mission new` read the marker; `milestone`/`fix`/`review` take the owner's actor; the gates pass `human`; `question ask` passes its role. The `roles` and `questions` tests confirm it by `log --json`. No failure.
- Public API bypass: `write_commit_of` and `write_record` are `pub(crate)`; every public writer takes `actor`. No other public path writes under `refs/minifactory/`.
- A scratch crate with threads and real clones was not built: the mission changes no concurrency, and the store concurrency tests (`allocate::`, `lock::`, `writer::`) pass in the workspace run.

## Process checks

- Tests before code: `3dca448`, `0a69b23`, `45021f0`, `32c2fd3` precede their code commits. `0a69b23` holds the signature change and caller updates with the parameter unused in the store, so it compiles alone (it ran above).
- Touched files: all inside `touches`, plus `report.md` in the mission folder. No dependency added.
- Changed existing tests: only the added actor argument or helper constant; no assertion weakened that I saw in the stat and the sampled files.

## Notebook candidates

None.

## Notebook upkeep

No note files exist in this checkout under `work/` for NB-0039 (actor half), NB-0156 or NB-0159, so I could not check their state. Proposed: NB-0039 (actor half): `fixed` by `6df7e91` and `d13c7e0`. NB-0159: `fixed` by `7b75891`. NB-0156 stays true: the shared reader still parses `Role::as_str` back.
