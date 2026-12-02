# MIS-0090 fix round 1

Brief: `fix-brief-1.md`, item 1.1. Reviewed commit f9756e5. Done; nothing stopped on.

## What was wrong

`init`'s fetch forwards the refs the authority holds and then dropped the `Fetched` report, so a clone joining later was told nothing about tampered refs, boards that do not read back or unrestorable content, and its first `sync` had nothing left to forward.

## What changed

- `crates/minifactory-cli/src/sync.rs`: `flag_lines` (the tampered, board and content lines, in `sync`'s order) and `flags_json` (the three keys), `human_line` made `pub`. `sync`'s report calls `flag_lines`; its output is byte for byte as before (every existing `sync` test passes unchanged).
- `crates/minifactory-cli/src/init.rs`: keeps the `Fetched`, prints the flag lines after the project drive's lines (plain, and as `! …` warnings in the human form), and always gives `tampered`, `boards` and `contents` in the JSON (empty with no authority, after a failed fetch, bare, or when nothing was flagged). Exit codes are unchanged.
- `docs/getting-started.md`: the `init` paragraph and row.

## Tests (commit 501f5c1, written first)

All fail at 501f5c1's parent code, the same as f9756e5 for the sources (the five new or moved tests were run before the fix):
- `boundary::sync_reports_content_that_cannot_be_restored`: back in its original order; `init` of the joining clone prints the `content …DRV-0002 cannot be restored … image.png` line, and `init --json` on a third clone gives `contents` with that reference. Its other assertions stand. This is the one expectation that moved from `sync` to `init`.
- `init::init_reports_a_tampered_ref_its_fetch_forwarded` (plain line ending `minifactory log DEC-0001 shows its history`, JSON `tampered`, human `! tampered`).
- `init::init_reports_a_board_that_does_not_read_back_yet` (plain line, JSON `boards`).
- `init::init_with_nothing_flagged_says_nothing_of_it_and_gives_empty_lists` (authority, joining clone, none, bare; no flag line; five lines as before) and `init::a_failed_fetch_gives_empty_flag_lists`.
The other two moved tests (`sync_carries_a_drive…`, `logs::…`) are as at f9756e5.

## Siblings and side effects

- The three kinds each have a test. `diverged`, `refused`, `junk`, `fetched` and `dropped` stay out, as the brief says.
- Side effects checked: `sync` output (all `sync::`, `flow::`, `boundary::` tests pass unchanged); `init` line counts (the existing tests with 5 and 2 lines pass); a drive error path also reports the flags (`report_flags` is called there too).

## Commands

| Command | Result |
| --- | --- |
| `cargo test -p minifactory-cli --test cli init:: boundary:: sync:: logs::` | 78 passed |
| `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | cli unit 519; cli 916 passed, 1 ignored; model 676; store 401; doc tests 1 and 2; 0 failed |
| the same four sets as uid 65534 (`setpriv`, copied binary) | 78 passed |

## Not done

Nothing of the brief. Notebook candidates: none new.

## Commits since 57767dd

- 501f5c1 tests
- 0563883 fix
