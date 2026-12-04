# Review of MIS-0114

Reviewed head: ca5633b on `mis-0114` (base 9d400e4). Recorded code commit: 0b3822d.

**Verdict: valid.**

Blocking findings: none. Chores: none. Notebook candidates: four notes, none blocking.

## Checks, and which case applied

`git diff --stat 0b3822d ca5633b` lists only the mission folder (`mission.md` +1, `notes/checks.md`, `report.md`). No code or test changed after the record. `notes/checks.md` is complete (fmt, clippy, whole suite with counts, on 0b3822d). So the record case of review-mission 2.2.0 applied: no rerun of the whole suite.

Run at ca5633b, target dir outside the repository:
- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- The eight new end-to-end tests of the cli target plus the unit tests `the_coder_commits_the_tests_before_it_declares_them` and the `lane` filter (5): all pass. The eight e2e tests ran in 0.34 s together; none is near 10 s.
- The mission adds no concurrency test, so step 5 of the full lane has nothing to repeat.

## Old-code run (full lane, step 2)

Worktree at 9d400e4 with `tests/cli/**` and `run/tests.rs` taken from ca5633b, own target dir (removed after). `cargo test -p minifactory-cli --test cli`: 1002 passed, 19 failed. The new tests that fail there: `exit_codes::a_malformed_identifier_exits_2_and_a_missing_one_exits_1`, `exit_codes::a_missing_argument_names_itself`, `coder::tests_written_refuses_files_that_are_not_committed_and_writes_nothing`, `run::a_dry_run_of_a_merged_mission_says_already_merged`, `run::a_hand_launch_is_refused_and_writes_nothing`, `run::run_launches_each_phase_and_the_agent_holds_no_launch_variable`. The changed existing tests that fail there, as expected: `read` (2), `diff`, `create`, `initiatives`, `questions` (2), `notes::a_move_refuses_what_is_not_a_note`, `coder::a_step_out_of_order...`, `review::a_review_or_fix_step...`, `run::a_lane_flag_that_differs...`, `run::run_on_a_mission_that_does_not_exist...`, `run_missions::the_old_forms_are_refused`. `coder::implementation_done_still_hashes_files_that_are_not_committed` passes on the old code: it guards preserved behaviour, as the report says. The empty-directory case of `tests-written` was already refused by `content_hash`.

Mutations of the head, each caught (the mutated tree was in the same removed worktree):
- Removing the `command.env(LAUNCHED_BY_VAR, ...)` line of `orchestrate.rs`: nine `orchestrate::*` tests and `run_launches_each_phase_and_the_agent_holds_no_launch_variable` fail. So the tests do prove that `orchestrate` sets the variable, even though `minifactory()` gives every test binary a value that is not the orchestrator's pid.
- Removing `env_remove(LAUNCHED_BY_VAR)` in `launch_session`: `run_launches_each_phase_and_the_agent_holds_no_launch_variable` fails. The agent dump is meaningful because the helper hands the binary the variable.

## Points judged

**Hand-launch check.** `require_launcher` runs first in the `Command::Run` arm for `--launch`, before the store is read, with and without `--dry-run`; the only other `run` arm (`--steward`) does not use `launch`. The one place that spawns `run --launch` is `orchestrate.rs:1345` (used by `run` without `--launch`, by `--step` and by `orchestrate`), and it sets the variable to its own pid. The value must parse as `u32` and equal `parent_id()`; `1`, `not-a-number` and absence are refused (test). The only other agent spawn is `launch_session`, which calls `env_remove`; the steward is spawned as `run --steward` without the variable, and its agent goes through the same `env_remove`. Another way to reach it by hand: `MINIFACTORY_LAUNCHED_BY=$$ minifactory run X --launch coder` from a shell passes; this is the accepted risk of the mission (stops a mistake, not a forger), and the role check of `run` still applies to an agent. No other path reaches `run::run` with a role from the command line. Not blocking.

**`committed_content_hash`.** `hashed(paths, committed)` is shared with `content_hash`, so the walk, the symlink and `.git` refusals and the empty-folder refusal are the same code. Attacks from a scratch crate depending on `minifactory-store` by path, with real git repositories and a linked worktree: unborn HEAD refused ("not committed"); committed tree accepted and equal to `content_hash`; nested untracked file refused naming it; staged-only file refused; committed then modified refused ("differs from its commit at HEAD"); untracked symlink refused, committed symlink accepted; a `.gitignore`d file refused; a clean linked worktree accepted, and a modified file in it refused; an absolute path accepted. A mode-only change (exec bit) is accepted: the hash does not cover modes, so nothing is lost. One failing input: `core.autocrlf=true` with a committed file whose working copy has CRLF is refused forever ("differs from its commit at HEAD"), because the hash is of raw working bytes (note 1). Not blocking: an agent writes LF files, and the mission states the equality literally.

**Stand-in agent `git commit --allow-empty`.** It does not hide a test that stopped committing. `tests-written` itself is the guard: if the files were not committed, the stand-in's `mf milestone tests-written` exits 81 and the orchestrate tests fail. `--allow-empty` only matters in the arms where `tests/a.rs` was already committed by an earlier arm (`rest`, and the second milestone of `all`). The `commit_tests` helper does the same in `common.rs`. The refusal is itself proved in `coder.rs` (untracked, staged-only, committed then modified, second untracked file, empty directory, then committed accepted). Not a finding.

**`minifactory()` and `Setup::config_env` set the variable for every test.** Tests of the refusal do not rely on it: `a_hand_launch_is_refused_and_writes_nothing` removes it (`run_vars` with `None`), sets `1` and a non-number, for both roles and both dry-run values, and again removes it with `.env_remove(LAUNCHED_BY)` outside a repository; each asserts exit 3, one line naming `--step`, empty stdout, no agent run and `state_of` unchanged. The value in `minifactory()` is the test process's pid, which is the binary's parent, so it is accepted exactly as a real parent would be. The mutations above show the positive side.

**`already-merged` wording repeated in `orchestrate.rs`.** The three strings equal those of `merge.rs::already_merged`; the JSON keys differ as the mission asks. `src/merge.rs` is not in `touches`, so the coder could not reuse the function; the mission's "reuse its wording" and its `touches` disagree. A shared function would be one change in both files (note 2). Not blocking.

## Checklist

| Line | Covered by |
|---|---|
| `run` no id names `<MIS-ID>`; `nonsense` and `MIS-9` exit 2; `MIS-0042` exits 1; `list sessions --mission` | `exit_codes::a_missing_argument_names_itself`, `a_malformed_identifier_exits_2_and_a_missing_one_exits_1` |
| Existing tests exit 2 / 1 | changed tests in `read`, `diff`, `create`, `initiatives`, `questions`, run on old code: they fail there, pass at the head |
| Dry run of a merged mission | `run::a_dry_run_of_a_merged_mission_says_already_merged` (plain, JSON, before the merge unchanged, `state_of` unchanged) |
| Docs rows | `git diff 9d400e4 HEAD -- docs/getting-started.md`: both rows hold the required text |
| `tests-written` refusals and accepted case | `coder::tests_written_refuses_files_that_are_not_committed_and_writes_nothing`, `implementation_done_still_hashes_files_that_are_not_committed` |
| Instructions, version 2.2.1, changelog heading | `instructions::tests::the_coder_commits_the_tests_before_it_declares_them` and the version test; diff of `VERSION`, `CHANGELOG.md`, `coder.md` |
| Hand launch refused, `run` and `orchestrate` launch, agent has no variable | `run::a_hand_launch_is_refused_and_writes_nothing`, `run_launches_each_phase_and_the_agent_holds_no_launch_variable`, the `orchestrate::*` tests (mutation-checked) |
| Hints | `run/tests.rs` lane tests, `run::a_lane_flag_that_differs...`; `git grep -e --launch` in `src/run.rs` lists only doc comments |
| Notes | four `fixed` with dispositions naming MIS-0114; NB-0195 says its last point was settled; NB-0186 untouched |
| Preserved behaviour, touches | every changed assertion is a named behaviour of the mission; `git diff --name-only` lists only `touches` files (including `tests/cli/notes.rs`, widened by the human in ca5633b) and the mission folder |
| fmt, clippy, tests | `notes/checks.md` (0b3822d) and the reruns above |
| Report maps lines to proof | `report.md` |

## Process checks

Tests came before code in each milestone (b816698/6a34bee, 73d7574/6276e56, bc992b3/1b52af1, 4ef0005/2ef7f72); each tests commit changes tests only, apart from the `instructions.rs` version test in bc992b3. No dependency added. Changed existing tests: only expected exit codes (1 to 2 for malformed identifiers, one in `notes.rs`), hints, the version assertion, and setup (commit before `tests-written`, the variable); no assertion weakened. The code rules hold in the diff: no unwrap, panic or unchecked index outside tests; `#[cfg(not(unix))]` arm explicit. Processes: none left running; the scratch worktree, target dirs and crate were removed.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0114 review 1, finding 1"
file = "crates/minifactory-store/src/hash.rs"
commit = "ca5633b"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`Store::committed_content_hash` compares the git blob of the raw working file with the blob at `HEAD`. With `core.autocrlf=true`, a committed file whose working copy has CRLF endings has an LF blob at `HEAD`, so `milestone tests-written` refuses it ("differs from its commit at HEAD") whatever the coder does. Reproduced from a scratch crate. A coder writes LF files, so only checked-out CRLF files meet it.

A later mission would hash the filtered content, or compare through `git diff --quiet` on the path; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0114 review 1, finding 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "ca5633b"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The `already-merged` plain and human lines are written twice, in `merge.rs::already_merged` and in `orchestrate.rs::dry_run_of`, because `merge.rs` was outside the mission's `touches`; the JSON keys differ on purpose. A change of the wording in one place leaves the other.

A later mission would expose the lines from `merge.rs` and use them in both; a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0114 review 1, finding 3"
file = "crates/minifactory-cli/src/run.rs"
commit = "ca5633b"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "accepted (by the mission, Accepted risks: the check stops a mistake, not a forger)"
+++

`MINIFACTORY_LAUNCHED_BY=$$ minifactory run MIS-0001 --launch coder` from a shell passes `require_launcher`, since `$$` is the binary's parent. The variable is a mistake guard; the role and turn checks of `run` still apply.

Nothing planned; a signed token would be a new decision.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0114 review 1, finding 4"
file = "work/missions/MIS-0114-the-command-line-says-what-it-means/mission.md"
commit = "ca5633b"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The mission asks to reuse the wording of `merge.rs` and to touch `tests/cli/merge.rs`, but leaves `src/merge.rs` and `tests/cli/notes.rs` out of `touches`; the coder needed `notes.rs` for one exit code (widened by the human in ca5633b) and could not reuse `merge.rs`. The list of tests made false also missed five files, all the same behaviour.

A mission author checks `touches` against the reuse it asks for and greps the tests of a changed exit code in every file.
```

## Notebook upkeep

NB-0184, NB-0191, NB-0195 and NB-0199 are `fixed` by this mission in `ca5633b`'s tree, as the report says; no other open note on a touched file was examined beyond these.
