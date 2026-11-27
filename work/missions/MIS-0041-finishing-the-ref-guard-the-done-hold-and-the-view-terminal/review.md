# MIS-0041 review

**Reviewed head:** 98c1fc89a6513234fca6f8e7e05cdb6e666406b1 (base 63ff5dc). Lane: full.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands (at 98c1fc8)

| Command | Result |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | cli 362 (1 ignored), model 247, store 201, others 1 and 2 passed; 0 failed |
| `cargo test -p minifactory-cli --test cli pty`, five runs | 8 passed each time (0.45 to 0.58 s) |
| `cargo test -p minifactory-cli --bin minifactory view::act_tests`, five runs | 13 passed each time (17 to 20 s) |
| `git diff 63ff5dc 98c1fc8 -- Cargo.lock` | empty |
| `git diff 63ff5dc 98c1fc8 -- '*Cargo.toml'` | 5 lines: the rustix dev-dependency, with its reason |

## Checklist

| Line | Covering test (read) |
|---|---|
| Guard refuses the three planted lines | `append::the_guard_refuses_a_second_update_ref_on_another_ref_near_the_base_move`, `..._a_first_argument_outside_refs_heads`, `..._a_full_bound_outside_refs_heads` |
| Comment refused, today's base move allowed, original test unchanged | `the_guard_refuses_a_comment_holding_update_ref`, `the_guard_allows_the_base_move_as_written` (reads the real `src/merge.rs`), `nothing_writes_a_ref_but_the_one_transaction` (assertions unchanged in the diff) |
| Hold and release of a done mission from the view | `act_tests::a_done_mission_in_queued_is_held_from_the_view_and_released_back_to_done` (checks `keys`, `held.from == Done`, reason, store read back, back in Queued) |
| Exit codes 0, 143, 129, 130 | `view::pty::{q_ends_the_view_with_0, term_..._143, hup_..._129, int_..._130}` |
| Alt screen once and left, cursor shown, ICANON and ECHO back | same four tests, in `Viewer::finish` |
| Only the rustix dev-dependency, lock unchanged | empty lock diff, 5-line toml diff |
| Existing tests preserved | the diff only adds lines to tests; the old `base_move` body is replaced, its caller and assertions are not |
| fmt, clippy, tests, five runs | above |
| Report maps lines to proofs | `report.md` |

## Process checks

- Tests before code: `e7fe36e` (tests) then `22d2b91` (guard). In a worktree at `e7fe36e` with its own target dir, `the_guard_refuses_a_first_argument_outside_refs_heads`, `..._a_second_update_ref_...` and `..._a_full_bound_outside_refs_heads` fail; the other two pass, as the mission says. The act test and the pty tests exercise `src/` that this mission does not change, so they pass on the old code by design (the mission says the act test may).
- Touched files are all inside `touches`, plus `report.md`. No `unsafe` in the new code. The harness waits on the first drawing, not on a sleep, and reads the termios after the exit.
- The coder's ruling that the planted second call must come before the base move is right: the old window looks forward only.

## What I tried to break

- **A planted `update-ref` on another ref** (Review focus 1). A `-m` flag first with `"refs/minifactory/x"` later: refused. A call placed before the base move: refused. Not broken.
- **The guard refusing today's base move** (focus 2): it allows it, tested on the real file.
- **A pty test passing on a stub** (focus 3): the first drawing is awaited on `\x1b[?1049h` then `Queued`, the codes are exact, and the termios is read after the exit. Not broken.
- **A new crate** (focus 4): lock diff is empty.
- **Arguments passed by a variable** (scratch test, reverted): `run_git("update-ref", &args)` followed by an unrelated `[&full]` in the next code is allowed (`true`). See the note below.

## Notebook candidates

```markdown
+++
id = "NB-0144"
status = "open"
source = "MIS-0041 review 1, attempt on the guard"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "98c1fc8"
kind = "risk"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`base_move` takes the first `[` after the line of `"update-ref"`. If a call passes its arguments through a variable (`&args`), the next `[` in unrelated code is read as the slice, and a following `[&full]` with a `refs/heads/` binding lets the call through. A scratch test on planted text returned `true`. It needs someone to write a call in a form the repository does not use, and the mission's Scope names no such input class.

A later mission would refuse an `update-ref` whose argument list is not a literal `&[` on the call's own statement. Small.
```

## Notebook upkeep

- NB-0141: propose `fixed` by `22d2b91`.
- NB-0142: propose `fixed` by `684ff74` (the hold is pinned by a test; the answer is DEC-0025).
- NB-0143: propose `fixed` by `e8bd03c`.
- NB-0140: stays open (out of scope).
