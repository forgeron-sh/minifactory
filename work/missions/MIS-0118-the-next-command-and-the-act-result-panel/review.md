# MIS-0118 review

Reviewed head: fb4b19e. Verdict: **valid**. Blocking findings: none. Chores: none.

## Checks (DEC-0063)

Case applied: the code of the head is that of the recorded commit bf4ad7e (`git diff bf4ad7e HEAD -- crates` is empty; later commits touch the mission folder only), `notes/checks.md` is complete, so the full suite was not rerun.
- `cargo fmt --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test -p minifactory-cli --bin minifactory -- view::next_tests view::act_tests view::ledger_draw_tests view::shell_tests view::ticket_tests view::selector_tests --test-threads=2`: 122 passed, 0 failed (103 s for the batch; no single test flagged).
- `git grep 'minifactory run'` in status.rs and view (non-test): one hit, `status.rs:95`. `result_line` is gone.

## Checklist

Each line is covered by the tests the report names (`next_tests`, `act_tests`, `tests/cli/status.rs` unchanged, no diff in `tests/`); I read the diff of `status.rs`, `sync.rs` and `act.rs`: `next_command` is the one source, `unsent` calls `unsent_in(output, &store)`, `Act::run` passes through it on the act's own store, `result_lines` gives plain lines, then `warning:` lines, or the one error line. Tests precede code in the history (ffd320d, 452120c, 64ff291 before 6c0255c, d9a5533, 188487e).

## The change of ledger_draw_tests.rs

Judged as a test change: the assertion `!screen.contains("answer QST")` after a non-`a` key on an open question read the text the mission now makes visible (the selected row and the key line show `next minifactory answer QST-0004`). The replacement `!screen.contains("Enter submits")` tests the same intent, no answer input opened by that key (the string appears only in the input line, `draw.rs:1754`), and the `[y] run` assertion beside it still proves no act is staged. Not weakened. Accepted.

## Attacks

Review-focus items (wording equal to status, key line when ticket and selection disagree, read-only, unsent from the view's store, wrap and clearing of the panel) each have a passing test in the batch above; I found no input that breaks them in the code read.

## Notebook candidates

None.

## Notebook upkeep

None.
