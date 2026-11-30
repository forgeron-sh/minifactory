# Review, MIS-0061

- Reviewed head: `8876a97` (base `7b8ed8e`, 21 commits).
- Verdict: **not valid**. Fix brief: `fix-brief-1.md` (one item, comments only).
- Blocking finding: 1. Chores: none.

## Blocking finding

1. **Removed `board` command still named in `src/`.** Checklist line: "No removed name is left in `src/`, `instructions/`, the guide or the README, except in a test that checks it is refused." Five doc comments outside tests name `board` as a command: `read.rs:1` ("The read commands: `list`, `show`, `log` and `board`"), `read.rs:762`, `view/app.rs:124`, `view/model.rs:392`, `view/model.rs:404` ("What Enter opens: the text of `board` ... Both are the commands' own output"). The report says the grep "returns nothing"; it searched `minifactory board` only. Reproduction: the grep in `fix-brief-1.md`. Actor: an agent or human reading the source and told a `board` command exists. In scope, the fix is inside `touches`. It is cheap.

## The coder's points

| Point | Ruling |
| --- | --- |
| `crates/minifactory-store/src/group.rs` changed, outside `touches` | Not blocking. One arm, `MissionEvent::Abandoned` among the events that do not need a complete board, forced by the exhaustive match the CLAUDE.md rules require once milestone 4 adds the variant; `None` is the right answer (an abandonment from `running` leaves milestones undone). The mission's `touches` missed the store; no fix inside `touches` exists. Reported, not hidden. The human ratifies (note 1). |
| `show <MIS-ID>` prints the board, then the old `show` | Accepted. It prints exactly what `board` printed (replayed: board lines first, then title, touches, lane, body, links); the superset keeps the body reachable, which `instructions/*.md` rely on. The literal reading would leave the body with no command. Note 2 for the human. |
| Hidden `run <MIS-ID> --launch <ROLE>` (and hidden `--lane`) | Accepted. `orchestrate`/`run` re-execute the binary for each session to keep signals, process groups and session records as tested; that needs an entry. It is absent from `--help` and `run --help`, and the human forms are the ones DEC-0040 lists. It does remain a way to launch one session by hand: note 3. |
| `orchestrate --dry-run` not added | Accepted. Confirmed: `orchestrate` at `7b8ed8e` has no `--dry-run` (only `id` and `--timeout`), so DEC-0040's "keep" has nothing to keep, and the mission asks only for `--timeout` there. Note 4 asks the human whether one is wanted. |
| `--where` replaced by `--state`/`--mission`, no alias | Accepted: DEC-0040 "No alias is kept". `--where` exits 2 (replayed). |

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0 in 4 min 01 s: cli unit 355, `tests/cli` 538 (1 ignored), model 283, store 277, doc 1 + 2; 0 failed |
| Same, `taskset -c 0,1`, stdin `/dev/null` (as a 2-vCPU CI runner) | exit 0 in 6 min 18 s, same counts |
| `race`, `orchestrate`, `orchestrate_queue`, `run_detached`, `run_missions`, five runs | 65 passed each run; 23, 22, 22, 22, 22 s |
| Each tests commit (`b9fa433 1fb5663 9ce66c8 5a6142c d6125a6 d8e1b91 33be835 f77fa28 4908978`), `cargo check --workspace --tests`, own build dir | all compile |

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| No removed name left, except in a refusal test | `status.rs::the_removed_names_are_refused`, `run_missions.rs::the_old_forms_are_refused`, `orchestrate_queue.rs::orchestrate_takes_no_mission`, `read.rs::list_filters_by_state` (`--where`); no test covers comments | **No**: finding 1 |
| Exhaustive matches, no `_` on `Command` | none (a rule); read the diff: the two `_` are clap's `ErrorKind` (non-exhaustive, already there) and a slice pattern in `--launch` | yes |
| fmt, clippy, test | above | yes |
| `report.md` | present | yes |

Milestones, read against their tests: M1 `run_missions.rs` (step coder → reviewer → merge, fixer, resume, human's command, two missions, stop ends run, `--step` with 0 or 2 ids exits 2); M2 `queue/tests.rs` `next_*`, `orchestrate_queue.rs::a_mission_validated_while_the_run_goes_is_carried_too`; M3 `status.rs`, `read.rs::show_of_a_mission_prints_its_board_first`, view act tests on `answer`; M4 `flow/tests.rs` (each state), `abandon.rs` (live, ended, silent, other mission, agent refused), `agents.rs` (accept writes, from a worktree, failure warns); M5 `read.rs`; M6 `help.rs`. Each new test I sampled fails at its tests commit, before its code: queue `next_*` and the mid-run validation test at `9ce66c8`, `step_goes_coder_then_reviewer_then_merge` at `1fb5663` (`--step` unknown), the three model abandon tests and the seven `abandon::` CLI tests at `d8e1b91`, four of seven `help::` tests at `4908978` (the three that pass guard kept behaviour, as the report says).

## End-to-end replay

Scratch repository, built binary, the stand-in agent of `tests/cli/orchestrate.rs`, verdicts `notvalid, valid`:

- `run MIS-0001 --step` ×6, each preceded by `--step --dry-run`: dry-run named coder, reviewer, fixer, reviewer, then `minifactory merge MIS-0001`; the steps ran coder, reviewer, fixer, reviewer (each `next: minifactory run MIS-0001 --step`, exit 0), then `merged MIS-0001 into master`, then "already merged", exit 0.
- `run MIS-0002 MIS-0003`: `carrying` each, both merged, exit 0. `run A B --step`: exit 2. `run`: exit 2. `orchestrate MIS-0004`: exit 2. `run MIS-0004 coder`: exit 1 (`coder` is no mission id).
- `orchestrate` with MIS-0004's coder gated: during the session `status` printed `1 running, 1 queued`, `mission abandon MIS-0004` was refused naming SES-0009 and `minifactory logs MIS-0004`; MIS-0005 validated, gate opened: both merged, exit 0.
- `AGENT_CODER=ask run MIS-0006`: stop naming `minifactory answer QST-0001 <TEXT>`; `status` listed the question; `answer QST-0001 "..."` exit 0, again exit 1.
- `mission abandon`: MIS-0006 after its session ended, exit 0; again, exit 1; MIS-0001 (done), exit 1; as `MINIFACTORY_ROLE=coder`, refused; MIS-0007 (ready), exit 0; MIS-0008 running round 0 after a `half` coder, exit 0, then `run`, `run --step`, `run --dry-run` on it all stop with "abandoned", exit 1.
- `show MIS-0002`: board then entity; `--json` keys are the board's plus the old ones; `show MIL-0001` unchanged.
- `view --all` and `view --all --json` with stdin `/dev/null`, in and outside the repository: one line, exit 0. `view` without a terminal: refused naming `status`. `board`, `inbox`, `overview`, `question answer`: exit 2.
- `decision accept`: writes `AGENTS.md` in the main tree, prints the commit line, `agents --check` passes; from a mission worktree, the file lands in the main tree only.
- `list missions --state done --json`, `sessions --mission MIS-0002 --json`, `questions --mission MIS-0006 --json`: one object per line; empty list prints nothing, exit 0; `missions --mission` refused with a fix line; bad state refused.
- `--help`: Work then Read, exit codes last, no agent or repair command; with `MINIFACTORY_ROLE=reviewer` an Agent section first; an unknown role shows the human help; `worktree --help` and `drive caps --help` answer by name.

## What I tried to break

- **Abandon while a session is live** (the riskiest invariant): refused during a real gated session (above). The check is in the CLI; the model API applies `Abandon` without it, which is by design (no I/O in the model), and an agent cannot pass the human gate. Not a finding.
- **Queue re-read terminating**: `carried` grows each turn and `next` excludes it; a mission stopped and left `ready` is not taken again (`a_mission_a_stop_left_ready_is_not_carried_again`). Held.
- **`--step` on states that need a human** (problem, abandoned, done and merged): stops or no-op, exit 1 or 0 as the report's rulings say. Held.
- **Hangs.** CI on GitHub: run `46464392181` on the base `7b8ed8e` itself was cancelled in the Test step after 20 min (its log is gone, 404), so the hang predates this mission. Locally the suite never hung (full, and on 2 CPUs with no stdin). Among the new tests, one can wait without bound: note 5.

## Process

- Tests before code for every milestone; every tests commit compiles alone.
- Touches: all files inside except `crates/minifactory-store/src/group.rs` (above).
- No dependency added.
- Changed assertions: exit 1 → 2 on usage errors (milestones 2, 6), fix lines naming `run --step`, `list` JSON lines, status line counts, two `board` refusal tests removed because `show MIL-0001` is valid. Read each: same fact on the new name, code or stream; none weakened. `agents.rs::check_fails_after_a_decision_is_accepted` now accepts through the store; its assertions are unchanged.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 1"
file = "crates/minifactory-store/src/group.rs"
commit = "d6125a6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

MIS-0061 changed a file outside its `touches`: one arm in `advanced` for `MissionEvent::Abandoned`, forced by the exhaustive match once the model gained the variant. The arm is right. The mission's `touches` should have listed the store; a human ratifies the change.

Author side: a mission that adds a variant to a model enum lists every crate that matches it.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 2"
file = "crates/minifactory-cli/src/read.rs"
commit = "e1a3129"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`show <MIS-ID>` prints the board, then what `show` printed of a mission before (touches, lane, body, links), and `--json` merges both key sets. DEC-0040 says "for a mission, what `board` showed"; the superset keeps the mission body reachable. The human confirms or asks for the literal form (then the instructions need another way to read the body).

Nothing to do if confirmed; DEC-0041's output work may reshape it.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 3"
file = "crates/minifactory-cli/src/cli.rs"
commit = "48f665f"
kind = "design"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

The single-session launcher keeps a hidden command form, `run <MIS-ID> --launch <ROLE> [--lane L]`, used by `run`/`orchestrate` for each session child. A human who finds it launches one session in the current directory, the behaviour DEC-0040 removed. (`--launch` with `--step` is refused by clap, exit 2.)

If unwanted: move the child entry to an environment marker or a hidden subcommand refused without it; small, in `cli.rs` and `orchestrate.rs`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 4"
file = "crates/minifactory-cli/src/cli.rs"
commit = "48f665f"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

DEC-0040: "`run` and `orchestrate` keep `--timeout` and `--dry-run`". `orchestrate` never had `--dry-run` (checked at `7b8ed8e`), and MIS-0061 did not add one. The human says whether `orchestrate --dry-run` (print the queue and the first phase) is wanted.

A small mission if yes.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 5"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "9ce66c8"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_mission_validated_while_the_run_goes_is_carried_too` spawns `orchestrate` and ends with `child.wait_with_output()`, unbounded; the stand-in agent's `gate` mode loops on `$AGENT_STATE/go` with no deadline. If anything panics between the spawn and writing `go` (the 20 s start deadline on a slow runner, `validate`), the child is dropped without a kill, the temporary directory goes, `go` can never appear, and `orchestrate`, its session and the agent loop stay alive after the test. The test binary itself still ends (the child's pipes are its own), so this does not explain the CI hang, which already happens at the base.

Kill the child on panic (a guard) and give `gate` a deadline; a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 6"
file = "crates/minifactory-cli/src/status.rs"
commit = "e1a3129"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`status` counts a running mission as queued too: with one mission running and nothing else ready it prints `1 running, 1 queued`. The count is `queue_of`, as the view and `view --all` already count "queued", and the test asserts it (`1 running, 2 queued` for two missions, one running). A human reads a second mission waiting. The human decides whether "queued" excludes the running ones.

One filter in `status.rs` and the view's counts, if changed.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 1, note 7"
file = "crates/minifactory-cli/src/cli.rs"
commit = "48f665f"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Small output defects of the new surface: `run` with no MIS-ID prints `invalid command line: the following required arguments were not provided:; fix: ...` (the argument name is lost when clap's message is cut to one line), and `run --help` shows `[MIS-ID]...` as optional; `run <id> --dry-run` on a done mission already merged prints `minifactory merge <id>`; `list sessions --mission MIS-0099` (no such mission) prints `no sessions`, exit 0.

DEC-0041's output mission can take them; each is a line or two.
```

The coder's three candidates (the `view --all` quit prompt in `overview/screen.rs`, `run.rs` `fits()` sending a done mission's coder to `run --step`, the launcher message in `docs/getting-started.md` section 3) are confirmed by reading and stand as written in `report.md`.

## Notebook upkeep

The mission names no notebook note, and this repository keeps none for these files. Nothing to propose.
