# MIS-0266 report

The server now answers `GET /p/{slug}/workspace/{mission}/{role}` with the pack of DEC-0115: a list of files (path, content, read-only flag) and the `syncId` they are all as of. The composition is `minifactory_model::workspace::pack(facts, role)`, a pure function.

## What the pack holds

`mission.md`, `milestones/NN.md` (state and checklist), `decisions/DEC-NNNN.md` for each decision the mission lists as decided, `tickets/` for the tickets it closes, `questions/` for its open questions, `review/` (the findings of the open round, for a fixer and a reviewer only), `drives/` (only the drives the role may read; a reviewer receives a drive only when the drive names it, so the coder's scratch never reaches it), and a `README.md` that names exactly the folders present and the commands that write. A decision or a context path the project does not hold becomes a placeholder file that names it.

## Checklist, line by line

- Coder and reviewer packs: `cargo test -p minifactory-model workspace` (tests `a_coders_pack_holds_...`, `a_coders_pack_holds_no_review`, `a_fixers_pack_holds_the_brief_of_the_round`, `a_reviewers_pack_holds_the_reports_and_no_scratch_drive`, `a_reviewer_reads_a_drive_that_names_it`, `a_drive_a_role_may_not_read_is_left_out`): 9 passed.
- Placeholder for a missing context path: `a_listed_context_path_missing_on_the_base_is_a_placeholder_naming_it` and `a_listed_decision_the_snapshot_lacks_is_a_placeholder_naming_it`.
- One `syncId`: `cargo test -p minifactory-server --test server workspace`, test `a_pack_holds_files_that_all_come_from_the_sync_id_it_names`: a decision is created while a slow read is paused between its `syncId` and its entities; the slow pack shows the placeholder at the older `syncId`, a fresh pack shows the decision. 2 passed.
- README: `the_readme_names_each_folder_of_the_pack_and_only_those`, for a coder, a reviewer and a fixer.
- `cargo fmt` done. The model and protocol tests pass. In the server test binary 16 tests fail here only because the `duckdb` binary is not on PATH of this sandbox (warehouse, checks, alerts, http query); CI installs it. Clippy is left to CI by the project rules.

## Choices and limits

- Context entries are files of the mission's base, which the server does not hold, and the model's `Mission` has no list of context paths yet. `Facts.context` exists and is tested; the server passes none today, so a client that writes the pack (MIS-0267) adds them.
- The `review/` folder holds the fix items of the open round (`round_fixes` and the merge item). A reviewer's pack holds them too, as the only reports the model keeps.

- The route refuses a job token that asks for another mission's pack, and a token that may not act as the human asking as the human. The server does not yet bind the requested role to the job's own role: `start` (MIS-0267) is the caller, and a job token naming another agent role in its own mission is left to a later mission.
- A milestone file holds its state and its body, which carries the objective and checklist; the model keeps no touches per milestone, so none is written.

## Touches

Ely widened the mission's touches (message of 2026-12-05 21:43 UTC). Used beyond the listed ones: `crates/minifactory-server/tests/server/ticket_follow.rs`, `crates/minifactory-server/tests/server/main.rs` and `workspace.rs` there (all under `crates/minifactory-server/**`, listed). The first fixes a compile error already on main: `impl CodeBackend for Issues` defined `job_log`, `workflow` and `rerun_failed` twice, so the server test binary did not build.

## Tests removed

None.
