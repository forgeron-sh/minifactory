# Review 2 of MIS-0101

Reviewed head: `b576793` (fix round 1 on `933e05e`). Lane `light`. Standard: `fix-brief-1.md`.

**Verdict: valid.**

**Blocking findings:** none. **Chores:** none.

## Item 1.1: `N running` and `N queued` at 80x20

**Fixed.**

- Proof of done, test: `view::ledger_draw_tests::at_20_rows_every_entry_the_selector_and_both_counts_show_at_every_width` covers 80, 120, 140, 170 and 200 columns at 20 rows. It checks the nine entries, both section names, the project name, `running` and `queued`, and that `queued` is below `Questions`. With the `draw.rs` change of `f19a55c` reverted, it fails: `running at 80x20`. With the fix it passes.
- Guard test: `at_24_and_40_rows_the_sidebar_keeps_its_blank_rows_and_the_counts_at_the_bottom` passes before and after, so the layout above 20 rows is unchanged.
- The replaced assertion is the one the brief allowed. No other assertion changed.
- tmux, `minifactory view` on an `init` store: at 80x20 and 200x20 all nine entries, both section names, the project, `0 running` and `0 queued` show, with the two blank rows before the section names dropped. At 80x21 and 80x22 the blank rows are back and the counts show. At 80x19 the one-line request "Make the terminal at least 80x20." is unchanged.

## Commands at `b576793`

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli unit 548 passed, cli integration 929 passed and 1 ignored, model 677, store 401, doctests 1 and 2 passed, 0 failed.

## Process checks

- Commits since `933e05e`: `c99ad4d` (tests), `f19a55c` (fix), `b576793` (report), plus the review merge `40c0d6b` and its own commits.
- Tests before code: `c99ad4d` precedes `f19a55c`.
- Scope: code changes only in `view/draw.rs` and `view/ledger_draw_tests.rs`, as the brief says. No dependency added.
- Fix diff inspected: `gap` is 1 when entries, section names and both gaps plus the counts fit (`5 + rows(2) <= height - 3`), else 0. That is true from 21 rows up, so layout above 20 is as before; at 20 it is 0. Heights below 20 never reach it. No new problem.

## Notebook candidates

None.

## Notebook upkeep

- NB-0304 (a SIGINT timing test in `checks.rs`): unchanged, still open; not in this mission's diff.
