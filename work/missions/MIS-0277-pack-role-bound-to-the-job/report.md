# MIS-0277 report

The pack route now goes through `Project::workspace_for`, which binds the requested role to the role of the job a job token belongs to. A coder job asking for the pack of the reviewer is refused with a message naming both roles. A human or owner token may ask for any role. The other checks of the route (own mission only, human role only for human tokens) moved there unchanged.

## Checklist, line by line

- Own role passes, another role is refused naming both: `cargo test -p minifactory-server --test server workspace`, test `a_job_reads_the_pack_of_its_own_role_and_not_of_another`.
- A human token reads the pack of any role: `a_human_reads_the_pack_of_any_role` in the same run.
- Result of the run: 4 passed. `cargo fmt` done, `cargo check -p minifactory-server` clean. Clippy is left to CI.

## Choices

The job's role is read from the jobs table through `Project::jobs`, since the job token's scope holds no role. A token whose job no longer exists is refused.

## Touches

None outside the listed ones.
