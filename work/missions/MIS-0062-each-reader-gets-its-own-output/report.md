# MIS-0062 report

Partly done. Milestones 1, 2, 3, 6 (human screen and plain lines) and 7 are built; milestones 4 and 5 cover the commands listed below, not every command. The rest is a shortfall, named here.

Verified on the code of the commit that holds this report: `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` green (CLI binary 372 unit tests, CLI end-to-end 563 passed and 1 ignored, other crates 283, 277, 1, 2). Not run: the concurrency tests several times in a row, and any run on a real terminal.

## What was built

- **M1** `form.rs`: `choose` (JSON with `--json`, else the `MINIFACTORY_FORM` hook, else human on a terminal with no `MINIFACTORY_ROLE`, plain otherwise) and `colour` (human only, off for a non-empty `NO_COLOR` or `TERM=dumb`). 9 unit tests. The hook is documented in a comment only.
- **M2** exit codes: `Failure` carries a code (1, or 3 with `.refused()`). Refused: `require_human`, `require_role`, `fits` in `run`, a malformed role marker, `question ask` run by the human or by a session of another role, and a drive's role rules (`drive save`, `restore`, `diff`, `notebook`). `tests/cli/exit_codes.rs`. The 124 case is the existing `run.rs` tests that assert `code, 124`.
- **M3** errors: human `✗ what` / reason / `→ fix` on stderr, plain one line as before, JSON flat object on stderr; warnings `! text` and `warning: text`. `tests/cli/errors.rs`.
- **M4/M5** plain keyword lines and the human form for: `status`, `show` (mission board and every other entity), `list`, `log`, `notebook`, and the gates (`decision`, `mission`, `milestone`, `review`, `fix`; the human line is `✓ …` plus `→ command`, made from the plain line by `ui::humanize`). `tests/cli/forms.rs`, including one colour test.
- **M6** `live.rs`: `render` (unit-tested) and `Screen` (redraw in place on stderr, every 500 ms, last 3 log lines). `orchestrate` draws it when the human form is on and stderr is a terminal; it then sets `MINIFACTORY_QUIET_AGENT` so the session's output goes to the log only. Otherwise one line per phase: `phase coder SES-0005 exited 0 252s`, then `merged …` or `stopped …` and `next …`. The plain lines are tested with the stand-in agents.
- **M7** `docs/getting-started.md`: the three forms, `NO_COLOR`, exit codes, "Reading Minifactory from an agent", changed examples.
- Role instructions quoted "the first line of show" for the drive: `coder.md`, `fixer.md`, `reviewer.md` now say the `drive` line.
- No dependency added: `IsTerminal` and plain ANSI were enough.

## Shortfalls

1. **M4/M5 not done for** `drive`, `sync`, `merge` (its first line already begins `merged`), `worktree`, `checks`, `agents`, `init`, `diff`, `search`, `instructions`, `overview` (`view --all`), `question ask` and `answer`. They print their old text in both forms. The guide says so.
2. **Plain list rows drop the detail** (a drive's head and size, a session's host and times, a question's fields): the free text must be last. `show` and `--json` have them.
3. **The live screen was not tested through a terminal.** Only `render` is tested; `Screen`, `redraw` and the quiet variable are wired but unseen on a pty. `view` still shows its own words (its tests were adjusted to the new first lines, nothing else of it changed).
4. **Checklist, println**: no `println!`/`eprintln!` remains outside tests. Direct writes to stdout remain in `orchestrate.rs` (`say`, `carrying`) and in `main.rs` (`print`, `say`), and to stderr in `live.rs` (the redraw), `output.rs` and `logs.rs` (`warn_now`, the session copy). Not one output layer for the progress lines.
5. Human `show` prints its field lines (`touches: …`, `lane: …`) dimmed as before, not as a table.

## Rulings

- R1 `--json` > `MINIFACTORY_FORM` > detection.
- R2 JSON failure: stdout keeps `{"error":{"what","why","fix"}}` as today (the JSON form only adds); stderr also gets the flat `{"error": what, "why", "fix"}`. Field names are today's.
- R3 "An agent command run without its role": no write command refuses the human, as DEC-0010 says; `question ask` is the one that does, and it exits 3.
- R4 A drive's role rules and a malformed role marker exit 3; an ended session behind `question ask` stays 1.
- R5 The plain `status` item is `waits <id> <state> <what-it-waits-for-with-dashes> <title>`; a held mission adds `reason`; `next` is its hold's own command.
- R6 `run` and `orchestrate`, human form, stderr not a terminal: the plain form (the spec's "otherwise").

## Tests changed

Assertions changed because the output changed, none weakened: refusals now assert code 3 (`assert_one_line_refusal`, new); warnings `warning: `; show, list, log, status, sessions, questions, caps, drive, create, notebook and run/orchestrate line formats; the three `view` tests (first lines of a command's output). `is_note` in `common.rs` now ignores `next ` lines.

## Notebook candidates

- `view` should take the human form and `ui` helpers (next mission); its row text still comes from `Waiting::line`.
- Finish M4/M5 for the commands of shortfall 1.
- `start_session` repeats what `latest_session` does.
