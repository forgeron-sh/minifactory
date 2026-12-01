# MIS-0067 review

Reviewed head: 67cf05a (base a62fbe6). Lane `full`. Judged against DEC-0045 (accepted), with ruling R1 of the coder (fix rounds 1 and 2 are launched as `fixer` and resume the coder's session; round 3 fresh) taken as the supervisor accepted it, from FLOW.md.

**Verdict: valid.** No blocking finding. No chores.

## Commands (at 67cf05a)

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`, run by me at the head (after the import-only change): CLI unit 423, CLI integration 625 (1 ignored, as before), model 304, store 0 and 294, others 0, 1, 2, doc tests; 0 failed, exit 0.
- `run_resume` run 5 times in a row: 10 passed each time, 0.71 s, 0.80 s, 0.82 s, 0.76 s, 0.80 s.

## Checklist and milestones

| Line | Test |
| --- | --- |
| M1 session gains its agent session id and the one it resumed; old sessions read back without | model `session::tests::agent_session::*` (round trip, stored text without the fields, non-UUID refused, v4 bits) |
| M1 `{agent_session}` in `command`, `resume`, `prompt`; placeholder lists | `the_agent_session_is_a_placeholder_of_the_command_and_the_prompt`, `..._of_resume`, `the_list_of_placeholders_names_the_agent_session` |
| M2 `resume` absent, valid, invalid, same errors naming the key | `a_config_has_no_resume_unless_it_says_so`, `a_config_reads_resume_as_a_list_like_the_command`, `a_resume_that_is_not_a_command_names_the_key`, `the_unknown_key_message_lists_resume`, `an_unknown_placeholder_in_resume_is_found_when_it_is_used`. `command` and `resume` go through one function, `program_list`. |
| M3 each condition false alone gives fresh | `no_resume_when_the_configuration_has_none` (resume), `no_resume_for_a_role_that_is_not_the_coder_called_back` (author, reviewer, human, fixer at round 0, fixer at round 3, coder at round 1 without merge), `no_resume_when_the_mission_is_not_where_a_coder_is_called_back` (every other state incl. Ready), `no_resume_without_an_earlier_coder_session`, `no_resume_when_the_last_coder_session_has_no_id`, `no_resume_when_the_last_coder_session_ran_on_another_host`; the positive side `resume_holds_when_every_condition_does` (milestones, merge round at rounds 0 and 1, fixer rounds 1 and 2) |
| M4 resume that works, fails then fresh, other host | `run_resume::a_coder_with_milestones_under_way_resumes_its_earlier_session`, `the_fixer_of_round_one_resumes_the_coders_session`, `a_resume_that_fails_without_moving_the_mission_is_followed_by_one_fresh_launch` (log line checked through `minifactory logs`), `the_fresh_launch_after_a_failed_resume_is_the_last_and_gives_its_status`, `a_resume_that_moved_the_mission_before_failing_is_not_followed_by_a_fresh_launch`, `a_mission_continued_on_another_host_starts_fresh` |
| M5 guide | `docs/getting-started.md`: `--session-id {agent_session}` in `command`, `resume` with `--resume {agent_session}`, placeholder row, "Resuming the coder" section saying sessions are local to the machine (read) |
| Without `resume` nothing changes; existing run tests unmodified | `git diff a62fbe6 HEAD` on every test file: 0 removed lines; `tests/cli/run*.rs` other than the new file untouched. Plus `without_resume_a_coder_called_back_starts_fresh`. |
| No large output on the runner's streams | new integration tests use `run_with` (captured) and `MINIFACTORY_QUIET_AGENT`; the fake agent writes only to its own file. The full run's output has one stray line, `warning: cannot write the session log .../s.log`, from `logs/tests.rs`, which this mission did not touch (pre-existing). |
| fmt, clippy, tests | above |
| `report.md` citing NB-0211 | present |

## Points the supervisor asked me to judge

1. **R1 (fixer at rounds 1 and 2 resumes the coder).** Done consistently. `resumable()` resumes for (Milestones, coder), (coder's turn with `merge_fix` set, coder), and (fixer's turn, fixer) with `round < MAX_FIX_ROUNDS` (= 3, so rounds 1 and 2). The "last coder session" counts only role `coder` sessions, so a fixer session never becomes the one resumed. `orchestrate` goes through the same `run::run`, so it behaves the same. My replay (below) confirms round 1, round 2 and round 3.
2. **`getrandom` in `minifactory-cli/Cargo.toml` and `Cargo.lock` (outside touches).** Licence of getrandom 0.4.3: `MIT OR Apache-2.0` (cargo metadata). The reason holds: `cargo tree -e normal -i getrandom@0.4.3` shows it already in the normal build through `gix-utils` (gix, via minifactory-store), so no new crate is built or shipped; the lock diff is one line. The comment's stated path is slightly wrong: `tempfile` is a dev-dependency only; the normal-build path is gix. Not blocking (note 1).
3. **The test literal.** `a_config_reads_the_command_and_the_prompt` gains `resume: None` in its expected `AgentConfig`: setup forced by the new field, and it asserts more, not less. The other existing `plan` tests go through a local helper that calls `super::plan` with a fresh launch; no assertion changed.
4. **Full test run after the import change.** Run by me at the head: green (above).

## What I tried to break

- **Replay, fix rounds 1 to 3 with a failed resume at round 1** (a scratch integration test with a fake agent that records role and arguments; removed afterwards, not committed):
  ```
  coder --session-id bd223588-…   (SES-0001)
  fixer --resume     bd223588-…   (SES-0002, exit 3, log: "resume of bd223588-… failed, launching fresh")
  fixer --session-id 3c92c6c5-…   (SES-0003, the one fresh launch)
  fixer --resume     bd223588-…   (SES-0004, round 2: the coder's id, not the fallback's)
  fixer --session-id 6ab00306-…   (SES-0005, round 3: fresh)
  ```
  SES-0002 and SES-0004 record `agent_session` = `resumed` = the coder's id; the fresh ones record their own id and no `resumed`. Holds.
- **Fallback only once:** a fresh launch that fails is not relaunched (`a_fresh_launch_that_fails_is_not_launched_again`); the fallback's own failure ends `run` with its status (exit 4 test). `resume_failed` is set only for a `Launching::Resume`. Holds.
- **Resume that moved the mission then failed:** no second launch, `run` exits 3. Holds.
- **Board unreadable after a failed resume:** counts as moved, no second launch (read; safe side).
- **Vendor-specific code:** `git diff` over `crates/` for claude/anthropic/codex/gemini: none. `--resume` and `--session-id` appear only in test fixtures, as arguments of a generic `agent` program or the shell fake. Holds.
- **A `resume` program chosen by mission data:** the program is copied as is, only arguments are rendered, as for `command`. Holds.

## Process checks (full lane)

- Tests before code: each milestone has a tests commit before its code commit (07526b8, 648dfa8, 8828780, 138e9d6, b52f953).
- Each tests commit compiles alone (`cargo test --workspace --no-run` in a separate worktree and build directory: all five build).
- New tests at their tests commit, against the stubs: model 5 fail; placeholders 3 fail; `resume` config 5 fail; `resumable` 3 fail (the `no_resume_*` pass on the stub, which returns none; each is paired with a positive test that fails); `run_resume` 7 of 10 fail (the 3 that pass are the ones the report names: without resume, fresh failure not relaunched, other host).
- Files outside touches: `crates/minifactory-cli/Cargo.toml`, `Cargo.lock` (point 2 above). The mission's notes and report are its own folder.
- No `unwrap`, panic or `let _ =` added outside tests; `matches!` on `Ending` and on `(Turn, Role)` give the safe answer (no fallback, fresh) to every other variant, with a comment.

## Notebook candidates

1. kind `process`, file `crates/minifactory-cli/Cargo.toml`, commit 67cf05a, actor normal use, evidence reproduced: `getrandom` added as a direct dependency outside the mission's touches. Licence MIT OR Apache-2.0, already in the normal build through gix-utils, so no new crate. The comment says "through tempfile", which is a dev-dependency only; cheap fix: say "through gix". Disposition suggested: accepted (supervisor), with the comment fixed in a later chore. A mission that needs randomness should list the crate's Cargo.toml in touches.
2. kind `design`, DEC-0045, actor normal use, evidence read only: the decision says rounds 1 and 2 resume "the coder"; the code launches them as role `fixer` and resumes the coder's id (R1). The behaviour matches FLOW.md. Proposed: the human amends DEC-0045's wording to "the fixer of rounds 1 and 2 resumes the coder's session", so the decision and the code say the same.
3. kind `question`, file `crates/minifactory-cli/tests/cli/run_resume.rs`, evidence read only: the merge round is covered only by the unit tests of `resumable()`, not end to end. Cheap: one integration test with `merge_fix` set.
4. kind `design`, file `crates/minifactory-cli/src/run.rs`, evidence read: after a failed resume the fresh launch gets its own `--timeout`, so one `run` can last up to twice the timeout. Consistent with the guide ("a session is stopped after that many seconds"); the human may prefer one deadline for the whole `run`.
5. kind `design` (from the report), `run.rs`: the fresh launch after a failed resume receives the same `MINIFACTORY_ANSWERS` as the resume. Harmless, since the failed resume moved nothing.
6. kind `design` (from the report, confirmed by my replay), `run.rs`: after a round-1 fallback, round 2 resumes the original coder id, not the fallback fixer's (R2). Defensible; noted so a later reader knows it is deliberate.
7. kind `trap`, file `crates/minifactory-cli/src/logs/tests.rs` (pre-existing, not this mission): a full `cargo test --workspace` prints one `warning: cannot write the session log .../s.log: File exists` line to the runner's stderr. Small; cheap to silence.

## Notebook upkeep

- NB-0211 (a coder is never resumed): propose `fixed` by this mission (6b99f5b, 0e1aa74).
