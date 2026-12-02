# MIS-0082 report

Branch `claude/practical-feynman-nidh1x`. The first session was lost after milestones 1 and 2 (b9bce7e, ca11846, 0e32746, 33e8a67); this session checked them against the mission, then did milestone 3. Final checks on the last commit: `cargo fmt` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` 2152 passed, 0 failed.

## Tests seen failing first

- b9bce7e (milestone 1 tests), run in a worktree: `the_writing_texts_give_one_template_per_type`, `the_writing_texts_give_a_non_blocking_question_line`, `the_writing_texts_say_where_long_detail_goes`, `the_writing_sections_are_the_same_apart_from_scope_and_detail` fail (4 of 13).
- 0e32746 (milestone 2 tests): `each_text_names_the_commands_of_its_role` and `the_coder_and_the_fixer_name_no_notebook_and_claim_with_their_item` fail.
- Milestone 3 tests commit: `each_text_names_the_commands_of_its_role`, `no_text_names_a_file_of_this_repository_or_a_rust_tool`, `the_writing_texts_give_a_non_blocking_question_line` (new scope-count assertion), `the_reviewer_rules_on_the_notes_of_the_mission_scope` and `the_author_reads_notes_and_the_changelog_opens_with_the_major_version` fail (5).

## Check of the earlier commits

Milestones 1 and 2 match the mission, with one defect found: the question line of all three texts read `--scope --scope <MIS-ID|project>`, which the milestone 1 test did not catch. Fixed in the milestone 3 commits, with an assertion (one `--scope` on the question line) in the tests commit.

## Checklist

- Templates (line 1): `the_writing_texts_give_one_template_per_type` and the three tests beside it, failing at b9bce7e, passing now.
- Coder and fixer (line 2): `each_text_names_the_commands_of_its_role`, `the_coder_and_the_fixer_name_no_notebook_and_claim_with_their_item`; failing at 0e32746.
- Reviewer (line 3): `each_text_names_the_commands_of_its_role` (`notes --scope <MIS-ID>`, `notes --for <MIS-ID>`, the six moves, `note write`, `--scope project`) and `the_reviewer_rules_on_the_notes_of_the_mission_scope` (the rule on notes of the mission scope, questions left to the human); `reviewer.md` section "The notes".
- Four texts (line 4): `COMMON` holds `minifactory notes`, `FORBIDDEN` holds `notebook` and `Notebook`, in `each_text_names_the_commands_of_its_role` and `no_text_names_a_file_of_this_repository_or_a_rust_tool`.
- Preserved (line 5): `the_embedded_texts_name_only_commands_of_the_binary` unchanged and passing; merge round test and `tests/cli/instructions.rs` unchanged and passing. Only `minifactory notebook` left `COMMON`. One consequence, ruled: `reviewer` still requires `minifactory drive save` (an old assertion I did not weaken), so the reviewer's rules now say it only restores the mission drive and `drive save` is not its to run there.
- Version (line 6): `instructions/VERSION` is `2.0.0`; `instructions/CHANGELOG.md` opens with a 2.0.0 entry dated 2026-12-02 (changes per role, skills and `work/` unchanged because of DEC-0001, expected effect, "Measure: logging only, in `work/flow-log.md`."). Guarded by `the_author_reads_notes_and_the_changelog_opens_with_the_major_version`.
- Doc comment (line 7), quoted from `src/instructions.rs`: "They differ in one place only, where a note goes: the texts write typed notes with `minifactory note` and read them with `minifactory notes`, while the skills keep writing `work/notebook/` files, because this repository does not run on Minifactory (DEC-0001) and has no store to write notes in."
- Guide (line 8): `docs/getting-started.md` has rows for `note write` (types, properties, scope, link, caps, who writes where), `claim`, the reviewer or human moves, the human gates `accept`, `acknowledge`, `close`, the output line `<type> <id> <status> <scope> <title>` (checked by running `note write` in a scratch repository: `note NTE-0001 open project t`), and the import note on the `notebook` row. It was checked by reading, not by a test.
- Checks (line 9): see the first paragraph.

## Rulings and notes

- `question ask` in an agent text for the reviewer carries `--scope project`; the doc says an agent's question defaults to its mission, so the coder and the fixer line names `--scope <MIS-ID>` as the test requires.
- The roles allowed to run `fix`, `mitigate`, `obsolete`, `archive` and `move-to-project` are written as "reviewer or human", as the mission's notes say; I did not read the role checks of each in the code beyond `claim` (coder, fixer) and the project-scope write (reviewer, human).
- The reviewer's suspicion-from-reading wording in "Decide what blocks" now points to a read-only defect or a non-blocking question (the old text said a note of kind `question`).
- Nothing outside `touches` was changed except this report; no command was refused to a role.
