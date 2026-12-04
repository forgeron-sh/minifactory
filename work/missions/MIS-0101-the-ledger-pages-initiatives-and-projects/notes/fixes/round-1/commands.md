# Fix round 1: commands and results

- Tests commit `c99ad4d` on the code of `933e05e`: `cargo test -p minifactory-cli --bin minifactory view::ledger_draw_tests::at_`
  - `at_20_rows_every_entry_the_selector_and_both_counts_show_at_every_width`: FAILED, `running at 80x20`.
  - `at_24_and_40_rows_the_sidebar_keeps_its_blank_rows_and_the_counts_at_the_bottom`: ok.
- After `f19a55c`: `cargo test -p minifactory-cli --bin minifactory view::`: 165 passed, 0 failed.
- `minifactory view` in tmux on a store made by `init` (one drive): at 80x20 the sidebar reads the name, the project, Home, Inbox, Workshop, three entries, Ledger, four entries, a blank row, `◍ 0 running`, `○ 0 queued`; at 80x24 it is the layout of `933e05e`, a blank row before each section name.
- On `f19a55c`: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace`: 548, 929 (1 ignored), 677, 401, 1 and 2 passed, 0 failed.
