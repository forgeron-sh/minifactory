# Review of MIS-0032

**Reviewed head:** `35f8734` (branch `claude/mis-0032-orchestrate`). Lane: full. First review.

**Verdict: not valid.** Two blocking findings. Fix brief: `fix-brief-1.md`. No chores.

## Blocking findings

**1. An interrupt that arrives while no session runs is swallowed, and the orchestrator launches the next session and merges.**
- Blocks because: DEC-0021 (listed as decided): "Stopping the orchestrator (interrupt) stops the running session the way `run` does and leaves the queue as it was." The mission's Review focus: "An interrupt (Ctrl-C) that stops the session but lets the orchestrator launch the next one". Here the interrupt is lost entirely and the run goes on to `merged`, exit 0.
- Cause: `session::spawn_and_wait` registers INT, TERM and HUP with `signal_hook::flag::register` and unregisters them on return. signal-hook-registry 1.4.8 documents that `unregister` "does *not* currently return the default/previous signal handler": the process "will effectively ignore" the signal from then on. After the first session, `orchestrate` ignores INT, TERM and HUP whenever it is not inside `spawn_and_wait` (reading the store, `worktree::run`, before the next spawn, the merge). A signal caught by `spawn_and_wait` in the last poll before `run` exits is also lost (NB-0100), so the window starts as soon as the agent has ended.
- Evidence (scratch worktree at `35f8734`, own build directory): a test in `tests/cli/orchestrate.rs` spawns `orchestrate` in its own process group, as a terminal's foreground job; the coder agent does its milestones, exits 0, and leaves a helper that sends INT to that group after a delay. Over delays 0 to 150 ms in 10 ms steps:
  ```
  delay 0.020: code Some(0) launched ["coder", "reviewer"] state Done :: coder SES-0001 exited 0 | reviewer SES-0002 exited 0 | merged MIS-0001 into master at b6ee564...
  delay 0.030: code Some(0) launched ["coder", "reviewer"] state Done :: ... | merged MIS-0001 ...
  delay 0.040: code Some(0) launched ["coder", "reviewer"] state Done :: ... | merged MIS-0001 ...
  delay 0.090, 0.110, 0.140: code Some(0) ... merged (the interrupt landed between the reviewer and the merge)
  ```
  `/bin/kill` returned 0 each time. The other delays stopped as expected (interrupted, or the reviewer killed).
- Actor: the human presses Ctrl-C at the terminal as a session ends, or between the last session and the merge. Normal use; the window is tens of milliseconds per step and recurs at every step.
- In scope: the orchestrator's behaviour is new in this mission. The fix fits in `orchestrate.rs`: it can hold its own flags for the whole run (signal-hook is already a dependency of the crate) and check them before each launch and before the merge, without touching `session.rs`.

**2. A stop can print an empty next command.**
- Blocks because: milestone 2: "It prints one line per step: ... or the stop with its reason and next command." Review focus: "A stop that does not say what the human must do next". `stop_of` takes `next` from the failure's `fix` and falls back to an empty string.
- Evidence (same runs as finding 1, delays 0.120, 0.130, 0.150: the interrupt killed `git` inside the merge):
  ```
  stopped: git worktree refused: Preparing worktree (detached HEAD 15ed454); next:  |
  ```
- Actor: any merge refused or failed with a store or git error that carries no fix (an interrupted `git`, a locked ref, a full disk), through `orchestrate` on a `done` mission.
- In scope: `stop_of` in `orchestrate.rs`.

## Commands at `35f8734`

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 136, cli end to end 323 passed and 1 ignored, model 237, store 185, others 0, 1 and 2; 0 failed.
- `cargo test -p minifactory-cli --test cli orchestrate`, five runs in a row: 15 passed each time, 4.66 s, 4.87 s, 4.82 s, 4.80 s, 4.86 s.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Rule: coder, reviewer, fixer, merge, stops on problem, abandoned, draft, running at round 0 | unit `each_agent_turn_launches_its_role`, `a_fix_round_launches_the_fixer_at_every_round`, `a_done_mission_merges`, `an_abandoned_mission_stops`, `a_problem_mission_stops_for_a_human`, `a_draft_stops_for_its_validation`, `running_at_round_zero_stops_for_the_board` | covered; fail on the stubs of `80cefb7` |
| Unmoved state stops, coder, reviewer, fixer | unit `an_unmoved_mission_stops_for_each_agent_role`, `a_mission_that_does_not_move_is_launched_once` | covered |
| Ready to merged, base advanced, exit 0 | e2e `a_ready_mission_is_carried_to_its_merge` | covered |
| Not valid, fixer, review, merge | e2e `a_not_valid_review_leads_to_a_fixer_then_a_second_review` | covered |
| Three not-valid reviews: `problem`, "a human decides" | e2e `a_reviewer_that_refuses_every_round_ends_in_problem` | covered (four refusals, see point 1 below) |
| Coder unmoved; coder asks | e2e `a_coder_that_does_nothing_stops_the_run`, `a_coder_that_asks_stops_the_run_naming_the_question` | covered |
| INT during a session | e2e `an_interrupt_stops_the_session_and_the_run`, `an_agent_ended_by_an_interrupt_stops_the_run_even_if_run_missed_it` | covered during a session; between sessions false (finding 1) |
| Failing check at the merge | e2e `a_failing_check_stops_the_merge_and_leaves_the_base` | covered |
| Worktree, one at a time | e2e `every_session_runs_in_the_worktree_one_at_a_time` | covered |
| At most 8 sessions | unit `the_loop_launches_at_most_eight_sessions`, `a_merge_after_the_eighth_session_is_not_a_ninth_session` | covered |
| Refused: draft, missing mission, agent role | e2e `a_draft_is_a_stop_before_any_session`, `a_mission_that_does_not_exist_is_refused`, `an_agent_role_is_refused` | covered |
| Preserved behaviour | existing suites; `git diff 24023a0 35f8734` changes no existing test | pass |
| fmt, clippy, tests; e2e five times | above | pass |
| Report maps lines to tests | `report.md` | present |

## The coder's two points

1. **The bound of 8 is exact.** `MAX_FIX_ROUNDS` is 3 and a not-valid verdict at round 3 sends the mission to `problem`: coder, four reviews, three fixers. The ninth read sees `problem`, `turn` gives `Human`, and `next_step` stops with "a human decides" before the bound is tested (the bound is checked only on `Step::Launch`). Shown by e2e `a_reviewer_that_refuses_every_round_ends_in_problem` (eight launches, stop "a human decides", base unchanged) and unit `the_loop_stops_at_a_problem_after_the_eight_sessions_of_the_rounds`. The longest legitimate flow reaches `problem`, not "more than 8 sessions". The author's note ("one more is room") is wrong, but the checklist line holds. Valid as built.
2. **Exit codes 129, 130 and 143 as an interrupt.** Reasonable and in the safe direction: a false positive is a stop. Confirmed it works: at delays 0.060 and 0.070 the reviewer ended `exited 130` and the run stopped "interrupted". It does not cover finding 1: there the agent exits 0 and the interrupt arrives after it.

## What I tried to break

- Ctrl-C (INT to the process group) at every 10 ms from the coder's end over 150 ms: finding 1 and 2.
- Ctrl-C during a session: stops, as the e2e test shows; also seen at delays 0.060 to 0.080 in the sweep.
- At delay 0.050 the INT killed the reviewer's `run` before it recorded a session: the stop says "minifactory run launched no reviewer session (exit code 130)", not "interrupted" (the flag was lost the same way). A stop, so not blocking; note 3.
- Merge on any state but `done`: `Step::Merge` only from `Turn::Closed` on `Done`; unit `merge_is_called_only_for_a_done_mission` passes on the stubs by construction, as the report says, but the rule tests cover the positive side. No bypass in `drive` or `Ports`.
- Endless loop: each pass ends the run or launches, launches are counted before the call. No path found.

## Process checks

- Tests before code: `80cefb7` (unit, stubs) before `ba6525a`; `2fddacf` and `86e90df` (e2e) before `cbfc9e0`. At `80cefb7`, 18 of 19 unit tests fail; at `86e90df`, 15 of 15 e2e tests fail ("unrecognized subcommand"), run in a separate worktree and build directory.
- `86e90df` changed only setup in the new e2e file (the fake agent's INT trap, `assert_stop` reading the last stderr line); no assertion weakened, no existing test changed.
- Touched files: inside `touches`, plus the mission folder's `notes/milestones/*` and `report.md`. No dependency added.
- Code rules: no unwrap or panic outside tests; `.ok()` on the stdout write is commented; exhaustive matches on project enums.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "35f8734"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`spawn_and_wait` unregisters its signal-hook actions on return, and signal-hook does not restore the default action: every caller that calls it once ignores INT, TERM and HUP for the rest of its life. `run` exits right after, so it hardly matters there; `orchestrate` lives on and swallowed a Ctrl-C (review 1, finding 1). Any future long-lived caller (the queue) inherits the trap.

A later mission could restore the previous disposition (`signal_hook::low_level::emulate_default_handler` or a sigaction save and restore) in `session.rs`. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 1, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "35f8734"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

A refused worktree add (`worktree::run(...)?` in `Live::launch`) and a store that cannot be read end `orchestrate` with the command's error, not with a `stopped:` line and the `--json` value with `stop`. The error carries its own fix when it has one. Milestone 2 lists the stops; this one is not among them.

Turn these errors into stops with a next command, as the merge's are. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "35f8734"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

An interrupt that kills `minifactory run` before it records a session stops `orchestrate` with "minifactory run launched no reviewer session (exit code 130)" and `run ... --dry-run` as next, not "interrupted": the flag `spawn_and_wait` caught was lost (NB-0100). Seen at delay 0.050 in review 1's sweep. A stop, so the run is safe; the reason misleads.

Likely gone with fix brief 1, item 1.1 (orchestrate's own flags); otherwise treat exit codes 129, 130, 143 of `run` like an interrupt. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0032 review 1, note 4"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "35f8734"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`orchestrate` passes no `--lane` to `run`, so a prompt template that uses `{lane}` stops the run at the first launch (the coder's own candidate). Also, an INT sent to the orchestrator's pid alone (`kill -INT <pid>`, not Ctrl-C) during a session is not forwarded to the session: the session runs to its end, then the run stops. DEC-0021 speaks of the terminal's interrupt, which reaches the whole group.

Read the lane from the mission when the model holds it; forward a pid-only INT as `run` forwards TERM. Small each.
```

## Notebook upkeep

- No open note names a file this mission touched (`cli.rs`, `main.rs`, `orchestrate.rs`, the new tests).
- NB-0100 (`session.rs`, not touched): stays `open`; its evidence is now reproduced, by the coder's e2e test `an_agent_ended_by_an_interrupt_stops_the_run_even_if_run_missed_it` and by finding 1.
