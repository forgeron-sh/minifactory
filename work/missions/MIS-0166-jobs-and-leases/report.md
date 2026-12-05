# Report of MIS-0166

## What was built

The model decides the job, the writer creates it, runners claim it on a lease.

**Model (`schedule/job.rs`).** `job_for(snapshot, settings)` calls `next_step` and, when it says launch, returns the job's `Needs`: role, model, effort, agent tool, whether it builds, priority. The model is the role's model in Settings, or the mission's own model when Settings names none for the role; the effort is the role's effort. `Offer::meets` is the matching rule (tool, model, build). `month_start` and `budget_micros` give the budget's period and unit. The lease is 300 s and the heartbeat 60 s. Priority puts the work nearest to the merge first: fixer, reviewer, coder, then the rest; ties go to the oldest job.

**Protocol.** `claim`, `heartbeat` and `finish` types (`job.rs`), and `TokenKind::Job`.

**Server.**
- Migration 8 of a project: `jobs` and `inbox`. A partial unique index keeps one open (queued or leased) job per mission and role. Server migration 2 widens the token kinds and adds `token_jobs`.
- `after_write` runs in the transaction of every accepted write: for each mission snapshot it wrote, it cancels the queued jobs the flow no longer calls for and creates the one it does, if none is open. The job's needs are stored as written, so a later `settings set` does not move a job already queued or leased.
- `claim` expires lapsed leases, stops at the budget, then takes the first queued job the offer meets, starts its session (host from the claim) and leases the job, all in the writer's one transaction. The HTTP route then mints the job token (kind `job`, bound to job, mission and session). A token that cannot be minted leaves the job to its lease.
- `heartbeat` renews the lease, records tokens, minutes and cost, and writes the session's heartbeat. `finish` ends the session with its log (the existing end-of-session write) and marks the job `done` or `failed`. `expire`, run by every claim and by the server's sweep tick, puts lapsed jobs back and marks their sessions `lost`; the cost of a lost claim stays in the job's spending.
- A job token is checked before anything is judged: its job must still be leased to it, and it writes only its mission, that mission's milestones, fix items and drives, and its own session, questions and log. Allocations, settings, activations, drive cleaning, imports and the creation of any other kind are refused. The human gate holds as before, since the kind may not act as the human.
- Routes: `POST /p/<slug>/claim`, `POST /p/<slug>/jobs/<n>/heartbeat`, `POST /p/<slug>/jobs/<n>/finish`, `GET /p/<slug>/jobs`, `GET /p/<slug>/inbox`.

## Choices to know about

- The Settings record holds one model and one effort per role, not one per difficulty, so the job takes the role's. The mission's `model` is the fallback, which is how a mission asks for a model before Settings does.
- No Settings field names an agent tool yet, so every job asks for `claude` (`DEFAULT_AGENT_TOOL`). MIS-0244 widens this.
- A lease that lapsed is enforced at the next claim or sweep tick, and at heartbeat and finish by their own clock. A plain write by a token whose lease lapsed but has not been swept still goes through: those writes carry no clock.
- `sessions_at_once` is not read here: starting jobs by themselves belongs to MIS-0167.
- Session `Costed` is not written at finish; the job row holds the usage, which the budget reads.
- The inbox is a small server-written table with its own read route, since no server-side inbox existed.

## Touches

All files are inside the mission's touches. One test constant moved with the schema: `SCHEMA` in `tests/server/import.rs` is now 8.

## Tests removed

None.

## Checklist

- Twenty claims for five jobs: `jobs::twenty_claims_for_five_jobs_give_each_job_to_one_runner` (5 got a job, 15 none, no job twice, five sessions).
- Job token scope: `jobs::a_job_token_writes_its_own_mission_and_session_and_nothing_else` (another mission's group, a human gate on its own mission, settings, a decision, claim, another job's heartbeat, a runner heartbeating); `jobs::a_claim_mints_a_job_token_that_reaches_its_project_and_carries_its_scope` for the token itself.
- Lease: `jobs::a_lease_not_renewed_for_five_minutes_requeues_its_job_and_loses_its_session` (controlled clock, renewed lease survives, the lost token writes no more); `jobs::a_job_ends_with_its_session_and_its_log_in_one_write`.
- Model and effort from Settings: `jobs::a_job_carries_the_model_and_effort_of_settings_when_it_is_made`, and the model tests `schedule::job::tests::a_ready_mission_calls_for_a_coder_job_with_the_models_of_settings` and `the_missions_own_model_is_the_fallback_when_settings_names_none`.
- Offer: `jobs::a_claim_whose_offer_lacks_a_need_gets_another_job_or_none` (three jobs, offers lacking build, tool, model), and `an_offer_meets_the_tool_the_model_and_the_build_need`.
- Budget: `jobs::once_the_budget_is_spent_claims_get_no_job_and_the_inbox_says_so_once` (one inbox entry after two refused claims, jobs again next month).
- One open job per mission, cancelled when unwanted: `jobs::a_mission_has_one_open_job_and_a_job_nobody_wants_any_more_is_cancelled`.
- Local runs: `cargo test -p minifactory-model -p minifactory-protocol` pass; `cargo test -p minifactory-server` gives 167 passed and 11 failed, all 11 in the warehouse tests (`NoDuckDb`: the `duckdb` binary is not installed in this session, CI installs it). `cargo check --workspace --all-targets` is clean and `cargo fmt` was run. Clippy and the full workspace suite are left to CI.
- Not run here, for the same reason: the HTTP routes are not covered by a test of their own; the writer and server paths they call are.

## Review fix round

The one-pass review found that a runner ending its session through the plain end-of-session write left its job leased, so the lease put finished work back, and that a job's end did not ask the flow again about its mission. Both closed: any end of a session by a job token now closes the job (`done` on exit code 0, `failed` otherwise), and closing a job, by `finish` or not, re-evaluates the mission so the next job of the same role is made. Test: `jobs::a_runner_that_ends_its_session_without_finish_does_not_see_its_job_again`. Two matches on `Entity` that ended in `_` are now `let ... else`. Left as is, on purpose: a lapsed lease not yet swept still allows plain writes (they carry no clock), and `job_for` uses `next_step` without a last launch, as the mission says to move it unchanged.
