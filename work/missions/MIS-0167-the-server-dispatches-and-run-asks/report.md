# Report of MIS-0167

## What was built

The server now decides by itself when a job can go to a runner, and `run` only asks.

**Setting `dispatch`.** `auto` (default) or `manual`, in the model's Flow (`Setting::Dispatch`), settable with `minifactory settings set dispatch manual` and shown by `settings show` and the factory view. Under `auto` a runner that is free takes the next job it can run, which is what the pull claim of MIS-0166 already does, so no command is needed. Under `manual` every job made is `held`: migration 9 adds a `released` column to `jobs` (a column and not a state, so the one-open-job index still counts a waiting job as open). Under `manual` a claim takes only released jobs, so a job queued before a flip to `manual` is held too; under `auto` every queued job is takeable. The claim and the `jobs` read compare the column with the setting at read time, so a flip needs no write.

**Release.** `Work::Release` and `POST /p/<slug>/release` take the missions named by the human, plus the project-bound triage job when asked. They set `released` on those missions' queued jobs, and refuse the whole request, releasing nothing, if one named mission has no open job and answer where each open job waits: its state, and how many queued jobs a runner takes before it (priority, then age). A mission the flow calls for no session on comes back in `none`. Only a human token may release; a runner or job token is refused. The request writes no entity and starts nothing.

**CLI.** `minifactory run <MIS-ID>...` and `run --triage` call the release route and print one line per job, such as `MIS-0001 coder job 1 queued: next for a runner`, or `--json`. A mission with no session called for is refused in one line. `run` launches no process: the code of `run.rs` has no spawn, and the test below shows no session appears. The old flag `--steward` is now `--triage` (DEC-0114).

## Choices to know about

- Pull stays the only way a job moves: "the server starts each job by itself" means a queued job is available to the next free runner at once. The server never launches anything (MIS-0170 does).
- `sessions_at_once` is still not read. Capping claims by it would change the claims of MIS-0166's tests (the default is 1), and each runner already is one slot. Left for MIS-0170, where a machine's slots are known.
- The triage job is released by role name `triage`, a string in the `jobs` table. No such job exists until MIS-0265 queues it, so `run --triage` answers `no job waits for a runner` today. The `Role::Steward` rename itself is MIS-0264's.
- `ahead` counts every queued job a runner may take, whatever its offer: it is a rough place, not a promise.
- The `jobs.mission` column is `NOT NULL`, so the project-bound triage job needs MIS-0265 to make it nullable or give it a project key; `run --triage` is tested only for the answer with none waiting.

## Review fix round

The one-pass review found that a job queued under `auto` stayed takeable after a flip to `manual` (now decided at claim time, tests `a_job_queued_under_auto_is_held_when_the_setting_flips_to_manual`), and that a release naming a mission with no job released the others before the error (now refuses first, test `a_release_naming_a_mission_with_no_job_releases_nothing`).

## Touches

Ely widened the touches for this mission (his message of 2026-12-05, "J'autorise"). The files outside the original list, now added to `mission.md`:

- `crates/minifactory-model/src/settings.rs` (the `Dispatch` type and `Setting::Dispatch`)
- `crates/minifactory-model/src/change/runs.rs` (one test of main stopped compiling after MIS-0181 added `route` to `ChecksPassed`: `route: None`)
- `crates/minifactory-cli/src/cli.rs`, `main.rs` (`--triage`), `settings.rs` (the key), `client/mod.rs` (`release`), `view/factory.rs` (the row and an exhaustive match)

Test helpers in `crates/minifactory-server/tests/server/jobs.rs` and `merge.rs` became `pub(crate)` so the new test reuses them, and `SCHEMA` in `import.rs` is 9. Three tests of main did not compile against main's own new signatures (`checks.rs`, `ticket_follow.rs`, and `runs.rs` above); they follow them, with no assertion changed.

## Tests removed

None. No test was made false: `agents steward run` still answers "queue not available yet" (it is a factory agent job, MIS-0264 and MIS-0265), and `run nonsense` / `run MIS-9` still fail as usage errors.

## Checklist

- Two fake runners never get the same job, a mission runs from ready to merged: `dispatch::a_mission_runs_from_ready_to_merged_on_two_fake_runners` (two claims at once, one job; coder steps with the job token; change opened and checks passed on the fake code host of MIS-0158; reviewer job to the other runner; valid verdict; squash merge once; no open job left). The coder and reviewer jobs are claimed and ended by the fake runners, the recorded GitHub of MIS-0127 is the fake `CodeBackend` of `merge.rs`.
- `manual` holds jobs until `run` releases them: `dispatch::under_manual_a_job_waits_held_until_run_releases_it`, `a_release_says_where_each_job_waits_and_leaves_the_others_held`, `setting_dispatch_back_to_auto_lets_held_jobs_go`, `only_the_human_releases_a_job`, `under_auto_a_free_runner_takes_a_job_with_no_command`, `a_release_of_a_mission_the_flow_calls_nothing_for_says_so`.
- `run` launches no process: `run_request::run_says_where_the_job_of_a_ready_mission_waits_and_starts_nothing` (no session after the run), `under_manual_dispatch_run_is_what_releases_the_job`, `run_triage_with_no_triage_job_waiting_says_so`, `run_of_a_mission_the_flow_calls_nothing_for_is_refused_in_one_line`, `dispatch_is_auto_or_manual`. The tests run the real binary against an in-process server.
- Local runs: `cargo test -p minifactory-server` 191 passed (with the `duckdb` binary on PATH), `cargo test -p minifactory-model -p minifactory-protocol` pass, `cargo test -p minifactory-cli` all pass except `debrief::each_ends_with_the_debrief_in_its_five_fields`, which fails because `.claude/skills/run-bench/SKILL.md` has no Debrief section; the file is not touched here. `cargo fmt` was run. Clippy and the workspace suite are left to CI.
