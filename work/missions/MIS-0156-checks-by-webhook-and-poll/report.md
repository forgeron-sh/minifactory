# MIS-0156 report

## What was built

The model gains `ChecksRecorded`, an event of the mission that keeps it in `checks` and carries one `CheckRun`: the host's number for the run, its head and its jobs with their states (`pending`, `passed`, `failed`). A run with no job counts as pending, and a failed job fails the run. Like `ChangeOpened` and `ChecksPassed`, only the server's own token may write it. `ChangeRuns` is what the host reports for a change's head now.

The server gains `checks_flow`. `refresh` asks the code host for the runs at the change's head through the new `CodeBackend::runs`, drops any run whose head is not the change's, keeps only the jobs of the project's gate when it names some, records the runs that changed since their last record (an unchanged run is not recorded twice), and, when every run passed, writes `ChecksPassed` in the same group, which moves the mission to review. A pending run waits. A failed run is recorded and nothing more: the fix round is MIS-0157's.

The webhook is `POST /p/<slug>/github`. It has no bearer token. The delivery is verified with HMAC SHA-256 against `github.webhook_secret` (ring, constant time) before anything is read; a wrong or missing signature is a 401, and with no secret configured the route is a 404. `check_run`, `check_suite` and `pull_request` deliveries only say which change to look at and at which head: the runs themselves are always read from the host, so a webhook and a poll reach the same state. A delivery whose head is no longer the change's changes nothing. With `github.poll` (seconds) the server reads every change in `checks` at that interval instead. `[projects.<slug>] gate = ["job"]` in `server.toml` names the gating jobs until MIS-0128 moves it into Settings.

The GitHub implementation of `runs` groups the head's check runs by the Actions run number found in their page address, and falls back to the job's own id.

## Differences from the mission text

- The `hmac` crate is not added: `ring`, already the server's TLS and JWT provider, does the HMAC and its constant-time verification, as MIS-0155 did for the JWT.
- The mission asks for "its section of `server.toml`" without naming it: it is `[projects.<slug>]`, with the `gate` list of job names, since a check run does not carry its workflow's name.
- Files outside the listed touches had to change because a new event breaks every exhaustive match on it: `crates/minifactory-store/src/group.rs`, `crates/minifactory-cli/src/view/ticket.rs` (one display line, so MIS-0147 PR 2 may conflict on it trivially) and `crates/minifactory-model/src/stored.rs`; the mission's touches now list them. `tokio` gains its `test-util` feature as a dev-dependency for the poll's controlled clock.

## Code removed

None of DEC-0093's code is removed here: the local merge and the reviewer's reruns go with MIS-0158.

## Checklist

- A run whose head is not the change's head is ignored: `tests/server/checks.rs`, `a_run_at_another_head_is_ignored_and_the_one_at_the_head_counts` (two runs, one at an older head, only the other recorded; a notice naming the older head changes nothing).
- A webhook with a wrong signature is refused with 401 and changes nothing: `a_webhook_with_a_wrong_signature_is_refused_with_401_and_changes_nothing`, over HTTP on a running server; the same test then sends the right signature and the mission goes to review. `the_signature_is_checked_in_full` covers a changed body, another secret and malformed headers.
- With `github.poll` set and no webhook, a passing run is seen within one interval: `with_a_poll_and_no_webhook_a_passing_run_is_seen_within_one_interval`, with the clock paused and advanced by exactly one interval.
- Also: pending waits, failed is recorded and stays in `checks`, passing moves to review (`a_pending_run_waits_a_failed_one_is_recorded_and_a_passing_one_moves_to_review`); only gating jobs decide and an unchanged run is recorded once; the model's `a_recorded_run_keeps_the_mission_in_checks_and_is_refused_anywhere_else`; the GitHub grouping of jobs into runs, `the_runs_of_a_head_are_grouped_by_the_number_their_page_names`.
- Gates run here: `cargo fmt`, and `cargo test` for `minifactory-model` (800 passed), `minifactory-store` and `minifactory-server` (83 passed; the 3 warehouse tests need `duckdb` on PATH, which this session could not run). Clippy and the full workspace suite are left to CI.

## Not proven here

No test calls GitHub: the real App and a real signed delivery are not exercised, and the manual run on a scratch repository is still to do (it also covers MIS-0155's open pull request). The `check_run` payload of GitHub is read from its documented shape; a delivery for a check that names no pull request (a push to a branch with no change) is ignored.
