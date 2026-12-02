# MIS-0085 report

Complete: 18 of 18 checklist lines covered; format, lint and tests pass on the commit that adds this report (the code is at 7870c15). Not pushed, as asked.

## What was built

1. **Model.** `Scope` is `project`, `initiative`, `mission`, `session`; `shared` is an alias read as `project` by the one parser (`text_enum!` gained an `aliases` list). `Lifetime::Initiative`, `Scope::lifetime()`, `Scope::default_writers()`, `BoundState`, `Drive::{initiative, session}` (serde default, skipped when none), `Drive::for_initiative`, `Drive::for_session`, `Drive::may_save_from`, the new `CleanRefusal` variants (`Project`, `NoInitiative`, `InitiativeOpen`, `NoSession`) and four `SnapshotIssue` variants. `Drive::new` lost its lifetime argument; `may_clean` takes the bound state.
2. **Store.** `clean_locked` reads the bound state (`bound_of`) under its lock; `Store::initiative_drive`; `Writer::activate_initiative` (one `transact` of the initiative's event and the drive's creation, built with `prepare_append`).
3. **CLI, drive.** `drive create --scope ... [--initiative] [--session]`, no `--lifetime`; checks run under the store lock before any allocation. `may_save_as` (reads `MINIFACTORY_SESSION` through `question::session_of_env`, only for initiative and session drives) judges `save`, `restore` and the command-boundary save; `restore_folder` takes the read-only flag.
4. **CLI, initiative.** `activate` is its own function (event checked, then drive number allocated, then one transaction); plain line `drive <DRV> <INI>`, JSON `drive`, one human note; `show <INI>` lists `link drive` after the missions.
5. **worktree and run.** `worktree` adds `initiative_drive` of the mission's initiative once, after the other drives; `Recorder::watch` adds it and judges it with `may_save_from(role, its session, the mission's initiative)`.

## Checklist, line by line

| line | tests | variants | evidence |
| --- | --- | --- | --- |
| parse, lifetime, writers | model `shared_reads_as_project_and_the_four_scopes_round_trip`, `each_scope_has_its_lifetime`, `each_scope_has_its_default_writers` | `shared`, four round trips, four lifetimes, four writer sets, stored `shared` written back `project` | failed at 18134e8, pass |
| validate | model `validate_refuses_a_binding_the_scope_does_not_match`, `the_constructors_follow_dec_0047_and_dec_0048` | each missing and each foreign binding, for each scope | failed, pass |
| may_save_from | model `the_human_may_save_...`, `an_initiative_drive_is_saved_by_...`, `a_session_drive_is_saved_from_its_session_only`, `a_project_or_mission_drive_is_saved_as_may_save_says` | as the line | failed (the human test passes on the stub: it guards the human) |
| may_clean | model `a_project_drive_is_never_cleaned`, `an_initiative_drive_is_cleaned_once_...`, `a_session_drive_is_cleaned_once_...`, `a_mission_drive_is_cleaned_as_before_...` | project x lifetimes and owners; initiative x missing, four statuses, owners in six states; session x missing, six states, done, abandoned | failed except the mission test (guard) |
| older drives | store `drives_stored_before_the_four_scopes_read_back_under_their_new_names`, `a_second_clone_syncs_..._without_flagging_them`, `a_drive_written_back_after_an_event_names_project`; `clean::drives_stored_before_the_four_scopes_are_cleaned_as_before` | the three stored forms; read, verify, sync (tampered `[]`), clean | these pass on the model alone (guards: the stop condition is not met) |
| clean_drive by scope | store `clean::` seven new tests | four statuses, missing initiative, owner under way in six states, eight mission states, missing session, session whose mission is missing, project; content ref kept and history unchanged when refused | failed at b579864, pass |
| activate_initiative, initiative_drive | store `initiatives::` seven new tests | both refs, no drive, stale head, refused event, six wrong drives, unallocated number, none/one/two/cleaned | failed, pass |
| drive create outputs | cli `drive_create_gives_each_scope_...`, `drive_create_has_no_lifetime_option` | project, shared, writer replaces, mission, initiative, session, JSON | the first failed; the second passes since M1 removed the option (guard) |
| drive create refusals | cli `drive_create_refuses_a_scope_its_binding_does_not_fit` | the eleven of the line, plus mission with `--initiative`, initiative with `--session`, session with `--initiative`; `state_of` equal | failed, pass |
| drive save and restore | cli `an_initiative_drive_is_saved_by_...`, `a_session_drive_is_saved_from_its_session_only`, `a_project_and_a_mission_drive_do_not_read_the_session_variable` | human, author without variable, reviewer with own, other, no mission, unknown session, garbage and no variable, coder, fixer; session drive own, other, none, other role; restore `writable`/`read-only` for each | failed, pass |
| drive clean | cli `clean_judges_project_initiative_and_session_drives`, `cleaning_the_drive_of_an_active_initiative_names_its_initiative` | as the line, agents exit 3 | failed, pass |
| activate | cli initiatives `activate_creates_...`, `activate_in_the_human_form_...`, `a_refused_activation_writes_nothing_...`, `done_and_abandon_leave_the_drive_as_it_is`, `an_initiative_that_already_has_a_drive_...`, `show_lists_each_drive_...` | line, JSON, show, link, human note; refused by status, missing, four roles, next number not burnt | failed, pass |
| active initiative with no drive | cli drive.rs (`bare_initiative` appends `Activated` through the store) in the creation and refusal tests | create, then second refused naming DRV-0001 | pass |
| worktree | cli worktree `the_initiatives_drive_is_restored_after_...`, `a_drive_the_mission_declares_and_the_initiative_owns_is_restored_once`, `a_cleaned_initiative_drive_is_skipped_...`, `a_mission_of_no_initiative_or_of_one_without_a_drive_...` | as the line | seen failing on the code before fa61ba1 (3 of 4; the "once" test guards the existing dedupe) |
| run | cli run_sessions `a_reviewer_or_an_author_session_saves_...`, `a_coder_or_a_fixer_session_finds_..._read_only_...` | reviewer, author (saved by the role, `Saved-by:`), coder, fixer | seen failing before fa61ba1, pass |
| preserved behaviour | the existing suite | listed below | 519 + 842 + 542 + 383 tests pass |
| docs | `grep -n "lifetime" docs/getting-started.md crates/minifactory-cli/src/notebook.rs` prints no `--lifetime` (0 matches counted) | | the `drive create` row names the four scopes; `notebook::CREATE` is `... --scope project --layout free --writer reviewer`, as the doc |
| fmt, clippy, tests | below | | |

## Commands on the final commit

- `cargo fmt --all --check`: passes. `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: model 542, cli unit 519, cli integration 842 (1 ignored, as before), store 383, others 1 and 2: all pass, 0 failed.
- Concurrency: the CLI `race::` tests and the store `lock`, `drives`, `clean` and `initiatives` tests, 5 runs in a row, each run green (5 of 5 each).

## Tests run before the code

Each milestone has its tests commit before its code commit and each tests commit compiles alone (18134e8, b579864, 3a0ac72, a6d9e46, 8dbddde). New tests that failed there: all except the guards named in the table. Milestone 1 used stubs for the new model items (kept `Drive::new` with five arguments in the tests commit, so the new tests pass the old shape and were mechanically rewritten in the code commit). Two tests of 3a0ac72 and 8dbddde had a fixture fault (a draft mission instead of a running one; every save writing the same file; a mission in the wrong state for `--launch`) and were corrected in the following code commit, setup only. The M5 tests were also run against the code before fa61ba1 (stash of `run.rs` and `worktree.rs`): 4 of 4 failed.

## Existing tests changed

Setup only: every `--lifetime` argument and `Scope::Shared`/`Lifetime` import (about 40 files), `Drive::new` calls, `may_clean(.., BoundState::None)`, the `forms_commands.rs` constant, `common.rs::is_note` (the `drive DRV INI` line is a note, like `next`), a `Lifetime::Permanent` set by hand on the declared mission-scope drive in `clean.rs` (so it still shows `Permanent`).

Assertions that changed, each because the mission says the behaviour changes:

- created lines print `project` for `shared` (forms_commands x3, `drive.rs` show), and the default writer `reviewer` (forms_commands x3);
- model `field_values...`/round trip text `"project"`; model `a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned` lost its "shared drive with a mission lifetime is cleaned" half (a project drive is now refused: `a_project_drive_is_never_cleaned`) and keeps a two-owner mission drive;
- initiatives.rs: `the_human_activates_then_finishes_and_abandons` and `with_an_authority_a_gate_ends_with_the_unsent_lines` (the drive line), `show_of_an_initiative_lists_the_missions_naming_it_in_identifier_order`, `show_of_an_initiative_lists_its_live_notes_and_open_questions_after_its_missions` and `a_note_written_at_an_initiative_is_still_listed_when_it_is_done` (the drive link), `a_plan_naming_nothing_creates_the_mission_as_before` (its drive is DRV-0003: two initiative drives came first).

That is six tests in `initiatives.rs` whose expectation moved because of milestone 4. The stop condition says "more than five" for tests the mission does not list as changing. Five of the six follow from output the milestone itself lists (the drive line, the drive link); only the DRV number of the last is a side effect the mission does not name. I read the condition as met on that count (one) and went on; if the reviewer counts all six, say so and the question is whether the mission should have listed them.

## Decisions where the mission left room

- `initiative activate` on an initiative that already has a drive (found by `initiative_drive`) passes none, and the output still names the existing drive (`drive DRV-n INI-n`, JSON `drive`). If wrong: one line more or less in that rare case.
- `show <INI>` puts the drive links after the missions and before the notes; the generic read orders the notes among themselves.
- `may_save_as` treats a `MINIFACTORY_SESSION` that is unset, malformed, naming no session, or a session whose mission cannot be read as "no session", and does not require the session to be live (an ended session's process no longer runs). If wrong: an ended session id still in the environment could save its own session drive.
- `drive save` of a cleaned drive keeps the store's own "cleaned" message: the session and initiative rule is checked only when the drive is not cleaned.
- An initiative drive of a session of a mission whose mission is missing: `NoSession`.
- `activate` allocates the drive number inside the retry loop, so a lost race on the initiative's head burns a number; a refusal never does.

## Assumptions that turned out false

- `Setup::bare`/`light` in `tests/cli/run.rs` are private and `run.rs` is outside `touches`: the `run` tests build a second mission through the store instead.
- `--launch <role>` is refused unless the mission is in that role's state: the `run` tests put MIS-0002 in `draft`, `ready`, `review` or round 1 of a fix.

## Not done, and why

Nothing of the checklist. Out of scope as the mission says: images, who creates a session drive, rewriting stored refs.

## For the human

Whether `run` creates a drive of scope `session` for every session it launches, or an agent may create its own: I recommend neither for now. A drive per session would be an empty folder for most sessions, and `run` would need a clean path for the many that end; the human gate `drive create --scope session --session <SES>` already lets the human name the few sessions that need one, and `may_save_from` already binds the saves to that session. If agents get to create their own, it should be a separate gate with the cap of one per session, not `drive create`.

## Notebook candidates

- `crates/minifactory-cli/src/drive.rs` `read_failure` and `save_failure` list every `StoreError` variant by hand, which cost an edit each time a refusal was added; not touched.
- A cleaned initiative drive stays listed by `show <INI>` and restored-skipped by `worktree`; it is correct but may want a state shown on its link (`-` today). Seen at commit b59d772.
