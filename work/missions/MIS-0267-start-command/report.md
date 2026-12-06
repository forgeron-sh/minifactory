# MIS-0267 report

`minifactory start <MIS-ID | SES-ID>` asks the server for the pack of MIS-0266 and writes it under `.minifactory/` of the current worktree, files read-only, adds `/.minifactory/` to the repository's `info/exclude` once, and prints the path of the README (with `--json`: `readme`, `sync_id`, `written`, `removed`). A session id gives its mission and role; a mission id takes `--role`, else the role marker's, else coder. Without `--refresh` the folder is emptied and written again; with it only files whose content differs are rewritten and files no longer in the pack are removed (with the folder of a milestone that went away). A path of the pack that would leave the folder is refused. `check mission` now also names every `.minifactory/` path held by a commit of the branch.

## Checklist, line by line

- `start` writes the pack read-only and git does not see the folder: `cargo test -p minifactory-cli --test cli start`, test `start_writes_every_file_of_the_pack_read_only_and_git_does_not_see_the_folder` (README, mission, milestones present and read-only, `git status --porcelain` empty).
- `--refresh` rewrites the changed file only and removes a stale milestone file: `refresh_rewrites_the_files_that_changed_and_removes_the_ones_that_went_away` (written is `["mission.md"]`, removed is `["milestones/09.md"]`, README untouched).
- A commit holding `.minifactory/mission.md` is refused: `a_commit_holding_a_path_of_the_workspace_is_refused_by_check` (exit 1).
- `start` twice gives the same tree: `start_run_twice_gives_the_same_files`.
- Unknown mission fails in one line and leaves no folder: `start_names_the_mission_it_cannot_find`.
- `cargo fmt` done. `cargo test -p minifactory-cli`: the `cli` integration binary (591 tests), `client`, `sync` and `cache` pass; the unit binary passes except `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, which fails here only because the `duckdb` binary is not on PATH of this sandbox (CI installs it). Clippy is left to CI.

## Choices and limits

- The pack has no `context/` folder from the server (note of MIS-0266), and the model's `Mission` lists no context paths, so this milestone writes none. Adding context files from the mission's base is left to a follow-up.
- A file made writable by hand is overwritten by `--refresh`, as accepted in the mission.
- The worktree shares `info/exclude` with its repository, so the line is shared by all worktrees.

## Touches

Ely widened the mission's touches (message of 2026-12-05 21:43 UTC). Used beyond the listed ones: `crates/minifactory-cli/src/help.rs` and `crates/minifactory-cli/tests/cli/help.rs` (the new command belongs to the agents' circle, which two tests list), and `work/missions/MIS-0267-start-command/mission.md` (status `ready`).

## Tests removed

None.
