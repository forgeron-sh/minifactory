# MIS-0277 report

The pack route now goes through `Project::workspace_for`, which binds the requested role to the role of the job a job token belongs to. A coder job asking for the pack of the reviewer is refused with a message naming both roles. A human or owner token may ask for any role. The other checks of the route (own mission only, human role only for human tokens) moved there unchanged.

## Checklist, line by line

- A reviewer job token asking for the coder's pack is refused naming both roles, and its own passes: the end of `a_mission_runs_from_ready_to_merged_on_two_fake_runners` (dispatch.rs). A coder job asking for the reviewer's pack:  `cargo test -p minifactory-server --test server workspace`, test `a_job_reads_the_pack_of_its_own_role_and_not_of_another`.
- A human token reads the pack of any role: `a_human_reads_the_pack_of_any_role` in the same run.
- Result of `cargo test -p minifactory-server --test server -- workspace a_mission_runs_from_ready`: 5 passed. `cargo fmt` done, `cargo clippy -p minifactory-server --all-targets -- -D warnings` clean.

## Choices

The job's role is read from the jobs table through `Project::jobs`, since the job token's scope holds no role. A token whose job no longer exists is refused.

## Touches

None outside the listed ones.
