# Review of MIS-0056

**Reviewed head:** b69870c26b6862be572687e7a8508e6e0f9d937f (base 1cc6bd12c6e3ec1b4c17810398d8cb8cc8f77636). Lane: full. Difficulty: high.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: all pass. CLI unit 321; CLI binary 471 (1 ignored); model 278; store 276; doc 1 and 2.
- `race::` binary tests, five runs in a row: 5 passed each time, 10.37 s, 10.36 s, 10.36 s, 10.37 s, 10.39 s.
- New tests against old code, in a worktree outside the repository with its own `CARGO_TARGET_DIR`, at each tests-only commit (old code plus that milestone's tests):
  - `87b1cf4` (m1): the 4 `sync::a_relative_url_*` store tests fail.
  - `f296863` (m2): `merge::tests::the_push_runs_once_after_the_move`; 11 `merge::` binary tests; both new `orchestrate::` tests; 3 store `merge::` tests (branch push twice, default branch read) fail. The guards pass, as they should: `the_push_does_not_run_*` and `the_default_branch_of_a_remote_whose_head_names_a_missing_branch_is_none`.
  - `8985c21` (m3): both queue unit tests (the `ready`/`running`/`review` guard passes); both `orchestrate_queue::` tests; `a_branch_with_no_commit_of_its_own_is_merged` and `a_branch_is_merged_once_the_base_moved_to_include_it` fail.
  - `9ade671` (m4): `run::a_mission_role_run_from_the_main_tree_warns_once_and_still_launches` and `a_dry_run_from_the_main_tree_keeps_the_warning_and_plans_as_before` fail. The two relative-URL binary tests were written after the store fix (the report says so). I checked them separately: `run_push.rs` and `sync.rs` of `9ade671` copied onto `1cc6bd1` make both fail.
  - `c8632ce` (m5): the 3 `agents::` tests, both `init::` positive tests and both `sync::each_human_gate_*` tests fail. The guards pass: `check_says_nothing_of_the_commit`, `a_repository_with_no_working_tree_gets_no_line_and_null`, `without_an_authority_*`, `drive_clean_*`.
  - Every tests commit compiled alone.

## Demo replay (scratch project outside the repository, debug binary built at the head)

These steps ran in order:
1. `git init --bare -b main authority.git`, then `demo` with one commit and `git remote add origin ../authority.git`. The URL is relative.
2. `init`, `checks.toml` added with `git add -f`, decision propose and accept, `agents`, mission new and `mission ready`.
3. `agent.toml` under an `XDG_CONFIG_HOME` outside the tree, running a shell stand-in agent. The coder declares the milestone steps and commits; the reviewer records `review valid`.
4. `orchestrate MIS-0001`.

What each settled note showed:
- **Pushes, relative URL (NB-0170).**
  - `orchestrate`: stderr empty. The authority got `refs/minifactory/sessions/SES-0001` and `SES-0002` from sessions run in the worktree.
  - `sync` exited 0 from a subdirectory of the main tree and from a mission worktree.
- **Merge pushes (NB-0171).**
  - Base `main`, which is the authority's HEAD: `orchestrate` printed `merged MIS-0001 into main at …`, then `pushed minifactory/MIS-0001 to origin`, then `main not pushed: it is the default branch of origin; git push origin main publishes it`. The authority's `main` stayed at the pre-merge commit, and its `minifactory/MIS-0001` equals the local branch.
  - Base `dev` (MIS-0002, worked by hand): `merge --json` gave `"pushed":["minifactory/MIS-0002","dev"]`, and the authority's `dev` is the merge commit.
  - `orchestrate` carrying MIS-0003 on `dev` printed both `pushed` lines.
- **Queue (NB-0172).** After the merge:
  - `orchestrate` with no argument: `nothing to orchestrate`, rc 0, no `carrying`.
  - `overview`: `queued 0`.
  - `merge MIS-0001` again: `already merged`, rc 0.
- **Merge from a worktree (NB-0174).** `merge MIS-0002` from its worktree: rc 1, `fix: cd <main root>, then minifactory merge MIS-0002`. Run again from the main root, the merge succeeded.
- **Warning for `run` (NB-0173).**
  - `run MIS-0001 coder --dry-run` from the main tree and from `sub/` wrote the line naming the worktree path and `minifactory worktree MIS-0001`.
  - `run MIS-0003 reviewer` launched from the main tree warned, and the agent still ran (its log shows the main tree as its directory).
  - `run MIS-0002 coder` from its worktree wrote nothing on stderr.
  - `orchestrate`'s stderr was empty.
- **Hint lines.**
  - NB-0176, `init`: with `checks.toml` absent or untracked, the `git add -f .minifactory/checks.toml` line appears. Once the file is tracked, `init` prints one line.
  - NB-0175, `agents`: on an uncommitted file it prints the `git add AGENTS.md` line; once committed, JSON has `"committed":true`.
  - NB-0178, human gates: `decision accept`, `decision reject`, `mission ready`, `mission hold`, `mission release` and `drive create` each ended with `not sent to origin: minifactory sync sends it`. `mission ready --json` had `"sent":false`. The authority's refs were unchanged across a `decision accept`.

## Checklist

| Line | Covering test |
| --- | --- |
| Relative URL: push, push_one, sync, fetch from main root, subdirectory, worktree | store `sync::a_relative_url_pushes_from_the_main_root`, `…_from_a_subdirectory`, `…_from_a_mission_worktree`, `a_relative_url_fetches_from_each_place` (fail at `87b1cf4`) |
| Absolute URL, existing `sync.rs` unchanged | `git diff` of `tests/store/sync.rs` adds only; all pass |
| Coder in worktree with relative URL; `sync` from subdirectory | `run_push::a_relative_authority_url_takes_the_session_pushes_of_a_coder_run_in_its_worktree`, `sync::sync_from_a_subdirectory_reads_a_relative_authority_url_against_the_main_root` (fail on `1cc6bd1`) |
| HEAD names the base | `merge::an_authority_whose_head_is_the_base_gets_the_mission_branch_and_not_the_base`, `the_json_of_a_merge_lists_the_branches_the_authority_took` |
| HEAD on `trunk`; HEAD on a missing branch | `merge::a_base_that_is_not_the_default_branch_is_pushed_too`, `the_text_of_a_pushed_base_says_so`, `an_authority_whose_head_names_a_missing_branch_gets_no_base`, `the_text_names_a_default_branch_that_cannot_be_read` |
| Refused or unreachable | `merge::a_mission_branch_the_authority_refuses_is_one_warning_and_the_merge_stands`, `an_authority_that_cannot_be_reached_warns_once_for_each_branch`, `an_authority_that_names_no_remote_warns_and_the_merge_stands` |
| No authority | `merge::without_an_authority_nothing_is_pushed_and_the_json_lists_none`; existing `merge.rs` tests unchanged (diff adds only) |
| Push once after the move, not after an interrupt | `merge::tests::the_push_runs_once_after_the_move`, `the_push_does_not_run_when_an_interrupt_was_seen_after_the_move` |
| `orchestrate` push lines and refused push | `orchestrate::the_push_lines_follow_the_merge_line_and_the_mission_branch_reaches_the_authority`, `a_push_the_authority_refuses_is_a_warning_on_stderr_and_the_mission_is_merged` |
| Store branch push and default-branch read | store `merge::a_branch_push_puts_the_branch_on_the_remote_at_the_local_commit`, `a_branch_that_does_not_move_forward_is_refused_and_left_unchanged`, `the_default_branch_of_a_remote_is_the_branch_its_head_names`, `…_whose_head_names_a_missing_branch_is_none` |
| `merge` in the worktree names the main root | `merge::a_merge_run_in_the_mission_worktree_names_the_main_root_as_its_fix` |
| Store merged query | store `merge::a_mission_with_no_branch_is_not_merged`, `a_branch_with_a_commit_the_base_lacks_is_not_merged`, `a_branch_with_no_commit_of_its_own_is_merged`, `a_branch_is_merged_once_the_base_moved_to_include_it`, `on_a_detached_head_or_a_mission_branch_there_is_no_base_and_nothing_is_merged` |
| `queue::build` | `queue::tests::a_done_mission_whose_branch_is_merged_is_left_out`, `a_done_mission_whose_branch_is_not_merged_is_kept`, `a_ready_running_or_review_mission_is_kept_whatever_its_merged_flag_says` |
| `orchestrate` and `overview` after two merges; done with own commit | `orchestrate_queue::two_merged_missions_are_not_carried_again_and_overview_counts_none_queued`, `a_done_mission_whose_branch_has_a_commit_the_base_lacks_is_queued_and_merged`, `overview::a_done_mission_merged_into_the_base_is_not_queued_and_one_with_work_of_its_own_is` |
| `run` warning from the main tree, launch and dry run | `run::a_mission_role_run_from_the_main_tree_warns_once_and_still_launches`, `a_dry_run_from_the_main_tree_keeps_the_warning_and_plans_as_before` |
| No warning from the worktree, a subdirectory, or for `author`; `orchestrate` stderr empty | `run::the_coder_run_from_its_worktree_or_a_subdirectory_of_it_is_not_warned`, `the_author_run_from_the_main_tree_is_not_warned`; the existing `orchestrate` empty-stderr test passes unchanged |
| Changed existing `run` tests only drop the line | `git diff`: `Setup::run_with` wraps the old body (renamed `run_raw`) in `without_worktree_warning`; `run.rs::the_session_inherits_stdin_stdout_and_stderr` and `run_sessions.rs::run_records_heartbeats_…` filter stderr through the same helper before the same `assert_eq!`. Nothing else changed in them |
| `agents` | `agents::an_agents_file_that_is_not_committed_says_so_and_the_json_says_false`, `an_agents_file_that_differs_from_the_committed_one_says_so`, `a_committed_agents_file_adds_no_line_and_the_json_says_true`, `check_says_nothing_of_the_commit` |
| `init` | `init::an_untracked_checks_file_is_named_with_the_command_that_tracks_it`, `a_tracked_checks_file_adds_no_line_and_the_json_says_true` |
| Human gates | `sync::each_human_gate_with_an_authority_ends_by_saying_it_sent_nothing`, `each_human_gate_with_an_authority_has_sent_false_in_json`, `without_an_authority_a_human_gate_prints_what_it_printed_before`, `drive_clean_with_an_authority_prints_no_such_line` |
| fmt, clippy, tests, code rules | run above. The source diff has no unwrap, panic or `let _ =`. `outside_worktree_line` matches `Role` exhaustively. The one `matches!(err, StoreError::MergeOntoMissionBranch { .. })` tests one variant, and every other variant gets today's `Failure::store` |
| Report maps lines to proofs | present, grouped by milestone, with test names and the final counts |

## What I tried to break

- **A remote operation still reading a relative URL against the process directory** (focus 1).
  - Every remote operation goes through `git_in(None, …)`, which now runs in `main_root()` for a store with a working tree. `git_output_in` (with `-C`) is used only for local work in the merge worktree, for `status` and for `var`. No other `Command::new("git")` exists in the store.
  - In the replay, `sync` from `sub/` and from a mission worktree, session pushes from the worktree, and the merge's branch pushes all worked with `../authority.git`.
  - Side effect checked: `git_in` keeps `--git-dir` while it changes the working directory. Opened in a mission worktree, git would take the main root as that worktree's working tree. The `git_in` commands are `config`, `fetch`, `for-each-ref`, `ls-remote`, `push`, `rev-list`, `rev-parse`, `update-ref`, `cat-file`, `ls-files` (index only) and `worktree` with absolute paths. None reads the working tree. No failure.
- **The base pushed when it is the default branch, or when that cannot be read** (focus 2).
  - Replay with HEAD on `main`: not pushed, and the authority's `main` was unchanged.
  - `Ok(None)` leads to a line and `Err` to a warning; neither pushes.
  - No failure.
- **A push failure turning the merge into a failure** (focus 3). `push` returns `Pushes`, not a `Result`. The tests refuse, make unreachable, and use a non-remote authority, and each exits 0 merged. No failure.
- **A `ready`/`running`/`review` mission dropped as merged** (focus 4). `merged` is computed only when `state == Done` (`orchestrate.rs`), and `build` filters on both. MIS-0004 (ready, fresh) stayed queued in the replay. No failure.
- **`run` warning shown under `orchestrate`, or missing on `--dry-run`** (focus 5). The replay's `orchestrate` stderr was empty, and the dry run warned. `Path::starts_with` compares components, so a sibling `MIS-00010` would not match `MIS-0001`. No failure.
- **Variants found, all notes** (see below):
  - The queue follows the checked-out branch.
  - An unborn current branch makes `overview` and `orchestrate` fail.

## Process checks

- **Tests before code.** Each milestone has a tests commit before its code commit: `87b1cf4` before `9a7e480`, `f296863` before `46707f9`, `8985c21` before `4c01307`, `9ade671` before `0b30f8c`, `c8632ce` before `e68bee7`. Two exceptions:
  - `tests/cli/overview.rs` arrived in the m3 code commit.
  - The m4 relative-URL tests were written after the m1 fix. The report says so, and I proved them against `1cc6bd1`.
- **An intermediate commit leaves tests failing.** At `9ade671`, which holds the m3 code, 48 CLI unit tests of `view` and `overview` fail: `branch_merged` read HEAD before the branch, on a repository with no commit. The fix is in the m4 code commit `0b30f8c`, under an m4 message. Every commit compiles. The head is green. This is a note.
- **Touches.** Every changed file is inside `touches`, plus `report.md`. `flow.rs`, `race.rs` and `questions.rs` are untouched. No dependency was added.
- **Changed existing tests.**
  - `agents.rs`: one count 1 becomes 2, plus an equality on the new line.
  - `init.rs`: two counts 1 become 2, as milestone 5 allows.
  - `run.rs` and `run_sessions.rs`: only the helper filter, as milestone 4 allows.
  - `common.rs::assert_one_line`: it now skips the three note shapes (gate, `init`, `agents`). The Amendment allows it for the gate line, and the other two are the same kind. No assertion was weakened beyond those exact lines.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0056 review 1, finding 1"
file = "crates/minifactory-store/src/merge.rs"
commit = "b69870c"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

"Merged" is read against the branch checked out now, as `merge`'s own rule is. A `done` mission merged into `dev` comes back as queued when the human checks out `main`, and `orchestrate` with no argument would merge it into `main`. Replay: MIS-0002 and MIS-0003 merged into `dev`. `overview` on `main` gives `queued 2`; on `dev` it gives `queued 0`. Before MIS-0056 every `done` mission was carried, so this is not a regression. It is the mission's rule, which records no base per mission.

A later mission would record the base a mission merged into (in the Merged event, or by reading every local branch). Small to medium; it needs a decision on what "the base" of a mission is.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0056 review 1, finding 2"
file = "crates/minifactory-store/src/merge.rs"
commit = "b69870c"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`branch_merged` runs `git rev-parse --symbolic-full-name HEAD`, which fails on an unborn branch (after `git checkout --orphan x`) once a mission branch exists. `queue_of` turns that into an error. `overview` then shows the project as `unreadable: … ambiguous argument 'HEAD'`, and `orchestrate` exits 1 with the same cause. Before MIS-0056 both worked. Replay: `git checkout --orphan scratch`, then `minifactory overview` and `minifactory orchestrate`. This is not blocking: the mission's line names detached HEAD and mission branches, not an unborn branch. The cheap fix is `git symbolic-ref -q HEAD` (or treating a failed read as no base), which gives false.

A later mission (or a fixer, if the human wants it now) makes an unborn current branch read as "no base". It is one function and one store test.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0056 review 1, finding 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "4c01307"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

MIS-0056's m3 code commit `4c01307` left 48 CLI unit tests of `view` and `overview` failing (`cargo test` at `9ade671`). The fix rode in the m4 code commit `0b30f8c`, under an m4 message. Bisecting across that range lands on a red commit for an unrelated cause. Its binary test `tests/cli/overview.rs` came in the code commit, not before it.

Process only: the coder skill could say to run the whole workspace before each code commit. Nothing to fix in the code.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0056 review 1, finding 4"
file = "crates/minifactory-cli/src/view.rs"
commit = "1cc6bd1"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`view::tests::here_restores_the_directory_after_a_panic_in_its_closure` failed in two of my old-code runs (at `87b1cf4`, which has the base's code, and at `8985c21`) under a full parallel `cargo test --workspace`. It passed in the other runs and at the head. It changes the process directory, so it likely races another unit test that reads it. This is pre-existing.

A later mission would serialise the tests that change the process directory. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0056 review 1, finding 5"
file = "crates/minifactory-cli/tests/cli/init.rs"
commit = "b69870c"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`init::a_repository_with_no_working_tree_gets_no_line_and_null` checks `json["checks_tracked"].is_null()`. That holds for an absent key too, so it passes on old code and does not prove that the key is written as `null`. Also, the coder's report candidate, "`orchestrate` now writes the merge's warnings on stderr", is what milestone 2 asks. It is not a new behaviour to note.

Tighten with `json.get("checks_tracked") == Some(&Value::Null)`. One line.
```

## Notebook upkeep

- NB-0170: `fixed` by `9a7e480`. Its binary tests are in `9ade671`.
- NB-0171: `fixed` by `46707f9`.
- NB-0172: `fixed` by `4c01307`, with `0b30f8c` for a repository with no commit.
- NB-0173: `fixed` by `0b30f8c`.
- NB-0174: `fixed` by `46707f9`.
- NB-0175, NB-0176, NB-0178: `fixed` by `e68bee7`.
- NB-0095, NB-0152, NB-0153: these files were touched, but the behaviour they note was not changed. They stay `open`.
