# MIS-0013 review

Reviewed head: `13881419a5bc379c6ca209ae87c07f41e75da8bb` on `claude/mis-0013-strict-role-marker` (base `claude/charming-keller-nq6s5p`, pull request #29). The standard is `mission.md` at that head, with `touches` as widened in `abf8dfe`. Lane `full`. DEC-0012 authorizes replacing the three tests the mission names.

Review started 2026-11-25 15:39 UTC, finished 15:45 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands, and lists every changed test with the rule that replaces its assertion.

## Commands

At `1388141`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace --no-fail-fast` | exit 0: 48 (cli unit), 140 (cli end to end), 174 (model), 0 + 121 (store), 0, 1, 2 (doc); 506 in all, 0 failed |

## Checklist

A is the `tests` module of `crates/minifactory-cli/src/actor.rs`, M `tests/cli/marker.rs`, R `tests/cli/roles.rs`, N `tests/cli/run.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Unset is the human, the four words are agents, the seven values refused on one line naming the variable and the value, tests fail before the code | A `no_marker_is_the_human`, `an_agent_role_marker_makes_an_agent_actor`, `any_other_marker_is_refused_on_one_line_naming_the_variable_and_the_value` (the seven values plus `orchestrator`; asserts one line, `MINIFACTORY_ROLE`, the quoted value, the four words, the fix) | yes; the refusal test fails at `78cfb52` (panics at `actor.rs:124`), passes at the head |
| Each command of the written set with `Coder` exits 1, one line naming the value, `state_of` unchanged | M `every_command_that_derives_its_actor_refuses_a_malformed_marker_and_writes_nothing`: 19 cases, matching the 19 commands of milestone 2; `refused` asserts the line contains `MINIFACTORY_ROLE="Coder"`, so no case can pass on another error | yes |
| `decision accept` refuses each malformed value; unset still passes as the human | M `decision_accept_refuses_each_malformed_marker`, `with_no_marker_decision_accept_still_passes_as_the_human` | yes |
| Each agent word keeps its rights | existing tests of R (except the replaced one), `tests/cli/drive.rs`, `tests/cli/diff.rs`: not in the diff, pass | yes |
| `Coder` with `list missions` exits 0, same output as unset | M `a_read_command_ignores_a_malformed_marker` (stdout and stderr compared) | yes |
| `run` unset gives the child the exact word; `Coder` refused before any session | N `the_session_runs_in_the_current_directory_with_the_exact_role_marker` (unset case unchanged, then `""`, `agent:coder`, `Coder`, `human` refused with `!setup.ran()`), `dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker`; also the `run` case of M | yes |
| Replaced tests listed with the DEC-0012 rule | report, "Commits that changed tests": the three named tests, plus `require_human_accepts_the_human` and the `run.rs` dry-run test, which encoded the same rule | yes |
| fmt, clippy, tests, code rules | commands above; the new code has no unwrap, panic, `let _ =` or unchecked index outside tests; `from_marker` matches `Ok(_) \| Err(_)` without `_` | yes |
| Report maps each line to evidence | report table | yes |

The written set: `git grep 'from_env\|owned_by' 08a2820 -- crates/minifactory-cli/src` gives exactly the 19 commands of milestone 2, plus three second reads of the marker inside `fix::step`, `milestone::declare` and `review::not_valid`, which now take the actor `owned_by` returned. At the head, every call of `Actor::from_env` is the first statement of its command, before parsing an id or opening the store.

## What I tried to break

Through the binary at the reviewed head, in a fresh repository:

- Marker values outside the mission's list: `coder\n`, `coder\t`, `cоder` (Cyrillic о), `CODER`, `reviewer,coder` on `decision accept`: each exit 1, one line on stderr, the value escaped by `{:?}` (the newline shows as `\n`). Holds.
- Non-UTF-8 value `\xff\xfe`: refused, shown lossily. Holds (accepted risk).
- Order of refusals: `MINIFACTORY_ROLE=Coder` with `decision accept DEC-9999` and `diff nonsense` gives the marker refusal, not the id error. Holds: the marker is read first.
- Nothing written: `decision accept`, `decision reject`, `run MIS-0001 coder --lane full` (no dry run) and `drive create` with `Coder`; refs, every file under `.git` but the index with its size, and `git status --untracked-files=all` are identical before and after. Holds.
- Read commands with `Coder`: `show` and `inbox` exit 0. Holds.
- The human with the variable unset then accepts the decision. Holds.
- Bypass: outside `actor.rs`, the only use of `Actor::Human` or `Actor::Agent` is the `role_of` match in `drive.rs`, which consumes an actor already derived; no command builds an actor without `from_env`. The CLI is a binary crate, so no outside caller reaches `from_marker`. No scratch crate was needed: the invariant is the reading of an environment variable by the binary, attacked through the binary itself.

## Process checks

- Tests before code: `78cfb52` before `518e23e` (milestone 1), `86a5be5` before `9b05501` (milestone 2). `78cfb52` changes `from_marker` to return a `Result` that still holds the old reading, so the tests compile and the refusal test fails; this is the stub the tests need, not code of the milestone.
- New tests on the code before the change, in a worktree at `08a2820` under the scratchpad with its own build directory, with `tests/cli` files from the head: 5 fail (`marker::every_command_...`, `marker::decision_accept_refuses_each_malformed_marker`, `roles::a_marker_that_is_not_an_agent_role_passes_no_human_gate`, `run::dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker`, `run::the_session_runs_in_the_current_directory_with_the_exact_role_marker`); `marker::with_no_marker_...` and `marker::a_read_command_...` pass, as preserved behaviour should. Matches the report. Each tests commit compiles alone (`78cfb52` by the unit run above, `86a5be5` by `cargo test --no-run`).
- Touches: every changed file under `crates/` is in `touches` (`src/**`, `tests/cli/roles.rs`, `run.rs`, `boundary.rs`, `marker.rs`, `main.rs`); other changes are in the mission's folder.
- Changed existing tests: the three the mission names, `require_human_accepts_the_human` and the `run.rs` dry-run test change assertions that encoded the rule DEC-0012 reverses, each for the new rule; their unset cases keep their assertions. `boundary.rs` changes setup only: `same_but_warned` takes `Option<&str>` and the human case runs unset; every assertion is unchanged. No other assertion weakened.
- No dependency added.
- Concurrency: `race::` and `marker::` together, five runs in a row: 9 of 9 each time, 10.67, 10.72, 10.74, 10.70, 10.77 s.

## Notebook candidates

```markdown
+++
id = "NB-0061"
status = "open"
source = "MIS-0013 review 1, note 1"
file = "crates/minifactory-cli/src/decision.rs"
commit = "1388141"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

Commands that write but derive no actor (`decision propose`, `mission new`, `init`, `sync`) still run when `MINIFACTORY_ROLE` holds a malformed value, since DEC-0012 covers only commands that derive their actor. A session with a mistyped marker is thus refused at its first gate but not at its first proposal, so the mistake can go unnoticed a little longer. No right is gained: these commands are open to every actor.

If the human wants the mistake surfaced at the first command, a later mission could check the marker in every writing command; small, but it needs a decision widening DEC-0012.
```

## Notebook upkeep

- NB-0035 (a mistyped role marker is the human): propose `fixed` by `9b05501`.
- NB-0058 (a role marker not exactly a role is the human): propose `fixed` by `9b05501`.
- NB-0038, NB-0046, NB-0048, NB-0051, NB-0052, NB-0054, NB-0059, NB-0060 name files this mission touched, but its changes (the marker call and what propagates its error) do not bear on them: stay `open`.
