# MIS-0062 report

Done, with two shortfalls left (below). Milestones 1 to 7 are built; milestones 4 and 5 now cover every command of the mission except the full-screen `view`.

Verified on the final commit (this report is committed with it): `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` green: CLI binary 374 unit tests, CLI end-to-end 589 passed and 1 ignored (26 of them new, in `tests/cli/forms_commands.rs`), other crates 283, 277, 1, 2. Not run: the concurrency tests several times in a row. The live screen was run through a pseudo-terminal (see below).

## What was built

- **M1** `form.rs`: `choose` (JSON with `--json`, else the `MINIFACTORY_FORM` hook, else human on a terminal with no `MINIFACTORY_ROLE`, plain otherwise) and `colour` (human only, off for a non-empty `NO_COLOR` or `TERM=dumb`). 9 unit tests. The hook is documented in a comment only.
- **M2** exit codes: `Failure` carries a code (1, or 3 with `.refused()`). Refused: `require_human`, `require_role`, `fits` in `run`, a malformed role marker, `question ask` run by the human or by a session of another role, and a drive's role rules (`drive save`, `restore`, `diff`, `notebook`). `tests/cli/exit_codes.rs`. The 124 case is the existing `run.rs` tests that assert `code, 124`.
- **M3** errors: human `✗ what` / reason / `→ fix` on stderr, plain one line as before, JSON flat object on stderr; warnings `! text` and `warning: text`. `tests/cli/errors.rs`.
- **M4/M5** plain keyword lines and the human form for: `status`, `show` (mission board and every other entity), `list`, `log`, `notebook`, and the gates (`decision`, `mission`, `milestone`, `review`, `fix`; the human line is `✓ …` plus `→ command`, made from the plain line by `ui::humanize`). `tests/cli/forms.rs`, including one colour test.
- **M6** `live.rs`: `render` (unit-tested) and `Screen` (redraw in place on stderr, every 500 ms, last 3 log lines). `orchestrate` draws it when the human form is on and stderr is a terminal; it then sets `MINIFACTORY_QUIET_AGENT` so the session's output goes to the log only. Otherwise one line per phase: `phase coder SES-0005 exited 0 252s`, then `merged …` or `stopped …` and `next …`. The plain lines are tested with the stand-in agents.
- **M7** `docs/getting-started.md`: the three forms, `NO_COLOR`, exit codes, "Reading Minifactory from an agent", changed examples.
- Role instructions quoted "the first line of show" for the drive: `coder.md`, `fixer.md`, `reviewer.md` now say the `drive` line.
- No dependency added: `IsTerminal` and plain ANSI were enough.

## Second session: what was added

- **M4/M5 for the remaining commands**, each in plain and human form, `tests/cli/forms_commands.rs` (26 tests, `NO_COLOR` set, layouts compared): `drive` (`create`, `save`, `restore`, `status`, `clean`, `caps`), the `unsent <authority>` / `next minifactory sync` lines every gate and write prints when an authority is set, `sync`, `merge`, `worktree`, `checks`, `agents`, `init`, `diff`, `search`, `view --all` without a terminal, `question ask`, `answer`. The keywords are in the table of "Reading Minifactory from an agent". Advisory lines are `note <text>`. `checks` and `merge` share one check line (`check <name> <result> <seconds>s [<detail>]`) and one evidence block (`output <log line>`, `log <path>`), in `checks.rs`.
- **`instructions`** prints the role's document as it is in both forms (ruling R7): it is the content, not a list of facts. A test checks both forms equal the embedded text.
- **`diff`** keeps the unified-diff lines (`@@`, space, `+`, `-`) without a keyword in both forms, under keyword heads `diff <id> <from> <to>` and `file <change> <path>` (ruling R8). The human form does not colour them: DEC-0041 colours only states.
- **One output layer for printing.** `output.rs` now holds the only writes to stdout and stderr outside the two exceptions below: `print` (a result, help, `logs --follow`, the JSON failure), `say` (one stderr line) and `progress` (one line of `run` and `orchestrate` as it happens). `orchestrate.rs` (`carrying`, the step lines), `main.rs` and `logs.rs` (`--follow`) call them. Remaining direct writes, on purpose: `live.rs` (the in-place redraw and its last line, which must erase what it drew) and the copy of an agent's own output to the terminal in `logs.rs` (`copy`, the plain form's session copy, a byte stream that must not wait for the layer). The `view` and `overview` full screens (out of scope) draw through crossterm.
- **The live screen on a pseudo-terminal** (`script -qfc`, a stand-in agent that prints one line per second for six seconds, Linux). Seen: the title and the `lane · difficulty · model` line; `● coder SES-0001 0:03 running` updated in place about twice a second, with the agent's last three lines dimmed under it; the agent's output does not reach the terminal otherwise (the quiet variable works); `○ checks` and `○ merge` below; at the end `✓ coder`, `✓ reviewer` and `✓ merged MIS-0001 into master at 4aac912  6s`. A stop shows `✗ run MIS-0001 stopped`, the reason and `→ minifactory show MIS-0001`; `orchestrate` shows the same screen per mission then `✓ MIS-0001 merged`. Ctrl-C (SIGINT to `run`) leaves a sane terminal. Fixed from what I saw: (a) the pending `○ checks` and `○ merge` disappeared once a phase ended, they stay now (`live::with_pending`, unit-tested); (b) the last line printed the full 40-character commit and no time, it prints 7 characters and the total as the spec says; (c) an interrupted or failed session was drawn with `✓`, it is `✗ coder SES-0001 3s interrupted` now (`PhaseState::Stopped`, unit-tested). Not automated: a pty test would need `script` on every runner; the redraw stays tested through `render`.
- Role instructions checked: none quotes a line of the commands changed here.

## Shortfalls that remain

1. **Plain list rows still drop the detail** (a drive's head and size, a session's host and times, a question's fields): the title must be last, so the detail has no place in the row without a field order decision. `show` and `--json` have them.
2. **Human `show` prints its field lines** (`touches: …`, `lane: …`) dimmed, not as a table.

## Rulings

- R1 `--json` > `MINIFACTORY_FORM` > detection.
- R2 JSON failure: stdout keeps `{"error":{"what","why","fix"}}` as today (the JSON form only adds); stderr also gets the flat `{"error": what, "why", "fix"}`. Field names are today's.
- R3 "An agent command run without its role": no write command refuses the human, as DEC-0010 says; `question ask` is the one that does, and it exits 3.
- R4 A drive's role rules and a malformed role marker exit 3; an ended session behind `question ask` stays 1.
- R5 The plain `status` item is `waits <id> <state> <what-it-waits-for-with-dashes> <title>`; a held mission adds `reason`; `next` is its hold's own command.
- R6 `run` and `orchestrate`, human form, stderr not a terminal: the plain form (the spec's "otherwise").
- R7 `instructions` is a document: identical in every form, so no keywords. Cost if wrong: an agent that wants keyword lines gets Markdown; it reads it as it always did.
- R8 `diff` hunk lines keep the unified format without a keyword. Cost if wrong: a parser needs the `file` lines to find where a hunk starts; they are there.
- R9 `merge`'s `merged, then interrupted:` first line is now `merged …` followed by an `interrupted` line, so `merged` always opens the result; the human form says `! interrupted after the base moved`.

## Tests changed

Second session, assertions changed because the plain line changed, none weakened: `agents`, `caps`, `checks`, `clean`, `diff`, `drive`, `init`, `merge`, `orchestrate` (push lines), `overview`, `run` (worktree line), `search`, `sync` (`unsent`), `worktree`, and the unit tests of `diff` and `checks`. `is_note` in `common.rs` now ignores `unsent ` and `note ` lines. The 26 new tests were written after the code of the same batch, in one commit, so they were not seen to fail on the old code; they compare whole outputs, and the old code printed the old text.

First session, assertions changed because the output changed, none weakened: refusals now assert code 3 (`assert_one_line_refusal`, new); warnings `warning: `; show, list, log, status, sessions, questions, caps, drive, create, notebook and run/orchestrate line formats; the three `view` tests (first lines of a command's output). `is_note` in `common.rs` now ignores `next ` lines.

## Notebook candidates

- `view` should take the human form and `ui` helpers (next mission); its row text still comes from `Waiting::line`.
- `start_session` repeats what `latest_session` does.
