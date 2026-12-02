# Contract, MIS-0085

One row per checklist line: the test that proves each variant. Model tests are in
`crates/minifactory-model/src/drive/tests.rs` (M), store tests in
`crates/minifactory-store/tests/store/` (S), end-to-end tests in
`crates/minifactory-cli/tests/cli/` (E).

| line | variants | tests |
| --- | --- | --- |
| scope parse, lifetime, default writers | `shared`; four round trips; four lifetimes; four writer sets | M `shared_reads_as_project_and_the_four_scopes_round_trip`, `each_scope_has_its_lifetime`, `each_scope_has_its_default_writers` |
| validate | initiative without initiative, session without session, project and mission naming either, both at once, constructors | M `validate_refuses_a_binding_the_scope_does_not_match`, `the_constructors_follow_dec_0047_and_dec_0048` |
| may_save_from | human x4 scopes; initiative: author, reviewer own/other/none, coder, fixer; session: own, other, none, other role; project, mission x5 roles | M `the_human_may_save_each_scope_from_anywhere`, `an_initiative_drive_is_saved_by_the_author_and_by_a_reviewer_of_its_initiative`, `a_session_drive_is_saved_from_its_session_only`, `a_project_or_mission_drive_is_saved_as_may_save_says` |
| may_clean | project x lifetimes; initiative x missing/draft/active/done/abandoned x owner; session x missing and six states x done/abandoned; mission as before | M `a_project_drive_is_never_cleaned`, `an_initiative_drive_is_cleaned_once_its_initiative_is_over`, `a_session_drive_is_cleaned_once_its_missions_are_over`, `a_mission_drive_is_cleaned_as_before_whatever_binds_it` |
| older drives | three stored forms: read, verify, sync, clean | S drives.rs `drives_stored_before_the_four_scopes_read_back_under_their_new_names`, `a_second_clone_syncs_...`, `a_drive_written_back_after_an_event_names_project`; S clean.rs `drives_stored_before_the_four_scopes_are_cleaned_as_before` |
| clean_drive by scope | four statuses, missing initiative, owner under way (six states) and over; eight mission states, missing session, session whose mission is missing, owner under way; project | S clean.rs `an_initiative_drive_is_cleaned_only_once_...`, `..._missing_initiative_...`, `..._a_mission_under_way_declares_...`, `a_session_drive_is_cleaned_only_once_...`, `..._missing_session_...`, `..._a_mission_under_way_declares_is_kept`, `a_project_drive_is_refused_...` |
| activate_initiative, initiative_drive | both refs; none; stale head; refused event; wrong drive (six cases); number not allocated; none/one/two/cleaned | S initiatives.rs (seven tests of the MIS-0085 block) |
| drive create outputs | project, shared, writer replaces, mission, initiative, session; JSON initiative/session; `--lifetime` exit 2 | E drive.rs `drive_create_gives_each_scope_its_lifetime_and_its_default_writers`, `drive_create_has_no_lifetime_option` |
| drive create refusals | eleven cases of the line, plus two more bindings | E drive.rs `drive_create_refuses_a_scope_its_binding_does_not_fit` |
| drive save / restore | human; author without variable; reviewer own/other/none/no variable/unknown/garbage; coder; fixer; session own/other/none/other role; project and mission with any variable | E drive.rs `an_initiative_drive_is_saved_by_...`, `a_session_drive_is_saved_from_its_session_only`, `a_project_and_a_mission_drive_do_not_read_the_session_variable` |
| drive clean | project, initiative active, session running skipped; initiative done, session done cleaned; single exit 1 with the fix; agent exit 3 | E clean.rs `clean_judges_project_initiative_and_session_drives`, `cleaning_the_drive_of_an_active_initiative_names_its_initiative` |
| activate | line, JSON, show, link; human note; refusals x (active, done, abandoned, missing, four roles); done/abandon leave the drive; already has a drive | E initiatives.rs MIS-0085 block (six tests) |
| active initiative with no drive | create, second refused naming the first | E drive.rs (bare_initiative helper; refusal test) |
| worktree | after own and declared; once; cleaned; no initiative; initiative without drive | E worktree.rs (four tests) |
| run | reviewer, author saved by role; coder, fixer read-only, head unchanged | E run_sessions.rs (two tests) |
| preserved behaviour | mission drive cases unchanged | existing tests, plus M `a_mission_drive_is_cleaned_as_before_whatever_binds_it` |
