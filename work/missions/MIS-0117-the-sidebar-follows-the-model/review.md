# MIS-0117 review

Reviewer: fresh agent, branch `mis-0117`, head `d3e1f0e` (base `26a4ce9`).

## Verdict

**valid.** No blocking finding, no chore.

## Checks (DEC-0093)

Case applied: the head differs from the recorded commit `43410fd`, but `git diff 43410fd HEAD` holds two test files (`ledger_draw_tests.rs`, `place_tests.rs`) and mission notes only, no code, and `notes/checks.md` is complete (full workspace run, 0 failures, fmt, clippy). The recorded run stands; I ran:

| Command (2 test threads) | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo clippy -p minifactory-cli --all-targets -- -D warnings` | clean |
| `cargo test -p minifactory-cli --bin minifactory -- --test-threads=2 view::` | 327 passed, 0 failed, 139.85s for the 327 together (no single test timed; `--report-time` needs nightly) |
| the two `git grep` commands of the checklist, and `read-only` in `view.rs` | no hit |
| `git diff 26a4ce9 HEAD --stat` over `tests/`, `status.rs`, `overview/` | empty |

Files touched are all inside `touches` (`view.rs`, `view/**`, `notes.rs`, `docs/getting-started.md`) plus the mission folder. Each milestone is a tests commit before its code commit. No dependency added.

## Checklist

| Line | Covering test or command |
| --- | --- |
| No `Notebooks`, `Notes` in sidebar, title, breadcrumb, help | `ledger_draw_tests.rs` page loop, title and breadcrumb tests; grep |
| Grade pills between type and status, none without a grade | `ledger_draw_tests.rs`, `ledger_tests.rs` (`graded`, `unset_grade`) |
| Six fields in order, filters | `views_tests.rs` (`each_page_has_the_fields_and_values_of_dec_0061`, `filter_notes` tests) |
| `views.toml` `notes`, `notebooks` alias, `level = ["high"]` refused | `saved_tests.rs` |
| `,` Settings, `0` inert, key line | `shell_tests.rs`, `ledger_tests.rs`, `settings_tests.rs` |
| Kind glyphs in Inbox and Home, distinct, one cell | `ledger_draw_tests.rs`, `icons_tests.rs` |
| N running counts live sessions, `status` unchanged | `place_tests.rs`, `pages_tests.rs`; code `snapshot.running.len()` |
| Done and abandoned apart, narrow counts line | `place_tests.rs`, `home_tests.rs` |
| Running now selectable, Enter, acts inert, reread | `home_tests.rs`; `act` returns none for `Origin::Session` (`app.rs:1115`) |
| Page keys over tickets, `0` leaves them, answer line | `shell_tests.rs`; `page_key` in `app.rs` |
| Stale words, docs row | greps, `docs/getting-started.md` diff read |
| `status`, `view --all` untouched | empty diff on their files and tests |
| fmt, clippy, full run | `notes/checks.md`, rerun partly above |

## What I tried to break

- Review focus, `notebooks` alias: read in `saved.rs` as Notes and written as `notes` (test passes).
- Selection on a Running now row refused by every act: `Origin::Session` returns no act at `app.rs:1115`.
- Page key while the answer line or a confirmation is open: those lines are read before `page_key` in `app.rs`, unchanged. The existing answer-line digit test passes.
- Steward session, two sessions on one mission: the count is `snapshot.running.len()` and Running now maps the same vector, so they agree by construction.
No input broke an invariant.

## Notes (not blocking)

- At 120 columns the longest Notes rows drop the type pill because `draw_list` drops the leftmost pill first; the coder says so and tests from 140 columns. The mission's line "each between the type pill and the status pill" is read literally false at 120 columns for those rows. Cheap fix in `draw_list`, pre-existing behaviour.
- The old-code failures were observed at each tests commit, not in a separate old-code worktree; the tests-first commit order is visible in the log.

## Notebook candidates

```markdown
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0117 review 1, note 1"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "d3e1f0e"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

On Notes at 120 columns, an acknowledged alert with a grade pill loses its type pill, because `draw_list` drops the leftmost pill first when the row is too wide. A human on a 120-column terminal sees a row with a grade and a status and no type.

A later mission would drop the status or scope pill first, or shorten the title; small.
```

## Notebook upkeep

No open note on a file this mission touched that I know of.
