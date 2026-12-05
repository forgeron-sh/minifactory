# MIS-0147 report

This report covers milestone 1, the first of two pull requests. Milestones 2 and 3 follow in the second and extend this file.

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
