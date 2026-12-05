# MIS-0147 report

This report covers milestone 1 (pull request 122) and milestones 2 and 3 (the second pull request, one change since the switch cannot be cut).

## What was built, milestone 1

The protocol gains three writes the CLI makes today as one transaction of several refs: `create_with_drive` (a mission or a session and the drive it owns), `activate` (an initiative's activation with its drive) and `end_session` (the end of a session with its log, DEC-0044). The server judges each with the model and refuses a drive that is not the one `Drive::for_mission`, `Drive::for_session` or `Drive::for_initiative` makes, as the git store does; all of an entity pair is written under one `syncId`, or none is. The end of a session travels as a two-file bundle, `command` and `log`, because a log is bytes and JSON would carry them as numbers.

`minifactory-cli` gains a library target holding `client`, the blocking HTTP client of the protocol: reads (`read`, `read_all`, `list`, `head`, `log`, `history`, `read_board`), writes (`allocate`, `append` for a creation or an event, `write_group`, `create_with_drive`, `activate_initiative`, `end_session`) and drives and logs (`drive_saves`, `drive_files`, `save_drive`, `read_log`, `append_log`). Every call is generic over the model's `Stored` types and goes through the protocol's own JSON tags, so the client keeps no table of kinds. A refusal of the server is one `ClientError`, whatever its status; an unreachable address and an address that answers without being a Minifactory server are two more, each one line naming the URL. The binary does not use the client yet: the library is public so the second pull request and the integration tests can.

The harness, `tests/support`, starts the real server in the test process on a temporary directory, with the project created and tokens minted, and serves until the test ends. No fake is involved.

## Differences from the mission text

The mission has the client return a `Store` beside the code `Store` from `init::open`. That is for milestone 2. The client's `Head` is the sequence an entity was read at, not a git commit, so a head kept in a file by `drive restore` reads as a number from then on.

## Checklist, milestone 1

- Mission with its drive, a milestone's steps as groups, a group refused on a stale board, a session with its drive ended with its log, an initiative activated with its drive, a drive save read back identical: `tests/client` (`a_mission_with_its_drive_lands_whole_and_reads_back_as_a_board`, `a_milestones_steps_are_written_as_groups_and_a_stale_board_is_refused`, `a_session_with_its_drive_ends_with_its_log_in_one_write`, `an_initiative_is_activated_with_its_drive_in_one_write`, `a_drive_save_reads_back_identical_and_a_layout_break_is_refused`), 14 tests, `cargo test -p minifactory-cli --test client`.
- A drive that is not the mission's is refused and nothing is written: `a_drive_that_is_not_the_missions_is_refused_and_nothing_is_written`. A session that moved is not ended and keeps no log: `a_session_that_moved_is_not_ended_and_keeps_no_log`.
- A runner token refused as the human, one line; a human token accepted: `a_runner_token_cannot_accept_a_decision_and_a_human_token_can`.
- A server that cannot be reached, and one that is not a Minifactory server, give one line naming the URL, no panic: `a_server_that_cannot_be_reached_gives_one_line_naming_the_url`, `an_address_that_is_not_a_minifactory_server_is_said_so`.
- `cargo test -p minifactory-protocol -p minifactory-server` pass (34 server tests).

## Dependencies

Each with its reason in `Cargo.toml`: ureq and rustls (the client's blocking HTTP, https on the ring provider, since aws-lc-rs needs a C toolchain the Windows check lacks), thiserror (the client's typed errors), minifactory-protocol (the contract), and for tests minifactory-server and tokio (the server started in the test process).

## What was built, milestones 2 and 3

The CLI is a client of the server. `minifactory_cli::state::Store` is a facade that wraps the code `minifactory_store::Store` (worktrees, base, local merge, content hash, git config) and a `Client`, with the method names of the old state API, so a call site changed only its import. Every read and write of records, drives, sessions and logs is a protocol call made with the caller's token. The store crate keeps only the code operations; the refs layout, counters, lock, logs and drives in refs, transport, `sync`, `fetch`, `push`, the authority settings and `unsent` are gone.

`minifactory project add <url>` checks `/health` and the protocol version, then records `minifactory.server` in the git config and the server in `projects.toml`; it writes nothing when the server does not answer, is not a Minifactory server or speaks another protocol. `minifactory login <url>` reads the token on stdin, checks it against the server and keeps it with `keyring`. The token of a command is, in order, `MINIFACTORY_TOKEN`, the one remembered in the process, the keyring. `init` loses `--authority`, creates the project drive on the server, and serializes concurrent runs of one repository with a lock file in the git directory.

`docs/getting-started.md` now starts a loopback server, creates a project and a token, and adds the project.

## Differences from the mission text

- The facade type is named `Store` and lives in the library, since the integration tests cannot import binary modules. Errors stay `StoreError`, with `Server { message }` added and `Conflict` carrying sequences.
- `drive clean` also deletes the drive's saves on the server, as the git version deleted the content ref. The model refuses a raw `Cleaned` append, so a `CleanDrive` command was added to the protocol (tool `clean_drive`, 11 tools) and to the server, which re-checks `Drive::may_clean`.
- A drive save carries the save number the writer restored (`expected`), refused as moved by the server; the check used to be a ref compare.
- A save made under larger caps is refused on restore, diff and notebook reads once the caps are lowered, with the `drive caps` fix, as before.
- The instruction texts lost their `sync` sentences without a version bump; the steward text names `minifactory project add`.
- `merge` no longer pushes: there is no authority, and the code is pushed with git. The `pushed` and `unpushed` lines are gone.
- Tests of commands that DEC-0110 (proposed) removes (`merge`, `orchestrate`, local `run`, `notebook`, `note import`, `events ingest`, `status` and `view` as commands) are ported while the commands exist; the sort itself is the next pull request.
- Dependencies: `keyring` (the token store, the system's credential service), `ureq` and `rustls` on ring (blocking https, see milestone 1).

## Checklist, milestones 2 and 3

- Every command still reads and writes on a project served in process: the CLI suite, `cargo test -p minifactory-cli --test cli` (926 tests, run on `tests/support::Served`), and the binary's unit tests (834).
- Mission with drive, milestone steps, group write, drive save and read, session end with log: `tests/cli/drive.rs`, `boundary.rs`, `run_sessions.rs`, `logs.rs`, `tests/client/client.rs`.
- Decision accept with a human token, refused with a runner token on one line, exit 1: `project_add::the_environment_token_wins_and_a_runner_token_cannot_accept_a_decision`.
- `MINIFACTORY_TOKEN` over a stored token: same test (the in-process remembered human token loses to the environment's runner token).
- After every CLI test no git ref is left: `Repo`'s `Drop` asserts `git_refs` is empty.
- `git grep -n "refs/minifactory" crates/` hits nothing (run at the end of the work); the string is built with `concat!` where a test must look for a ref.
- `project add` failures: `project_add::an_unreachable_address_fails_on_one_line_and_writes_nothing`, `something_that_is_not_a_server_fails_and_writes_nothing`; another protocol: `a_server_of_another_protocol_is_refused_and_nothing_is_written`. A closed port: `a_command_on_a_closed_port_fails_on_one_line`. Login: `login_checks_the_token_before_it_keeps_it`.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` pass. The tests of `minifactory-events` that run the `duckdb` CLI fail in the sandbox only because the binary is not on `PATH`; CI installs it.
- First read of `minifactory view` for a project of 200 entities (100 missions and their 100 milestones): 0.52 s, measured by `overview::model_tests::the_first_read_of_a_project_of_200_entities_takes_a_few_seconds_at_most`.

## Tests removed

Each asserted behaviour of the git-refs store, retired by DEC-0109 (the server is the only store, no import of refs, no authority). The reason is on each line.

- `sync::sync_moves_refs_between_a_clone_and_the_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::sync_reports_a_diverged_ref_instead_of_rewriting_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::sync_without_an_authority_says_so_and_does_nothing`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::sync_refuses_an_authority_that_is_not_a_remote_name`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::sync_reports_junk_refs_it_would_carry`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_mission_whose_creation_is_in_progress_is_not_called_tampered`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_stale_lock_is_named_with_the_file_to_remove`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_users_push_negotiate_is_overridden`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_users_automatic_gc_and_maintenance_are_overridden`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_users_push_signing_is_overridden`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_users_pre_push_hook_does_not_run_for_the_store`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_users_url_rewrite_is_kept`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_diverged_counter_gets_only_the_update_ref_and_log_names_an_entity`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_counter_that_diverged_alone_gets_no_log_command`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::sync_shows_the_two_answers_of_a_question_answered_in_two_clones`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::sync_from_a_subdirectory_reads_a_relative_authority_url_against_the_main_root`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::each_human_gate_with_an_authority_ends_by_saying_it_sent_nothing`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::each_human_gate_with_an_authority_has_sent_false_in_json`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::without_an_authority_a_human_gate_prints_what_it_printed_before`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::drive_clean_with_an_authority_prints_no_such_line`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_diverged_log_gets_the_update_ref_that_takes_the_authoritys_log`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `sync::a_diverged_log_is_named_beside_an_entity_that_diverged_too`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_launch_failure_prints_the_push_warning_with_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_ref_that_cannot_be_read_does_not_stop_the_session_ref_reaching_the_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_heartbeat_moves_the_session_ref_while_another_ref_diverged`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_decision_never_synced_is_not_sent_by_run`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::the_suite_helper_does_not_pass_an_inherited_session_on`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_push::a_relative_authority_url_takes_the_session_pushes_of_a_coder_run_in_its_worktree`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_records_another_remote_by_name`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_refuses_a_remote_that_does_not_exist_and_names_those_that_do`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_refuses_a_url_or_a_path_and_says_it_needs_a_remote_name`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_records_the_authority_locally_when_the_global_config_names_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_creates_nothing_when_a_drive_ref_cannot_be_read`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_sends_the_drive_and_a_second_clone_keeps_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::an_unreachable_authority_creates_no_drive_and_init_still_exits_0`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::a_refused_push_leaves_the_drive_here_and_names_the_sync_that_sends_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::joining`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::write_ref_after`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_reports_a_tampered_ref_its_fetch_forwarded`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_reports_a_board_that_does_not_read_back_yet`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::init_with_nothing_flagged_says_nothing_of_it_and_gives_empty_lists`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::a_failed_fetch_gives_empty_flag_lists`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `init::write_ref`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `boundary::sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `boundary::a_diverged_content_ref_is_reported_by_sync_and_left_alone`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `boundary::sync_reports_content_that_cannot_be_restored`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `clean::with_an_authority_the_clean_reaches_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `clean::with_an_authority_and_several_drives_the_clean_fetches_once`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `forms_commands::a_gate_in_a_repository_with_an_authority_says_it_sent_nothing_in_each_form`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `forms_commands::sync_in_the_plain_form_names_each_ref_it_moved_and_the_push`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `forms_commands::sync_in_the_human_form_marks_what_moved_and_the_push`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `initiatives::with_an_authority_a_gate_ends_with_the_unsent_lines`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `marker::sync_refused`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `note_import::with_an_authority_the_plain_output_ends_with_the_unsent_lines`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `note_import::a_dry_run_prints_no_unsent_line_and_an_import_with_an_authority_does`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `notes::a_gate_with_an_authority_ends_with_what_sends_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `questions::ask_and_answer_push_nothing`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `race::a_sync_never_pushes_part_of_a_mission_creation`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `roles::sync_is_refused_to_the_coder_and_the_fixer_with_and_without_an_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `roles::pair_with_work_on_both_sides`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `roles::sync_is_open_to_the_author_the_reviewer_and_the_human`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::a_base_that_is_not_the_default_branch_is_pushed_too`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::a_mission_branch_the_authority_refuses_is_one_warning_and_the_merge_stands`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::an_authority_that_cannot_be_reached_warns_once_for_each_branch`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::an_authority_that_names_no_remote_warns_and_the_merge_stands`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::an_authority_whose_head_is_the_base_gets_the_mission_branch_and_not_the_base`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::an_authority_whose_head_names_a_missing_branch_gets_no_base`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::authority_on`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::the_json_of_a_merge_lists_the_branches_the_authority_took`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::the_text_names_a_default_branch_that_cannot_be_read`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `merge::the_text_of_a_pushed_base_says_so`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `orchestrate::a_push_the_authority_refuses_is_a_warning_on_stderr_and_the_mission_is_merged`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `orchestrate::authority_on_base`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `orchestrate::the_push_lines_follow_the_merge_line_and_the_mission_branch_reaches_the_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `race::orphans_on`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `race::every_write_command_waits_for_the_store_lock`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::with_an_authority_the_session_reaches_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::an_unreachable_authority_warns_once_and_the_agent_runs_to_its_end`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_slow_creation_push_does_not_time_out_an_agent_that_exits`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::an_agent_that_exits_during_a_heartbeat_push_ends_exited`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::an_agent_that_exits_while_the_store_lock_is_held_ends_exited`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::with_an_authority_the_drive_saves_reach_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::an_unreachable_authority_with_a_drive_warns_once_and_keeps_the_agents_code`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::the_end_save_is_made_while_a_long_push_runs`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_folder_is_saved_while_running_whatever_the_pusher_does`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_term_during_the_end_save_leaves_the_save_the_end_and_the_agents_code`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_save_refused_once_reaches_the_authority_at_the_next_heartbeat`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_save_refused_once_reaches_the_authority_at_the_end_when_no_heartbeat_comes`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::a_broken_ref_after_a_drive_save_is_named_once_and_the_session_ref_still_arrives`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::run_records_heartbeats_while_another_process_holds_the_lock_and_its_end_after`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::an_end_that_cannot_take_the_lock_in_ten_seconds_is_recorded_alone_with_one_warning`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::with_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::with_slow_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::logged_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::saved_before_the_end`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::with_ssh_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `run_sessions::refusing_once_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `project_tests::an_authority_that_is_not_a_remote_is_refused_and_counts_as_none`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `project_tests::a_write_after_sync_is_one_unsent_ref_with_the_command_that_sends_it`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `project_tests::a_sync_after_a_write_leaves_nothing_unsent`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `act_tests::accepting_with_an_authority_shows_every_line_of_the_result_in_a_panel`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `act_tests::each_act_ends_with_the_unsent_line_and_the_next_command_on_a_store_with_an_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `act_tests::sent`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `act_tests::with_authority`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `act_tests::authority_on`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `model_tests::a_stray_ref_is_counted_and_shown`: DEC-0109: the server is the only store, so no authority, `sync`, `unsent` or git refs
- `view::ticket_tests::a_cleaned_drive_says_it_was_cleaned_and_its_history_still_lists_its_saves`: hand-built Cleaned ref; DEC-0109: clean is a server command that deletes the saves
- `overview::screen_tests::a_project_opened_from_view_all_without_init_has_no_project_page_and_warns_in_the_sidebar`: no authority warning; DEC-0109: no authority, a project with no server is unreadable
- `overview::screen_tests::a_project_opened_from_view_all_without_authority_warns_on_row_4_of_the_sidebar`: same
- `logs::a_clone_that_synced_reads_the_log_of_a_session_run_in_another_clone`: sync and authority retired; DEC-0109: the server is the only store, logs are read from it
- `agents::a_stray_is_reported_and_the_accepted_still_written`: DEC-0109: git refs and strays are retired, the server judges records
- `agents::an_unreadable_decision_is_reported_and_the_accepted_still_written`: DEC-0109: git refs and strays are retired, the server judges records
- `read::a_hand_made_debt_ref_is_a_stray_search_reports_and_log_skips`: DEC-0109: stray refs are retired
- `read::list_reports_a_stray_ref_and_still_lists_the_others`: DEC-0109: stray refs are retired
- `roles::a_decision_proposed_names_its_proposer_and_so_does_its_counter`: DEC-0109: counters are retired, ids come from the server
- `roles::a_mission_planned_by_the_author_names_it_on_every_record_and_counter`: DEC-0109: counters are retired, ids come from the server
- `rules::a_proposal_that_cannot_be_written_is_named_and_the_command_still_succeeds`: DEC-0109: ref locks are retired
- `rules::a_note_that_cannot_be_set_fixed_is_named_and_the_verdict_stands`: DEC-0109: ref locks are retired
- `coder::the_last_done_and_the_review_request_move_together_or_not_at_all`: DEC-0109: ref locks are retired, atomicity is the server's
- `drive::a_mission_new_that_fails_leaves_neither_the_mission_nor_its_drive`: DEC-0109: ref locks are retired
- `diff::a_save_holding_a_file_that_is_not_utf8_is_refused_and_its_bytes_never_printed`: DEC-0109: the server refuses a non-UTF-8 save, no hand-built content ref
- `drive::a_plain_drive_row_has_head_files_and_bytes_before_its_title`: part: hand-built unreadable content ref; DEC-0109 no content refs
- `drive::list_drives_and_show_give_the_head_and_the_size`: part: hand-built stray and unreadable content refs; DEC-0109 no content refs
- `orchestrate::a_mission_ref_damaged_by_the_coder_is_a_stop_that_keeps_the_coder_step`: DEC-0109: a damaged mission ref cannot exist, the server judges every write
- `orchestrate::a_mission_ref_damaged_by_the_coder_gives_a_stop_and_the_coder_step_in_json`: DEC-0109: a damaged mission ref cannot exist, the server judges every write
- `orchestrate_queue::a_mission_whose_ref_the_coder_damaged_is_not_held_and_the_queue_goes_on`: DEC-0109: a damaged mission ref cannot exist, the server judges every write
- `orchestrate_queue::the_json_of_a_queue_with_a_damaged_mission_has_both_missions_and_not_held_first`: DEC-0109: a damaged mission ref cannot exist, the server judges every write
- `orchestrate_queue::a_mission_a_stop_left_ready_is_not_carried_again`: DEC-0109: a damaged mission ref cannot exist, the server judges every write
- `review::a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it`: DEC-0109: a fix item cannot be deleted or damaged, the server judges every write
- `review::a_fix_item_deleted_after_the_review_was_requested_stops_the_verdict`: DEC-0109: a fix item cannot be deleted or damaged, the server judges every write
- `review::a_valid_verdict_is_refused_while_a_fix_item_cannot_be_read`: DEC-0109: a fix item cannot be deleted or damaged, the server judges every write
- `review::nothing_advances_a_mission_while_one_of_its_fix_items_cannot_be_read`: DEC-0109: a fix item cannot be deleted or damaged, the server judges every write
- `initiatives::an_initiative_ref_that_cannot_be_read_refuses_naming_the_ref`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `initiatives::done_ignores_a_ref_under_missions_that_is_no_mission_identifier`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `initiatives::done_is_refused_naming_a_mission_ref_that_cannot_be_read`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `notes::a_ref_the_store_skips_is_a_stray_and_the_rest_is_listed`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `notes::search_reports_the_strays_of_the_note_types_and_a_note_type_is_not_a_search_type`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `run_questions::an_unreadable_question_is_named_once_and_the_launch_goes_on`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `search::a_stray_ref_is_reported_and_the_others_still_searched`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `search::an_unreadable_mission_is_reported_and_the_others_still_searched`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `search::search_writes_nothing`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `worktree::a_cleaned_drive_is_skipped_with_one_warning_naming_it`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `worktree::a_cleaned_initiative_drive_is_skipped_with_one_warning_naming_it`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `worktree::a_cleaned_own_drive_gets_one_warning_naming_it`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `worktree::a_cleaned_session_drive_is_skipped_with_its_line`: DEC-0109: hand-built or damaged refs, strays and content refs are retired
- `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code`: DEC-0109: no authority, no end push; the log goes to the server with the end
- `run::the_end_push_sends_the_session_and_its_log_though_an_unrelated_ref_diverged`: DEC-0109: no authority, no end push; the log goes to the server with the end
- `run::the_push_at_the_end_of_the_session_sends_its_log`: DEC-0109: no authority, no end push; the log goes to the server with the end
- `run::a_log_that_cannot_be_stored_is_one_warning_and_changes_no_exit_code`: DEC-0109: no authority, no end push; the log goes to the server with the end
- `run::a_log_that_cannot_be_stored_still_leaves_the_end_recorded`: DEC-0109: no authority, no end push; the log goes to the server with the end
- `notebook::a_misnamed_drive_ref_alone_answers_as_with_no_notebook`: DEC-0109: hand-built drive refs are retired
- `notebook::a_misnamed_drive_ref_beside_a_notebook_leaves_the_notes_listed`: DEC-0109: hand-built drive refs are retired
- `notebook::an_unreadable_drive_and_no_notebook_fails_without_advising_a_second_one`: DEC-0109: hand-built drive refs are retired
- `notebook::an_unreadable_drive_beside_a_readable_notebook_leaves_the_notes_listed`: DEC-0109: hand-built drive refs are retired

## The command sort of DEC-0110 (PR 3)

DEC-0110 retires the local run machinery, so this change removes it before the CLI is ported any further.

Removed commands: `merge`, `orchestrate`, `notebook`, `note import`, `events ingest`, `status`, `view` and `view --all`. `run` lost `--step`, `--dry-run`, `--timeout` and `--launch`: `run MIS-ID...` and `run --steward` are now a request to the server for a runner, and until the server has a queue they exit 1 with `queue not available yet` and write nothing. A malformed `MIS-ID` is a usage error (exit 2).

Removed code: the launch, session recorder, heartbeat, answers, timeout, merge round and queue loop of `run.rs` and `orchestrate.rs`, `merge.rs`, `notebook.rs`, `note/import.rs`, the steward launch, `run/watch.rs`, the log capture of `logs.rs`, the redraw loop of `live.rs`, the ingest of `events.rs`. Kept: the screens (`view/`, `overview/`) with their model, `status.rs` as the inbox they read, the queue order the view shows (`orchestrate.rs` now only reads the store), `live.rs` rendering for the ticket's Live tab, `run.rs` for `turn`, the configuration helpers the Project page reads, and `agent_readiness`.

The bare command is the factory: in a configured repository it opens the view on a terminal and prints what `status` printed otherwise (also with `--json`); outside one it lists `projects.toml`, which `view --all` did.

`next_step` and its tests moved to `next_step.rs`, behind `#[expect(dead_code, reason = "moved to the model by MIS-0165")]` outside tests.

Differences from the brief: `init --authority REMOTE` was already gone in PR 2, and `project add <url>` is what sets a repository up for a server, so there is no `init --server`. The embedded instructions no longer name `merge` and `orchestrate` (version 3.1.1). `events ingest` is gone, so its three integration tests are removed; the warehouse stays queryable and `report` still spools.

Tests removed with their commands: the unit tests of `run`, `orchestrate`, `merge`, the steward launch, `run/watch`, the log capture and the redraw; in `tests/cli`, `run*.rs`, `orchestrate*.rs`, `merge*.rs`, `steward.rs`, `held.rs`, `notebook.rs`, `note_import.rs`, and the tests of `view`, `view --all`, the notebook and the sessions fixtures that needed a launched agent in `clean.rs`, `read.rs`, `rules.rs`, `worktree.rs`, `caps.rs`, `forms*.rs`, `help.rs`, `exit_codes.rs`. The `status`, `overview` and `view` tests that survive now run the bare command.
