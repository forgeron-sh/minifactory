# Review of MIS-0039

Reviewed head: `fc3203f932bbf5c1a48ca9ecc05ab5f81b042bdc` (base `91b3d7c`). Lane: full.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 192, 357 (1 ignored), 247, 196, 1, 2 passed; 0 failed.
- Five runs in a row: `session::` (13) 5 of 5, about 0.33 s each; CLI `checks::`, `orchestrate_queue::` and the new end-save test (28) 5 of 5, about 10 s each; store `merge::` and the guard (24) 5 of 5, about 0.7 s each.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Signing configuration with a failing program: merge succeeds, unsigned | `store::merge::a_configuration_that_signs_with_a_failing_program_neither_blocks_nor_signs_the_merge` | Fails on the old code (run in a worktree with its own target dir), passes at head. |
| Guard names `refs/heads/` in `src/merge.rs` only; a planted comment fails | `store::append::nothing_writes_a_ref_but_the_one_transaction` | Passes at head, fails on the old code. I planted a comment line and a `refs/minifactory` constant in `merge.rs`: both fail the guard. File restored. |
| Signal between the watch read and the handlers: `interrupted`, agent receives it | `session::tests::children::a_signal_raised_after_the_caller_read_its_watch_and_before_the_handlers_reaches_the_child` | Fails at its tests commit `2278c4c` (panic at `session.rs:831`), passes at head. |
| `run` end test has a drive and a slow authority, checks the end save | `run_sessions::a_term_during_the_end_save_leaves_the_save_the_end_and_the_agents_code` | Passes. Sibling test, which the mission allows. |
| Queue pair and the checks second-check assertion | `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted`, `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` | Both assert what the mission asked, 5 of 5. |
| Preserved behaviour | store, `run`, `checks`, `orchestrate` suites | Pass. Only the three named tests and the guard changed assertions, and each is stricter. |
| fmt, clippy, tests, five runs | | See commands. |
| Report maps lines to tests | `report.md` | Done. |

## What I tried to break

- Milestone 1 guard: a comment holding `update-ref` and a code line writing a `refs/minifactory` ref, both planted in `merge.rs`. Both fail the guard.
- Milestone 2 window: the hook raises SIGINT after the caller's watch read and before the handlers. On the old code the session ends `Exited` and the child waits out its sleep. At head the child gets TERM and the session is `Interrupted`.
- `checks` and `orchestrate` behaviour: `checks` passes `None`, so it is unchanged. The `orchestrate` suites pass unchanged.

## Process checks

- Tests were committed before code in both milestones (`073e296` before `c371478`; `2278c4c` before `0ee668e`). The tests commits compile alone as far as I ran them (`2278c4c` built and ran).
- No dependency added.
- No weakened assertion. The queue test, the checks test and the guard are stricter.
- Outside `touches`: `crates/minifactory-cli/src/orchestrate.rs` (7 lines, one call site gets the new argument). It is not in the mission's `touches`, but the mission says `orchestrate` "gets the same fix when it passes one", and a signature change cannot be done without it. It does not block: the omission is the mission's, and no fix is left to ask for. See the first note.
- Deviation: the signing test sets the configuration in the repository's file, not `GIT_CONFIG_GLOBAL`. The report explains it (no `unsafe` allowed to change the test environment) and the test fails before the change. It exercises the same `-c` line. Not blocking.

## Notebook candidates

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0039 review, finding 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "fc3203f"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The mission's `touches` omitted `orchestrate.rs`, though its own text asks `orchestrate` to pass its watch to `spawn_and_wait_with`. The coder edited the one call site anyway (7 lines), as any signature change would need.

A later mission-writing check: grep the callers of a changed signature and list them in `touches`. One line in the author's skill.
```

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0039 review, finding 2"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "fc3203f"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`base_move` judges an `update-ref` line in `src/merge.rs` by whether `refs/heads` or `&full` appears in the next eight lines. A new `update-ref` on another ref placed within eight lines of an existing `&full` would pass. The report states this limit.

Tighten if the file grows: parse the argument list instead of a window. Small.
```

## Notebook upkeep

- NB-0132: propose `fixed` (commit `c371478`).
- NB-0133: propose `fixed` (commits `073e296`, `c371478`).
- NB-0134: propose `fixed` (commit `550872d`, sibling test in `run_sessions.rs`).
- NB-0135: propose `fixed` (commit `0ee668e`, test `2278c4c`).
- NB-0136: propose `fixed` (commit `550872d`).
