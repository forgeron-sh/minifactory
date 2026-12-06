# MIS-0285 report

The project can now queue one `triage` job, a runner claims it with a token bound to the project and the role `triage`, and the session runs in a scratch folder that holds a project pack. The design of the mission held; the choices below are where the code had to pick.

## What was built

**Milestone 1, the project-bound job.**
- Model: `JobKind` (`flow`, `triage`) with `JobKind::check`, which says a flow job needs a mission and a triage job has none, `triage_job(settings)` for its needs (role `triage`, no build, the model and effort Settings names for the role).
- Protocol: `Job` gains `kind` and `batch` and its `mission` is optional; `JobScope.mission` is optional, and a scope with no mission is the triage job's.
- Server: migration 13 adds `kind` and `batch` to `jobs`. A triage job keeps an empty `mission`, so the NOT NULL of the table stays, the one-open-job index lets the project hold one open triage job, and a CHECK ties `kind` to the empty mission. The claim starts a project-bound session (`Session::for_triage`). The token of a triage job, scoped to no mission, may act only as the role `triage` and only on: the tickets of its batch (events), its own session, its own questions and questions it creates, a draft delivery with origin `triage`, and the project's drives. A mission, a milestone, a fix, a decision, Settings, a group, a ticket outside the batch and a creation of a ticket are refused.

**Milestone 2, queueing.**
- Settings: `triage` (`auto` or `manual`), `triage_settle` (seconds, 0 to a day, default 60) and `triage_batch` (at least 1, default 5), the human's only, with the CLI keys `triage`, `triage-settle` and `triage-batch` (the CLI spells its keys with dashes, as `sessions-at-once`). Settings stored before them read with the defaults.
- Model, pure: `triage_batch` (oldest tickets in `triage` with no standing recommendation and not offered before, at most the size) and `triage_due` (the oldest waiting ticket has waited the settle time).
- Server: the sweep tick (`Work::Expire`) queues the job when `triage_due`. Never while one is queued or leased. The tickets of a batch are recorded in `triage_seen`, so a ticket that stays in `triage` after the agent only asked a question about it does not make the next job; a job that fails gives its tickets back. `run --triage` makes the job at once whatever the settle time and offers every waiting ticket, seen or not. Under `triage = manual` the job waits `held`, and `dispatch` is its own key, so neither holds the other. `run --triage` releases it.

**Milestone 3, the runner and the pack.**
- Model: `workspace::triage_pack` (one file per ticket of the batch, and `missions.md`, `deliveries.md`, `decisions.md` for the open missions, the open deliveries and the titles of the accepted decisions; a list with nothing in it is not written, and the README says so).
- Server: `GET /p/{slug}/workspace/triage`, for the job's own token or a human token while a triage job is open.
- CLI: `start::prepare_project` writes the pack and the method (`INSTRUCTIONS.md`, since the triage role has no skill) in a folder that is no repository, so nothing is kept out of git. The runner runs a job with no mission in a scratch folder removed with the session (`runner/project.rs`), shares the launch, watch, telemetry and end with the mission path (`execute` in `session.rs`), starts no worktree and watches no drive, and ends the session with the agent's exit. `{mission}` reads `project` in the agent's command.

## Choices to know about

- A triage job stores an empty mission text instead of a nullable column. The alternative was rebuilding the table, with its later columns and its index, for no gain.
- The settle time is counted from the oldest waiting ticket, and is not renewed by new ones, so a steady trickle cannot postpone the job for ever (the accepted risk of the mission: a burst longer than the wait makes two jobs).
- A ticket offered to a job is not offered again by the tick, even if the job did nothing for it. A recommendation the human refuses makes the ticket wait again only for `run --triage`. A follow-up could clear the mark on refusal.
- The runner of MIS-0272 changed under this branch (drives, the watcher, the one-line prompt), so the triage session has no `finish` rules to meet: no branch, no drive. It ends `done` on exit 0.
- `minifactory start project` is not added: the runner writes the pack, and the agent reads files.
- `Job.mission` is now an `Option`, so the assertions of the existing flow tests of `jobs.rs` and `dispatch.rs` read `Some(mis(n))`. No assertion was weakened.
- `a_session_the_agent_ended_itself_is_not_ended_twice_and_still_gets_the_runners_log` raced the runner's stop requests against the runner's log append, and failed one run in four on this branch once a 28th test ran beside it (never on `origin/main` in six runs). It now waits for the log as well as for the job. Its assertions are unchanged.

## Touches

Beyond the listed ones, widened by me as Ely allowed: `crates/minifactory-cli/src/start.rs` (`prepare_project`, and `load_method` no longer assumes git) and `crates/minifactory-cli/src/client/mod.rs` (`triage_workspace`). Both are now in `mission.md`.

## Checklist, line by line

- A triage job has no mission, a flow job without one is refused, the flow tests pass: model `schedule::job::tests::a_triage_job_has_no_mission_and_a_flow_job_must_have_one`, `a_job_kind_reads_back_from_the_word_the_queue_stores`; server `triage_job::a_triage_job_has_the_kind_triage_and_no_mission_and_a_runner_claims_it`, `a_mission_job_keeps_its_mission_beside_a_triage_job`; the migration's CHECK refuses a flow job with no mission; `jobs::*` and `dispatch::*` pass (their `Option` assertions aside).
- The token writes a recommendation, a project question and a draft delivery, and is refused on a mission or a ticket outside the batch: `triage_job::the_token_of_a_triage_job_recommends_on_a_ticket_of_its_batch`, `..._is_refused_on_a_ticket_outside_its_batch`, `..._asks_a_question_at_the_project_scope`, `..._writes_a_draft_delivery_of_its_own_origin_only`, `..._is_refused_on_a_mission_and_on_anything_else`. Project drives are allowed by `triage_entity` and have no test of their own.
- Five tickets queue one job after the settle time, none while one lives, the batch is capped: `triage_queue::five_tickets_entering_triage_together_queue_one_job_after_the_settle_time`, `no_second_job_while_one_lives_and_the_next_batch_is_the_next_oldest` (batch of 2 over 6 tickets, a fake clock), `a_ticket_with_a_standing_recommendation_is_not_in_a_batch`, `the_tickets_of_a_failed_job_are_offered_again`; model `a_batch_holds_the_oldest_tickets_in_triage_up_to_its_size`, `triage_is_due_once_the_oldest_waiting_ticket_has_waited_the_settle_time`.
- Under `manual` the job waits `held` and `run --triage` releases it: server `triage_queue::under_manual_the_job_waits_held_and_run_triage_releases_it`, `under_auto_triage_a_manual_dispatch_holds_the_flow_and_not_the_triage_job`, `run_triage_makes_the_job_at_once_whatever_the_settle_time`; CLI `run_request::the_triage_settings_are_the_humans_and_run_triage_makes_and_releases_the_project_job`.
- A fake runner claims the job, runs the fake agent in a scratch folder with the project pack, and ends it: `runner::serve_tests::a_triage_job_runs_in_a_scratch_folder_with_the_project_pack_and_ends` (the agent sees the role `triage`, `.minifactory/README.md` and `tickets/<ID>.md`, no `MIS-` in its folder, no repository, the session has no mission and ends `Exited { code: 0 }`, the folder is gone). The pack: model `workspace::tests::a_triage_pack_*`, server `triage_pack::*`.
- `cargo fmt` and the tests of the touched crates: see Commands.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt` | clean |
| `cargo test -p minifactory-model -p minifactory-protocol` | pass |
| `cargo test -p minifactory-server` | 16 fail, all the tests that need the `duckdb` binary (warehouse, checks, alerts, http query), as on `origin/main` |
| `cargo test -p minifactory-cli` | pass except the two tests that need `duckdb` (`events::...every_builtin_view...`, `doctor::a_machine_that_can_run_the_factory_exits_0`) |

Clippy and the full workspace are left to the CI.

## Tests removed

None.

## Dependencies

None added.

## Review fix round

The one-pass review found that a held job could keep tickets the human had since moved. The token is now refused on a ticket no longer in `triage`, the pack leaves such tickets out (`triage_job::a_ticket_the_human_moved_while_the_job_waited_is_no_longer_the_jobs_to_treat`), and any job that does not end `done` gives its tickets back. Left as is: a triage token cannot append to a delivery it created (it writes the draft, the human moves it), and project drives and the server-side refusal of a flow job with no mission rest on `triage_entity` and the migration CHECK without a test of their own.
