# MIS-0268 report

`minifactory start` now loads the role's method as a skill next to the workspace, and a tool with no skills folder gets `.minifactory/INSTRUCTIONS.md`. One milestone, tests committed first (2d8da079), then the code.

## What changed

- The four role texts stay the single source: `instructions.rs` wraps each one as a skill (`minifactory-write-mission`, `minifactory-implement-mission`, `minifactory-review-mission`, `minifactory-apply-fixes`). The steward has no skill, as asked, because MIS-0264 removes it; `instructions steward` still prints its text. The `instructions` command prints the unchanged body, so the existing tests on it hold.
- The texts read the mission, milestones, decisions and review from `.minifactory/` and keep `show` and `log` only for what the pack does not hold (a fix item, a question, notes, another mission). No text names `minifactory instructions`.
- `start` writes `<skills folder>/minifactory-<name>/SKILL.md`, adds that path to `info/exclude`, and removes the skill of another role left by an earlier session.
- `agent.toml` gains `skills = "<folder>"`, checked to stay inside the worktree. Without the key, a `claude` command uses `.claude/skills`, and so does a missing `agent.toml`; any other tool gets the fallback file, and the pack's README gets a "Your method" section naming it. `start` reads the agent named `default`; a pool's agent is not known to it.
- Instructions version 4.4.0 with its changelog entry.

## Decisions I took

- Widened touches (Ely's authorisation, written into the mission's `touches`): `crates/minifactory-cli/src/run.rs` and `run/**` for the `skills` key and `default_agent`.
- The skills have no `references/` folder: the texts already hold what the repository skills keep in references.
- A broken `agent.toml` fails `start` with the file and key, as `run` does. An `agent.toml` with only named agents and no `default` falls back on the Claude folder.
- The skill is not made read-only, unlike the pack, because agent tools may rewrite skill folders; it is rewritten at each `start`.

## Checklist, with proof

- Coder skill and clean `git status`: `start::start_as_coder_writes_the_implement_mission_skill_and_git_does_not_see_it`, and `each_agent_role_gets_its_own_skill_and_no_other`.
- No `minifactory instructions` in a skill, every command exists: `instructions::tests::no_skill_asks_the_agent_to_fetch_its_instructions_or_to_show_what_the_pack_holds` and `each_command_a_skill_names_exists_in_the_binary`.
- No skills folder gives `INSTRUCTIONS.md` and a README that names it, stable on refresh: `start::an_agent_declaring_no_skills_folder_gets_instructions_md_and_the_readme_names_it`. Also `an_agent_declaring_a_skills_folder_gets_the_skill_there`, `a_skills_folder_outside_the_worktree_is_refused`, `a_claude_command_without_a_skills_key_uses_the_claude_folder`, `a_session_started_again_leaves_one_skill_and_refresh_keeps_it`.
- `instructions coder` prints the coder text: `instructions::each_agent_role_prints_its_file_outside_a_repository` and `forms_commands::instructions_is_the_same_document_in_every_form`, unchanged.
- Version and changelog: `instructions_version::the_version_is_4_4_0_and_its_changelog_entry_stands_above_4_3_0`.
- Gates: `cargo fmt`; `cargo clippy -p minifactory-cli --all-targets -- -D warnings` clean; `--test cli` 598 passed; `--test instructions_version` 2 passed; the binary's unit tests 721 passed with 3 failed before my fixes, of which 2 were texts I had changed (fixed, now 24 of 24 in `instructions::`) and 1 is `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, which needs the `duckdb` binary absent from this container (CI installs it).

## Review round

One pass found: a trailing slash in `skills` could break the exclusion line (fixed, the folder is rebuilt from its parts, with a test). Accepted and left: a skill written in an earlier skills folder stays if `agent.toml` changes the folder (MIS-0271 `finish` removes skills); `default_agent` falls back on the Claude folder when the default agent is absent; no test reads this repository's `.claude/skills/` for a name collision, the `minifactory-` prefix is the guard; `author.md` keeps `show <DEC-ID>` for decisions the draft does not list.

## Not done

- Removal at the end of a session: MIS-0271.
- The repository's own `.claude/skills/` are unchanged, kept in line by hand (accepted risk).

## Tests removed

- `the_version_is_4_3_0_and_its_changelog_entry_stands_above_4_2_0` in `crates/minifactory-cli/tests/instructions_version.rs`: renamed to `the_version_is_4_4_0_and_its_changelog_entry_stands_above_4_3_0` because the instructions version moved to 4.4.0, main having taken 4.3.0, as the mission asks. The assertion is the same one on the new version.
