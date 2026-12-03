# MIS-0094 report

Code commit 764cd38 (this report is committed after it). Every checklist line is done; each new test was seen failing before its code commit (tests commit then code commit per milestone, git log). Full record in notes/checks.md.

Evidence by line (test names):
- Secret names at depth, nameless images: model `a_secret_name_is_refused_at_every_depth`, `an_image_with_no_name_before_its_extension_is_not_an_image`; existing secret and image tests pass unchanged. CLI `a_save_of_a_folder_holding_an_id_ed25519_key_is_refused_naming_it` and `a_reviewer_naming_another_roles_session_is_bound_to_nothing` (drive.rs).
- Rules: `a_note_a_rule_wrote_is_never_selected_by_a_rule`, `a_rule_that_is_no_list_says_what_it_is`, `Rule` compile_fail doctest (E0451), e2e `an_inbox_rule_does_not_select_the_questions_it_wrote` (failed 4 vs 2 refs before; about 3.7 s with the other rules test) and `a_rule_table_that_is_no_list_is_refused_naming_the_list_form` (already passed before: the old cause text held `[[rule]]`; guard only).
- Store gate: `an_agent_role_cannot_append_a_gate_event_of_an_initiative`, `an_agent_role_cannot_activate_an_initiative_with_or_without_a_drive`, `the_human_still_moves_the_gates_and_every_role_still_creates_a_draft`. Hook `Stored::refused_for`, called in `prepare_append`.
- `initiative done`: `done_names_the_status_of_an_initiative_that_cannot_be_finished_before_its_missions`, `done_ignores_a_ref_under_missions_that_is_no_mission_identifier`; `done_is_refused_naming_a_mission_ref_that_cannot_be_read` unchanged. Agent refusals: `an_agent_refused_an_initiative_is_told_it_is_missing_or_not_active` (notes.rs, six types) and the question twin (questions.rs).
- Milestone 5: the two init tests now assert key presence; checked by hand once: with `checks_tracked` and `rules` removed from init.rs output both fail (init.rs restored, not in the diff). `is_note` test `only_the_two_init_lines_about_the_rules_file_are_notes`.
- Notes: all fourteen closed (fixed; NB-0252 obsolete).

Existing tests changed: the `refusal` helper arm (rule/tests.rs) and the two init.rs tests. No existing test asserted a changed output.

Doubts: coder.md says never edit the notebook, but the mission lists the notes in touches and asks to close them; I followed the mission. Human answer applied: `.pub` and `.envrc` stay refused.
