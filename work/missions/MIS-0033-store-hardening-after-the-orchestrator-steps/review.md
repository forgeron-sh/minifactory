# MIS-0033 review 1

**Reviewed head:** 1cae403 (code at 5ca98c6, report on top). Lane: full.

**Verdict: valid.** No blocking finding, no chore.

## Commands at 1cae403

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli integration 308 passed (1 ignored), model 237, store 193, extra store tests 3; no failure.
- `cargo test -p minifactory-store --test store -- sync:: clean:: merge::` five times in a row: 52 passed each time, 12.2, 12.1, 12.2, 12.0, 11.7 s of test time.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| NB-0074 race | `clean::content_another_clone_pushes_after_the_clean_fetched_is_deleted_by_the_clean` | fails on old code, passes |
| NB-0107 retry | `sync::a_deletion_that_failed_once_is_done_by_the_next_push_with_nothing_new` | fails on old code, passes |
| NB-0105 leak | `sync::a_push_deletes_content_put_on_the_authority_behind_the_stores_back` | fails on old code, passes |
| Uncleaned content kept | `sync::a_push_keeps_the_content_of_a_drive_that_is_not_cleaned`, `clean::a_clean_keeps_the_content_of_the_drives_that_are_not_cleaned` | pass on old and new code (guards) |
| Both errors | `sync::a_push_and_a_deletion_that_both_fail_report_the_push_first_and_the_deletion_after` | fails on old code, passes |
| Base move, no hook | `merge::the_base_move_runs_no_hook_of_the_repository` | fails on old code, passes |
| Fast-forward, no hook | `merge::the_fast_forward_runs_no_hook_of_the_repository` | passes on old code too (guard, as the mission says "shown by a store test") |
| One definition per helper | read at 1cae403: `main_root`, `worktree_path`, `worktrees`, `worktree_at`, `uncommitted`, `NAMED` in `worktree.rs`; `FILE`, `tail` in `checks.rs`; `grep Command::new` in both `merge.rs`: nothing | true |
| Preserved behaviour | the three test files only gain lines (0 deleted); other suites pass | true |
| fmt, clippy, test, five runs | above | true |
| Report maps each line | yes | true |

## Full-lane checks

1. **Attacks from outside the repository** (worktree at 1cae403, own build directory).
   - Two drives, one cleaned, content of both placed on the authority with plain `git push`, then four threads pushing three times each, then one push: the cleaned drive's content is gone and the live drive's content is still there. Held.
   - Hook: a repository with `core.hooksPath` set to a failing `pre-receive`, a local push with the `--receive-pack` string of the base move succeeds and the hook leaves no trace; the same push without the option fails. Held.
2. **New tests on the old code** (51733b0 sources, tests of 4a75527, own build directory): 5 of the 7 new tests fail (NB-0074, NB-0107, NB-0105, both errors, no-hook base move); the two guards pass, as the report says. The tests commit 4a75527 compiles alone, on the old sources.
3. **Existing tests:** `git diff --numstat` on `tests/` shows 0 deleted lines in all three files. No assertion weakened. 0e1de00 changed only the new both-errors test.
4. **Bypass:** every `git push` of the store is in `transport.rs` (the push, `push_clean`, the deletion, `sync`'s repair) or the base move. Only `Store::push` and `push_clean` send content-bearing refs and both now end with the deletion. Nothing found.
5. **Concurrency:** see the five runs above.

## Process checks

- Tests before code: 4a75527 precedes 0e1de00 and 5ca98c6.
- Files touched: all inside `touches`, plus the mission's `report.md`. No dependency added.
- The report's four "decisions where the mission left room" are read and none breaks a line of the mission.

## Notebook candidates

```markdown
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0033 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "5ca98c6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`push_clean` now deletes on the authority the content of every cleaned drive, in one atomic push, as the mission asks. If the authority refuses the deletion of another cleaned drive's content, a clean of this drive reports `CleanNotPushed` with `sent: true` for a refusal that is not about this drive; its event is already on the authority and the content ref stays here.

A later mission could delete this drive's content alone first, then the rest; small.
```

```markdown
+++
id = "NB-NEW-2"
status = "open"
source = "MIS-0033 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "5ca98c6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Store::push` with nothing to send used to return `Ok` without touching the remote. When a drive is cleaned here it now runs an `ls-remote` and fails if the authority is unreachable, so an offline `run` heartbeat reports a failure it did not report before. This is what the mission asks (NB-0107), at the cost of one `ls-remote` per push.

Nothing to do unless the heartbeat's warning proves noisy.
```

```markdown
+++
id = "NB-NEW-3"
status = "open"
source = "MIS-0033 review 1, note 3"
file = "crates/minifactory-cli/src/merge.rs"
commit = "5ca98c6"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`merge.rs` keeps a `#[cfg(test)] use std::path::Path;` only because `merge/tests.rs`, outside the mission's `touches`, gets `Path` through `super::*`. A failed `git merge` also reports git's `error:`/`fatal:` lines now, not the last line of stderr or stdout (reported by the coder).

A later mission that touches `merge/tests.rs` gives it its own `use` and drops the cfg import; one line.
```

## Notebook upkeep

- NB-0074: `fixed`, by 0e1de00 (`clean::content_another_clone_pushes_after_the_clean_fetched_is_deleted_by_the_clean`).
- NB-0105: `fixed`, by 0e1de00. The abandoned `git push` still runs after `run` exits, which the mission leaves out; what it lands is removed by the next push or clean (`sync::a_push_deletes_content_put_on_the_authority_behind_the_stores_back`).
- NB-0107: `fixed`, by 0e1de00.
- NB-0110: `fixed`, by 5ca98c6.
- NB-0112: `fixed`, by 5ca98c6.
- NB-0111: stays open, as the mission says.
