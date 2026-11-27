# MIS-0041 report

Base commit 63ff5dc. All three milestones are done and nothing is blocked.

## Milestone 1: the ref guard

`base_move` in `crates/minifactory-store/tests/store/append.rs` now takes the argument slice of `update-ref`, from its line to the `]` that closes it, and splits it at the commas of its own level. The call is allowed only when the first argument that is not a `"--` flag is a literal starting with `"refs/heads/`, or `&full` with every `let full` of the file bound by `format!("refs/heads/`. Comments and calls that also hold another ref-writing call are still refused. `src/merge.rs` is unchanged.

Tests, written first and committed before the code (5 new, in `append.rs`): the three planted cases failed on the eight-line window (3 failed, 2 passed as the mission says). One ruling: the planted second call is placed before the existing base move, because the window looks forward, so only a call above `&full` reaches it. After the code, `nothing_writes_a_ref_but_the_one_transaction` passes with its assertions unchanged. Store suite: 201 passed.

## Milestone 2: a hold on a done mission

`a_done_mission_in_queued_is_held_from_the_view_and_released_back_to_done` in `view/act_tests.rs` passed on its first run, so the behaviour already existed and no change outside `touches` was needed. It checks that `App::keys` on MIS-0004 includes `h`, that `h`, a reason and `y` leave it `held` with `from = done` and that reason, and that `u` with `y` from Waiting returns it to `done`, with no hold, back in Queued. Each step reads the store back.

## Milestone 3: the view under a pseudo-terminal

`tests/cli/view.rs` gains a `pty` module (unix only), using rustix `pty`, `termios` and `process`, with no `unsafe`, in an initialised `Repo`. It drains the master on a thread from the start and waits, at most 10 s, for `\x1b[?1049h` followed by the word `Queued`. It checks the exit code, the order enter, leave, show cursor with a single enter, and ICANON and ECHO set on the slave after the exit. Cases: `q` gives 0, TERM 143, HUP 129, INT 130.

Failure shown in a scratch run: with each expected code changed to 1, all four failed (`left: 0/143/129/130, right: 1`). With the enter count expected as 2, the `q` case failed (`left: 1, right: 2`). The scratch edits were reverted.

## Checklist evidence

- Guard refuses the planted lines: `append::the_guard_refuses_*` (3 tests), failed on the old window.
- Guard keeps the comment refusal and the base move: `the_guard_refuses_a_comment_holding_update_ref`, `the_guard_allows_the_base_move_as_written`, `nothing_writes_a_ref_but_the_one_transaction`.
- Hold and release from the view: the test of milestone 2.
- Exit codes and terminal restore: `view::pty::{q_ends_the_view_with_0, term_..._143, hup_..._129, int_..._130}`.
- Cargo: `git diff --stat 63ff5dc -- '*Cargo.toml' Cargo.lock` shows only 5 added lines in `crates/minifactory-cli/Cargo.toml`; `Cargo.lock` is unchanged.
- Preserved tests: no existing assertion was changed.
- Final checks on the last code commit: `cargo fmt --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` all green (model 247, store 201, cli binary 218, cli integration 362 passed and 1 ignored). The pty tests (4 plus other tests whose name matches the filter: 8 passed) and `view::` (48 passed) passed 5 runs in a row.

## Notebook

NB-0141, NB-0142 and NB-0143 are settled; the reviewer proposes them fixed. NB-0140 stays open.

## Notes

- The old-code run for milestone 1 is the tests-first commit: the three tests failed there before the guard changed.
- The pty test does not detach the child from the runner's terminal (accepted risk).
