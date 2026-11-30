# Review 2, MIS-0062

- Reviewed head: `c03c4ee` (fix round 1 on `f26b046`; code at `b798ff6`).
- Standard: `fix-brief-1.md`.
- Verdict: **valid**. Blocking findings: none. Chores: none.

## Items

| Item | Proof of done at `c03c4ee` | Verdict |
| --- | --- | --- |
| 1.1 every drawn line of the live screen is one terminal row | The brief's pty trial, replayed by me: `script -qfc "stty cols 80 rows 40; minifactory run MIS-0001"`, a stand-in agent printing four lines, a 300-character line, `\e[32mgreen\e[0m and a\rcarriage\tx\e]0;title\a!`, a line on stderr, and a mission title over 80 characters. Replayed through the same VT emulator as review 1: **one** header (`MIS-0001  A very long mission title … eighty colu…`), then `✓ coder SES-0001 8s`, `○ checks`, `○ merge` and the stop. The last running frame: every line ≤ 79 visible characters, the tail line reads `green and acarriage x!` with no control character, the window-title sequence gone. At `f26b046` the same trial left five copies of the header (review 1). The four new `live::tests` fail at `1f98158` (tests commit, `columns` accepted and ignored: 4 failed, 6 passed) and pass at the head. | fixed |
| 1.2 `run --launch` with none or several missions exits 2 | `minifactory run MIS-0001 MIS-0002 --launch coder` → `minifactory: cannot launch a session: it takes exactly one mission; fix: …`, exit 2 (exit 1 at `f26b046`, review 1). `exit_codes::launching_a_session_for_none_or_several_missions_is_a_usage_error_exit_2` passes (several ids, no id, human form, no ref written). It was committed with its fix, not before; the fixer says it was seen failing first, and the binary of `f26b046` gives 1 on the same input. | fixed |

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: cli unit 378, `tests/cli` 590 (1 ignored), model 283, store 277, doc 1 + 2 |
| Runner output of that run | 118,773 bytes in all, longest line 140 characters |

## Fix diff

- Commits since `f26b046`: `8e59422` (review 1, mine), `61e744b` (1.2 test and fix), `1f98158` (1.1 tests), `b798ff6` (1.1 fix), `c03c4ee` (fix-round-1.md).
- Files: `live.rs`, `main.rs`, `exit_codes.rs`, inside their items' scope; and `failure.rs` (a `usage_error` constructor and a `USAGE` constant), outside item 1.2's listed scope but inside the mission's `touches`, said in the round's report, and the alternative was a bare `2` in `main.rs`. Not blocking.
- Assertions: the only removed lines in tests are the old two-argument `render(…)` calls, now with `columns`; no assertion changed.
- Read the new code: `plain` drops CSI, OSC (BEL or ST) and other escapes whole, maps tab to a space, drops other control characters (C1 included, `char::is_control`); `clip` keeps the screen's own SGR codes whole and resets after a cut; `Screen` uses `crossterm::terminal::size()` minus one column (no pending wrap), 80 when unreadable. No unwrap outside tests. Nothing new found that passes the blocking tests.

## Notebook candidates

The five notes of `review.md` stand (plain `list` detail, human `show` fields, `TERM=dumb` redraw, malformed identifier exit code, `ui::mark` on state words), with the coder's two. From this round, from the fixer, carried as is:

- `Screen` redraws every 500 ms even when the frame is unchanged; redrawing only on change would flicker less on a slow terminal.
- Characters of double width (CJK, emoji) count as one column in `clip`, so such a tail line can still wrap (brief non-goal).
- The pty trial is manual: a test would need `script` on the runner.

## Notebook upkeep

No notebook drive in this repository; nothing to update.
