# Review of MIS-0058

**Reviewed head:** 21241b9 (base 51038fe). Lane: full. Difficulty: medium.

**Verdict: valid.**

Blocking findings: none. Chores: none.

On the coder's question: five signal/hangup tests failing in one loaded workspace run is not caused by this change as far as I can show, and I could not reproduce it. See "Flakiness".

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`, one run, 4 cores, 250 s: CLI unit 331 passed; CLI binary 481 passed, 1 ignored; model 278; store 276; doc 1 and 2. No failure.
- New tests against the old code (worktree outside the repository, own `CARGO_TARGET_DIR`, at tests commit 54f2aee, which compiled alone):
  - Fail: `run::a_role_is_accepted_only_on_its_turn`, `run::a_coder_resumes_a_running_mission_at_round_zero_and_no_one_else`, `orchestrate::running_at_round_zero_launches_the_coder_when_the_run_has_launched_nothing`, and the CLI tests `run::a_coder_whose_milestone_is_started_is_launched_again`, `run::each_role_is_accepted_only_in_the_state_that_fits_it`, `run_questions::a_coder_asking_during_its_milestones_is_refused_then_resumed_with_the_answer`, `orchestrate::a_coder_that_ended_mid_way_is_resumed_by_the_next_run_only`.
  - Pass, as guards should: `run::a_coder_is_refused_on_a_running_mission_past_round_zero`, `orchestrate::running_at_round_zero_stops_after_a_coder_session_that_moved_the_mission`.
- Tests committed before code: 54f2aee, then cdebdc6, then the report 21241b9.

## Checklist

| Line | Covering test |
| --- | --- |
| M1 coder accepted at running round 0; reviewer, fixer, author refused with the coder's command | `run::a_coder_resumes_a_running_mission_at_round_zero_and_no_one_else`, `a_role_is_accepted_only_on_its_turn` |
| M1 coder refused at round 1 or more | `run::a_coder_is_refused_on_a_running_mission_past_round_zero` |
| M1 CLI: stand-in coder starts a milestone, exits, is launched again | `tests/cli/run.rs::a_coder_whose_milestone_is_started_is_launched_again` |
| M2 question during milestones: refused while waiting, resumed with `MINIFACTORY_ANSWERS` | `run_questions::a_coder_asking_during_its_milestones_is_refused_then_resumed_with_the_answer` |
| M3 launch at start of run, stop after a moved session | `orchestrate::running_at_round_zero_launches_the_coder_when_the_run_has_launched_nothing`, `running_at_round_zero_stops_after_a_coder_session_that_moved_the_mission` |
| M3 CLI: run stops, second `orchestrate` resumes and carries on | `orchestrate::a_coder_that_ended_mid_way_is_resumed_by_the_next_run_only` |
| M4 guide paragraph | `docs/getting-started.md`, section 6, read: matches the mission |
| No `_` on `Turn` or `Role` | diff read: `fits` uses `==`, the test uses an exhaustive `match` |
| Old refusal text gone | gone from code, tests, docs; see note 1 |
| fmt, clippy, test | above |
| `report.md` | present |

## Process checks

- Every touched file is inside `touches` (diff stat read). No dependency added.
- The one changed existing test, `each_role_is_accepted_only_in_the_state_that_fits_it`, had its expectation changed (running round 0 now fits the coder); no assertion weakened. In `a_role_is_accepted_only_on_its_turn` only the setup changed.
- Other users of `Turn::Milestones` (`view/model.rs`, `orchestrate/queue.rs`) already treat it as the coder's; unchanged.
- Bypass check (full lane step 4): `fits` is the single gate for `run`; `orchestrate` reaches a launch through `Step::Launch`, which goes through `run`. The question refusal still applies to the resumed coder (tested).

## What I tried to break

- A coder at running round 0 with a waiting question: refused by the existing question check, as the test shows.
- A coder at running round 1 and more: still refused, fixer named.
- `orchestrate` after a moved session in the same run: stops, no loop of launches.
- Nothing broke.

## Flakiness

- The diff touches no signal, hangup or timeout code. `run.rs` changes only `fits`; `orchestrate.rs` only the `Turn::Milestones` arm.
- I ran the 7 signal/hangup/`hup_ends` tests three times on the base 51038fe and three times on the head, with 16 busy loops on 4 cores: 7 of 7 passed every time, 6.5 to 6.8 s, no difference between base and head.
- My full workspace run was green at the head.
- So: not reproduced, and not tied to this change by any evidence. It remains a fact that those tests failed once in the coder's run under a load that tripled the run time. Whether that is old flakiness I cannot say without a failing log; note 2.

## Notebook candidates

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0058 review 1, note 1"
file = "work/missions/MIS-0010-run-an-agent-session/report.md"
commit = "21241b9"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The checklist line "The refusal text 'a coder starts only on a ready mission' no longer exists anywhere" is false read literally: the finished MIS-0010 report (line 39) still quotes it, and so does this mission's own text. It holds for code, tests and docs, which is what the coder reports.

A human decides whether a finished mission's report is rewritten; cheap, one line, but outside this mission's `touches`.
```

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0058 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "21241b9"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Five signal/hangup tests (`a_signal_*` x3, `a_hangup_to_run_under_a_timeout_reaches_the_session`, `view::pty::hup_ends_the_view_with_129`) failed once in a full workspace run under heavy load (320 s against 115 s) and passed alone. Not reproduced here at base or head with 16 busy loops on 4 cores (7 of 7, three runs each). No log of the failure was kept, so the cause is unknown.

If it recurs, keep the failing output; a later mission would look at the waits of those tests. Size unknown.
```

## Notebook upkeep

No open note on a file this mission touched that I know to be fixed or obsolete.
