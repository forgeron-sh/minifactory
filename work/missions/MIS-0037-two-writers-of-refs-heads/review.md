# MIS-0037 review 1

- **Reviewed head:** `187f744` (branch `claude/mis-0037-refs`; code at `9d49e0e`), lane `full`.
- **Verdict:** `valid`.
- **Blocking findings:** none.
- **Chores:** none.

Two things the orchestrator asked about, answered first:

1. **The `reference-transaction` test that passes on the old code.** Confirmed: it passes at `243b0c7` (old push path). So the checklist line "shown by a store test that fails before the change for the first" is false as written. It does not block: the premise in the mission (that `update-ref` would run the hook where the push did not) was wrong for the old path, whose receive side already ran with hooks off; no test can fail on code that already behaves so, and making one fail artificially would prove nothing. What matters is that the test can fail on the new code, and it can: with `core.hooksPath=/dev/null` removed from `transport.rs`'s `git_in` in a scratch worktree, `the_base_move_runs_no_reference_transaction_hook` and `the_fast_forward_runs_no_hook_of_the_repository` fail. The coder reported the discrepancy plainly. Note 1.
2. **The coder's candidate (`prepare_merge` and a global `commit.gpgsign=true`).** Reproduced, and real. It is not blocking: the merge commit is made by `git merge --no-ff` in `prepare_merge`, code this mission did not change and that is outside what the Objective changes. Note 2.

## Commands at `187f744`

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: 159, 346 (1 ignored), 247, 195, 1, 2 passed, 0 failed |
| `cargo test -p minifactory-store --test store -- merge::`, five times in a row | 22 passed each time; 1.01 s, 1.09 s, 1.06 s, 0.98 s, 1.19 s |

## Checklist

| Line | Covering test or reading | Holds |
| --- | --- | --- |
| Base checked out nowhere moves by `update-ref` with the old value; a moved tip is refused | `a_base_checked_out_nowhere_moves_by_compare_and_swap`, `a_base_checked_out_nowhere_whose_tip_moved_is_refused` (`BaseMoved`, both ids in the message). Code: `merge.rs` `run_git("update-ref", ["--no-deref", full, commit, tip])`, with the `Rejected` to `BaseMoved` mapping kept | yes |
| Succeeds with failing `reference-transaction` and `pre-receive`, neither running; the first fails before the change | `the_base_move_runs_no_reference_transaction_hook`, `the_base_move_runs_no_hook_of_the_repository`, and both hooks added to the moved-tip test | succeeds and neither runs: yes. "Fails before the change for the first": **no**, passes at `243b0c7` (see above and note 1). Fails under the hooks-on mutation. `the_base_move_runs_no_hook_of_the_repository` passes under that mutation too: a `pre-receive` hook has no role in `update-ref`, so it is a check that nothing took the push path back |
| `merge.rs` has no `push` | `grep -n push crates/minifactory-store/src/merge.rs` at the head finds nothing | yes |
| Guard comment names `refs/minifactory/`; `update-ref` allowed in `merge.rs` only | `nothing_writes_a_ref_but_the_one_transaction`: comment read; passes at the head; with `// update-ref` appended to `worktree.rs` in scratch it fails | yes (see note 3 for how loose the allowance is) |
| Fixture commit succeeds under a signing global config, store and CLI | `a_fixture_commit_ignores_a_global_configuration_that_signs` in `tests/store/merge.rs` and `tests/cli/merge.rs` | store: fails at `243b0c7` source with the tests of `16bcb98` (`gpg failed to sign the data`), passes at the head. CLI: same construction (`git_with_env` without the setting at `16bcb98`, with it at `9d49e0e`); I read the diff, I did not run the CLI test on the old tree |
| Preserved behaviour, assertions unchanged | the 22 `merge::` tests, `worktree`, the store and CLI suites | yes: the diff of existing tests only adds lines |
| fmt, clippy, tests; five runs; code rules | above | yes. No unwrap, panic or `let _ =` in the changed source; no new dependency |
| Report maps each line to evidence | `report.md` | yes. One line says the old-code run "was not made" for the hook test: I made it, result above |

## Tests against the code before the change

Scratch worktree, own build directory. Source of `243b0c7` with the tests of `16bcb98`: 21 of the 22 `merge::` tests pass, `a_fixture_commit_ignores_a_global_configuration_that_signs` fails. So the two hook tests and the guard pass before the change: the hook tests as guards of preserved behaviour (the old push was isolated), the guard because it only gained an allowance. Only the signing test is a test that fails before the change. The tests commit `16bcb98` compiles with the old source.

## What I tried to break

- **A base move that is not a compare-and-swap, or that runs a hook** (focus 1). Hooks-on mutation as above: the reference-transaction test fails, so it has teeth. A moved tip with both hooks failing: still `BaseMoved`, no hook ran. No input found that moves the base from a moved tip.
- **A guard that lets a write through** (focus 2). `update-ref` in `worktree.rs`: the guard fails. Not tried in other files; the rule is the same loop.
- **A fixture commit still signed** (focus 3). Global config with `gpgsign=true`, `gpg.program=false`: the fixture commit succeeds in the store suite. `GIT_CONFIG_COUNT` wins over the global file, as the report says.
- **Global signing against the product** (the orchestrator's candidate). Scratch run of the store `merge::` tests with `GIT_CONFIG_GLOBAL` pointing at that config for the whole process: 10 or more fail, among them `a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree`, `a_merge_that_could_fast_forward_still_makes_a_merge_commit` and `a_leftover_temporary_worktree_is_replaced`. The fixtures' own commits are protected (their command sets the variable); the failing call is `git merge --no-ff` in `prepare_merge`, which the store runs with the process environment.
- **API bypass.** `move_base` is the only caller path to `update-ref` in `src`; `run_git` is `pub(crate)`. Nothing found.

## Process checks

- Tests before code: `16bcb98` before `9d49e0e`. Each compiles; the second turns the signing tests green.
- Touches: every changed file is in `touches`, plus the mission folder.
- Changed existing tests: `append.rs` (comment and the allowance), `common.rs` of both suites (setting and `git_with_env`). No assertion weakened.
- `unsafe_code` forbidden, so the signing proof passes `GIT_CONFIG_GLOBAL` through `git_with_env`: acceptable, and what the mission asks for.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0037 review 1, note 1"
file = "work/missions/MIS-0037-two-writers-of-refs-heads/mission.md"
commit = "187f744"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The mission's milestone 1 says `update-ref` "would run [the `reference-transaction` hook] without the helper's isolation", and its checklist asks for a store test that fails before the change. At `243b0c7` the push's receive side already ran with `core.hooksPath=/dev/null`, so `the_base_move_runs_no_reference_transaction_hook` passes there; it fails only if the isolation is removed from `git_in` (reproduced in scratch). The checklist line cannot hold as written; the test is a guard.

A human may reword the line when the mission is closed; nothing to change in code.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0037 review 1, note 2"
file = "crates/minifactory-store/src/merge.rs"
commit = "187f744"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`prepare_merge` makes the merge commit with `git merge --no-ff` through the store's helper, which does not set `commit.gpgsign`. A user whose global configuration signs commits gets a signed merge commit, or, when the signing program fails, a `Rejected` error from `merge` that `prepare_merge` then treats as a conflict or a rejection. Reproduced: the store `merge::` tests run with `GIT_CONFIG_GLOBAL` set to `gpgsign=true`, `gpg.program=false` fail (10 or more). Pre-existing, not touched by MIS-0037; the fixtures were made immune, the product was not.

A later mission decides first whether a signed merge is wanted; if not, `-c commit.gpgsign=false` in the merge's config pairs, small, with a store test under such a configuration.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0037 review 1, note 3"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "187f744"
kind = "design"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

The guard allows any `update-ref` text in any source file named `merge.rs`, and for any ref, not `refs/heads/` only; a comment or a write to `refs/minifactory/` in `merge.rs` passes it. DEC-0026 and the mission say "`update-ref` on `refs/heads/` only in `merge.rs`". Nothing writes there today.

If tightened, match the exact path `src/merge.rs` and a line that names `refs/heads` or `full`; small.
```

## Notebook upkeep

- **NB-0111** (the ref guard test says nothing of `refs/heads/`): propose `fixed`, by `9d49e0e` (the push to itself is gone) and `16bcb98` (the guard's comment and allowance).
- **NB-0124** (test commits read the global git config): propose `fixed`, by `16bcb98` and `9d49e0e` for the fixtures. The product's own merge commit stays open as note 2.
