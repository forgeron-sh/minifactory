# MIS-0276 report

A mission now holds the context paths of its `mission.md`, the pack lists them under `context/`, and `minifactory start` fills each one with the file as it is on the base of the worktree.

## What changed

`Mission.context` is a list of repository paths, written once at creation and absent from the snapshot when empty, so older missions read back the same. A plan file takes `context = ["..."]`. The model refuses a path that is empty, absolute, holds `..`, `.`, an empty segment, a backslash or a colon, as a `PlanIssue::ContextPath`, so `mission new --from` writes nothing for it. `pack` writes one `context/<path>` file for each listed path, with the content of the matching `ContextEntry` or a placeholder naming the path. A path whose file name is a decision the mission lists as decided is skipped, since `decisions/` already holds it. The server needed no change: it passes no entries, so every listed path comes out as a placeholder, which `start` then replaces.

`start` reads the base as the merge base of `origin/main` and `HEAD`, else `HEAD`, and leaves the placeholders when the repository has no commit. Each `context/` file is read with `git cat-file` from that commit, never from the working tree. A file the base lacks keeps its placeholder. A file over 256 KiB, or one that is not UTF-8 text, becomes a note naming the path and the reason, without any of its content. The files are sealed read-only like the rest of the pack.

## Checklist, line by line

- A mission keeps its paths and the model refuses one outside the repository: `cargo test -p minifactory-model` (946 passed), tests `a_mission_records_its_context_paths_and_an_older_one_reads_without` and `a_context_path_outside_the_repository_is_a_plan_issue`; through the CLI, `a_plan_keeps_its_context_paths_and_refuses_one_outside_the_repository`.
- The pack lists the paths and leaves out a decided decision: `the_pack_lists_the_context_paths_of_the_mission_before_any_content_is_read`, `a_decision_listed_as_context_is_not_repeated`, `a_listed_context_path_missing_on_the_base_is_a_placeholder_naming_it`.
- `start` writes each file read-only and a placeholder for a missing one: `start_writes_the_context_files_from_the_base_and_a_placeholder_for_a_missing_one` (the working tree is edited after the base, and the pack holds the base's text).
- Over the cap or not text: `a_context_file_over_the_cap_or_not_text_is_replaced_by_a_note`.
- `cargo fmt` is clean. `cargo test -p minifactory-cli --test cli`: 560 passed. Clippy is left to CI by the project rules.

## Choices and limits

- The size cap is 256 KiB, kept in `start.rs`; the mission did not name a number.
- A file that is not text gets a note too, not only a file over the cap, because a pack file is a `String`.
- The base is not refreshed after the session started, as accepted in the mission: `start --refresh` rereads it.
- `mission.md` files of this repository carry `context` in their front matter; nothing reads those into the model yet, since missions here are plain files (DEC-0001). Only `mission new --from` takes the field.

## Touches

Ely widened the mission's touches (message of 2026-12-05 21:43 UTC). Used beyond the listed ones: `crates/minifactory-model/src/entity.rs` and its tests, `crates/minifactory-cli/src/plan.rs` and `crates/minifactory-cli/src/mission.rs`, where the mission type and the plan file live. `mission.md` lists them now.

## Tests removed

None.
