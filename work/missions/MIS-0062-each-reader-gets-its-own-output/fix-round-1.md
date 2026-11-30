# MIS-0062 fix round 1

Brief: `fix-brief-1.md`, reviewed commit `f26b046`. Both items are done.

## Item 1.1: every line of the live screen is one terminal row

**What was wrong.** `Screen::draw_frame` moves the cursor up by the number of logical lines it drew. A tail line wider than the terminal takes several rows, and a `\r` or an escape sequence in the agent's output moves the cursor, so the next redraw erased too little and left a copy of the header behind.

**What changed** (`crates/minifactory-cli/src/live.rs`; `orchestrate.rs` needed no change, `render` cleans the title whatever fills the frame):
- `plain(text)`: removes escape sequences whole (CSI, OSC up to BEL or ST, any other `ESC x`), turns a tab into a space and drops every other control character. Applied to the id, the title, the meta line, the tail lines and the phase labels.
- `clip(line, columns)`: cuts a line to `columns` visible characters ending in `…`; the screen's own colour codes are kept whole, do not count, and a reset follows a cut.
- `render(frame, colour, columns)` clips every line it returns, so the cursor-up count equals the rows drawn. `Screen` reads the width from `crossterm::terminal::size()` (already a dependency), 80 when unreadable, and uses one column less than the terminal so a full row never leaves the cursor in the pending-wrap state.

**Tests** (`live.rs`, written first, commit `1f98158`, the four new tests fail with the `columns` argument accepted and ignored, which is the old behaviour): `no_drawn_line_is_wider_than_the_terminal` (300-character tail, 200-character title and meta, width 80, with colour), `a_tail_line_loses_its_control_characters_and_keeps_its_words` (`ESC[32m…ESC[0m`, `\r`, tab, BEL, an OSC window title, DEL), `a_title_with_control_characters_is_one_clean_line`, `a_narrow_terminal_still_gets_one_row_for_each_line` (width 20). The tests' `render` calls gained the `columns` argument: setup only, no assertion changed.

**Pty trial** (brief's recipe: `script -qfc` with `stty cols 80 rows 40`, a stand-in agent printing `printf '%0300d\n' 0` and `printf '\033[32mgreen\033[0m and a\rcarriage\n'` then sleeping 4 s; the typescript replayed through a small VT replay written for this, handling `ESC[nA`, `ESC[J`, `\r`, `\n`, wrapping at 80):
- at `f26b046` (built in a worktree outside the repository): 8 stale copies of `MIS-0001  Live screen` and `lane full · …` above the final `✓ coder` line;
- at `b798ff6`: one header, then `✓ coder SES-0001 5s`, `✓ reviewer SES-0002 0s`, `✓ merged MIS-0001 into master at 5bfa8ba  4s`.

**Siblings checked:** title, meta line, tail lines, phase labels and the id all go through `plain` and `clip` (tests cover title, meta and tail; labels and ids are short fixed words). The lines `finish` prints under the screen are not redrawn (the screen forgets them), so their width does not matter. **Side effect checked:** the existing `render` tests (frame layout, colour only for states, pending phases, stopped phase) still pass unchanged.

**Not done (brief's non-goals):** `TERM=dumb`, double-width characters counted as one column, terminal resize during a run.

## Item 1.2: `run` with `--launch` and none or several missions exits 2

**What was wrong.** `main.rs` returned a plain failure (exit 1) for `run MIS-0001 MIS-0002 --launch coder`.

**What changed.** `Failure::usage_error()` (code 2, `USAGE` in `failure.rs`), used by the `--launch` branch in `main.rs`. `failure.rs` is outside the brief's one-file scope (`main.rs`) by one small constructor; the alternative was a magic number in `main.rs`.

**Test** `exit_codes::launching_a_session_for_none_or_several_missions_is_a_usage_error_exit_2` (`exit_codes.rs`): `run MIS-0001 MIS-0002 --launch coder` and `run --launch coder` exit 2 with one stderr line, nothing on stdout, no ref written; the message for several ids names "exactly one mission"; the human form exits 2 too. It was seen failing at `f26b046` (exit 1 where 2 was expected) before the fix; it was committed together with the fix (`61e744b`), not before it. `run --launch coder` without an id was already 2 (clap) and is kept.

**Siblings:** none or several ids, both forms. **Side effect:** the one-mission `--launch` path is unchanged (the `run.rs` tests pass).

## Commands (final commit)

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: green on `b798ff6`: CLI binary 378 unit tests, CLI end-to-end 590 passed and 1 ignored, other crates 283, 277, 1, 2. The concurrency tests were not run several times in a row.

## Commits since `f26b046`

`61e744b` fix 1.2 (test and fix), `1f98158` tests of 1.1 (failing), `b798ff6` fix 1.1, and the commit of this file.

## Decisions

- The screen clips to the terminal width minus one, `render` itself to the width it is given: the unit tests hold the brief's "≤ width" at the exact width.
- A tab becomes one space, an escape sequence disappears: the stand-in for a control character is nothing or a space, not a visible symbol.

## Notebook candidates

- `Screen` redraws every 500 ms even when the frame is unchanged; a changed-only redraw would flicker less on slow terminals.
- `Failure::usage_error` could serve the other places that build a usage failure by hand, if any.
- A pty test needs `script` on the runner; the pty trial stays manual.
