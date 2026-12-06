# MIS-0272 report

The runner now prepares a session the way `minifactory start` does, keeps the drives in step with the watcher while the agent runs, and holds the end of the job to the rules of `finish`.

Before the agent starts, the runner writes the workspace into the worktree with `start::prepare` (the pack, the role's skill in the agent's skills folder, and `.minifactory/` and the skill kept out of git). It opens the session's watcher on the drives of the mission and attaches it. The agent is launched with one fixed line, `Read .minifactory/README.md and follow it.`, in place of the template of `agent.toml`. While the agent runs, the runner's tick passes the watcher over the drives instead of the old "save when writing stops" saves, which are gone together with `runner/drives.rs`.

When the agent exits cleanly, the runner flushes the watcher (15 s at most, as `finish` does), reads the facts with `finish::facts_of` and applies `check_finish`. A reason that stands marks the job `failed`, the session ended as `Failed`, and each reason is a line `minifactory: cannot finish SES-N: <reason>` at the end of the session's log, which is where the job's failure reason is kept (the job has no other field for one). A non-zero exit stays failed as before, with its drives still flushed.

When the agent ran `finish` itself, the session is already over and the server has already closed the job (a job token that ends its session ends its job). The runner then writes no second end and sends nothing to `jobs/.../finish`; it appends its log through the runner's own token, since the job's is spent.

## Checklist, line by line

- Unsynced file leaves the job not done with the refusal as its reason: `cargo test -p minifactory-cli --bin minifactory runner::serve_tests::an_agent_that_ends_with_a_drive_file_unsynced...` (the server refuses `.env`; the job is `failed`, the session did not exit 0, the log holds `cannot finish` and `.env`). `an_agent_that_did_not_push_its_branch_leaves_the_job_failed` covers a second reason.
- Prompt is one line naming the README: `the_prompt_is_one_line_naming_the_workspace_readme`, and `the_agent_gets_the_model_and_effort...` checks the argument itself.
- `.minifactory/` and the skills are in the worktree and not on the branch: `the_agent_finds_its_workspace_and_skill_in_its_worktree_and_none_of_them_on_the_branch` (`git status` empty, nothing tracked, and `git ls-tree` of the pushed branch in `origin` holds neither).
- Agent that ended its own session is not ended twice: `a_session_the_agent_ended_itself_is_not_ended_twice_and_still_gets_the_runners_log`.
- Watcher sends while the agent still runs: `the_watcher_sends_the_drives_while_the_agent_runs_and_the_job_ends_with_its_session_and_log` (replaces `drives_are_saved_when_writing_stops...`).
- `cargo fmt` done. Tests: `minifactory-cli` bin 759 pass, 1 fails for a reason outside this mission (`events::every_builtin_view_answers_on_an_empty_warehouse` needs the `duckdb` binary); `--test cli` 558 pass, 1 fails for the same reason (`doctor::a_machine_that_can_run_the_factory_exits_0`, duckdb check). Clippy is left to CI.

## Choices and limits

- The fake agents of the runner tests now push their branch (a coder is not finished until `origin` holds it), so `World` has a bare `origin`, and `agents()` appends the push.
- A job token reaches only the drives of its mission, but the watcher opens every drive the role may read. `Watcher::attach` now drops a drive the server refuses as forbidden (with a log line) instead of failing the whole attach. Without it, `start` and `finish` run by an agent would fail as soon as another mission has a drive.
- `start::replace` removed the empty folder of the file it replaced and then failed to write: a second `start` in a worktree whose `drives/` held only the pack's index failed. It now recreates the folder.
- The session's cost (`Costed`) cannot be recorded when the agent ended its own session first, since the session is over; the usage events still reach the spool. Letting the server take `Costed` after the end is a follow-up.
- `AgentConfig.prompt` is no longer read by the runner; `agent.toml` still requires it for `run`.

## Touches

Beyond the listed ones, as the thread widened them: `start.rs` (`prepare` takes a root and an agent instead of reading the current directory, since a runner serves several sessions in one process), `finish.rs` (`facts_of`, the facts the command gathers, shared with the runner), `watch.rs` (the forbidden drive above).

## Tests removed

`drives_are_saved_when_writing_stops_and_the_job_ends_with_its_session_and_log`, replaced by the watcher test above: the saves it checked no longer exist.
