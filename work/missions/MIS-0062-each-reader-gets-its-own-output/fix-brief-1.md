# Fix brief 1, MIS-0062

- Mission: MIS-0062. Reviewed commit: `f26b046`. Round 1 of 3.
- Items, in working order: 1.1, 1.2.
- Everything not listed here is a note in `review.md` and is not to be touched in this round.
- Keep every existing assertion.

### Item 1.1: Keep every drawn line of the live screen on one terminal row

- **Blocks because:** milestone 6, "one line per phase …, the running one updated in place; under it the last 3 lines of the session log", is false: a drawn line wider than the terminal, or one holding a control character, breaks the in-place redraw.
- **Evidence:** at `f26b046`, `script -qfc "stty cols 80 rows 40; minifactory run MIS-0001"` with a stand-in agent that prints `printf '%0300d\n' 0` and `printf '\033[32mgreen\033[0m and a\rcarriage\n'`, then sleeps. `Screen::draw_frame` moves up `ESC[9A` (9 logical lines) while the 300-character tail line took 4 rows; replayed through a VT emulator, the header `MIS-0001  Live screen trial` / `lane full · difficulty medium · model sonnet` is left behind once per redraw (five stale copies above the final `✓ coder SES-0001 8s`). The `\r` and the agent's own SGR codes are written to the terminal as they are.
- **Actor:** normal use: a real agent writes paragraphs wider than the terminal, tools it runs print colours and `\r` progress; a mission title can be longer than the terminal.
- **Expected:** every line `render` produces for the screen occupies exactly one terminal row, whatever the session log, the mission title or the meta line hold: control characters of the log lines (C0 including `\r` and `\t`, `ESC` and the sequences it starts, DEL) are removed or replaced by a visible stand-in, and each drawn line is cut to the terminal's width in characters (an ellipsis is fine), so the cursor-up count always equals the rows drawn.
- **Scope:** `crates/minifactory-cli/src/live.rs`, `crates/minifactory-cli/src/orchestrate.rs` (where the frame is filled). Suggestion: `render` takes a width; `Screen` reads it from `crossterm::terminal::size()` (crossterm is already a dependency), with a fallback of 80.
- **Proof of done:** unit tests on `render` (or the function that prepares a line), written first, failing at `f26b046`: a tail line of 300 characters at width 80 gives lines all ≤ 80 characters; a tail line with `\r`, a tab, `ESC[32m…ESC[0m` and a BEL gives a line without any control character except the screen's own colour codes; a title longer than the width is cut; the count of lines equals the count drawn. The next reviewer reruns the pty trial above and replays it: one header only.
- **Non-goals:** the redraw on `TERM=dumb` (note 3); characters of double width (CJK, emoji) counted as one column; terminal resize during a run.
- **Depends on:** none.

### Item 1.2: Exit 2 when `run --launch` gets more than one mission

- **Blocks because:** milestone 2, "`2` usage", is false for `run <MIS> <MIS> --launch <role>`.
- **Evidence:** at `f26b046`:

  ```
  $ minifactory run MIS-0001 MIS-0002 --launch coder; echo $?
  minifactory: cannot launch a session: it takes exactly one mission; fix: minifactory run <MIS-ID> --step
  1
  ```

  while `run MIS-0001 MIS-0002 --step` exits 2.
- **Actor:** the human, a typo or a script that passes a list of missions.
- **Expected:** `run` with `--launch` and zero or several ids exits 2 with the usage error of the reader's form, like `--step` with several ids.
- **Scope:** `crates/minifactory-cli/src/main.rs`, `crates/minifactory-cli/tests/cli/exit_codes.rs`.
- **Proof of done:** a test in `exit_codes.rs`, written first, failing at `f26b046`: `run MIS-0001 MIS-0002 --launch coder` exits 2 (and nothing is launched). Then `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- **Non-goals:** a malformed identifier as a usage error (note 4).
- **Depends on:** none.
