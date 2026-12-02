# MIS-0103 review

Reviewed head: `f4939e0` (last code commit `72e5876`), base `ce2b336`, lane `light`.

**Verdict: valid.** No blocking finding. No chores.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 623 binary unit, 973 cli integration (1 ignored), 702 model, all pass. NB-0304 did not fail.
- Hermeticity probe: `XDG_CONFIG_HOME=<dir with minifactory/views.toml>` and `cargo test -p minifactory-cli --bin minifactory view::`. A valid views.toml: 239 passed. An unparseable one: 1 failed, `overview::screen_tests::an_opened_project_draws_no_selector_and_its_key_line_says_q_back` (screen_tests.rs:419, the last line is the refusal, not the key line).

## Checklist

All 15 lines are covered by the tests the report names, which I read: the Decisions tabs and counts (`tabs_tests`, five states), the Backlog board, `]`/`[`, `n` and the file text, restart, `e` copy, `d` on an own view, `d` on a default, empty and duplicate names, `d` as DEC-0028's act with `d done`, the three no-write cases including the planted file inside the tree, a bad file left byte for byte, no file created until a save, `run` tests unmodified (no `run` test in the diff).

## Process checks

- Tests committed before code in each milestone (`c88047a`/`6a4b976`, `6ff4613`/`1d17119`, `2f12289`/`72e5876`).
- Every touched file is inside `touches` (`view/**`, `run.rs`, `projects.rs`, `getting-started.md`, the mission folder). No dependency added.
- `shell_tests`: two tests moved by the two added rows (tabs and blank row); the assertions are kept and one added (`All` on the tabs row). The removed `let _ = first` was an unused variable. Not a weakening.
- Key labels `d done` and `x abandoned` follow the checklist line "the key line shows `d done`". Fine.
- No unwrap, panic, `let _ =` or `#[allow]` in the added non-test code (grep).

## Tried to break

- A views.toml that does not parse or names an unknown entry: refused whole, defaults shown, file unchanged (covered, 9 cases).
- A valid views.toml in the real configuration directory while running the loop tests: no failure.
- An unparseable one there: one existing test fails (note 1).

## Notebook candidates

1. kind `defect` (hermeticity), disposition for the human. `World::saved_views` defaults to the real environment, so any loop test that uses a world without an override reads the developer's real `views.toml`. Reproduction above: with an unparseable file the overview test `an_opened_project_draws_no_selector_and_its_key_line_says_q_back` fails, because the refusal line replaces the key line. Not blocking: the actor is a developer with a hand-corrupted file on their own machine, CI has none, and the fix is in `overview/screen.rs` or its tests, outside `touches`. Cheap fix: `Opened` and the test worlds return `SavedViews::none()` or an in-memory value.

## Notebook upkeep

No open note on a touched file is known to me to close.
