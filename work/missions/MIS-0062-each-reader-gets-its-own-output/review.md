# Review, MIS-0062

- Reviewed head: `f26b046` (base `0ad17ff`, 11 commits, two coder sessions).
- Verdict: **not valid**. Fix brief: `fix-brief-1.md` (two items).
- Blocking findings: 2. Chores: none.

## Blocking findings

1. **The live screen of `run` and `orchestrate` is not redrawn in place once a drawn line is wider than the terminal or holds a control character.** Milestone 6: "one line per phase …, the running one updated in place; under it the last 3 lines of the session log". `live::Screen::draw_frame` moves the cursor up by the number of *logical* lines it wrote (`ESC[<n>A ESC[J`), and `render` writes the session log's last lines (and the title) as they are: a line longer than the terminal wraps onto several rows, and a `\r` or an escape sequence from the agent moves the cursor itself. Each redraw then leaves the top rows of the previous one behind. Reproduced on a pseudo-terminal (`script -qfc`, `stty cols 80`, stand-in agent that prints a 300-character line and a line with an ANSI colour and a `\r`), the transcript replayed through a small VT emulator (wrap at 80, CR, LF, `ESC[nA`, `ESC[J`):

   ```
   MIS-0001  Live screen trial
   lane full · difficulty medium · model sonnet
   MIS-0001  Live screen trial
   lane full · difficulty medium · model sonnet
   … (five stale copies of the header, one per redraw)
     ✓ coder   SES-0001  8s
   ```

   Actor: normal use. A real agent (Claude in print mode) writes prose paragraphs far wider than 80 columns, and tools it runs print colours and `\r` progress; a long mission title does the same to the header. In scope: `live.rs` is new, the fix is inside `touches`.

2. **`run <MIS> <MIS> --launch <role>` is a usage error that exits 1.** Milestone 2: "`2` usage". `main.rs` returns `Failure::new("cannot launch a session", "it takes exactly one mission", …)`, code 1, while the same kind of count error on `--step` exits 2:

   ```
   $ minifactory run MIS-0001 MIS-0002 --launch coder; echo $?
   minifactory: cannot launch a session: it takes exactly one mission; fix: minifactory run <MIS-ID> --step
   1
   $ minifactory run MIS-0001 MIS-0002 --step; echo $?
   minifactory: invalid command line: --step takes exactly one MIS-ID; fix: minifactory --help
   2
   ```

   Actor: the human (a typo, or a script that passes a list). In scope: the mission's milestone 2 maps the exit codes and touched this `match` in `main.rs`. Cheap.

## The coder's shortfalls and rulings

| Point | Ruling |
| --- | --- |
| Shortfall 1: plain `list` rows drop the detail (session host and times, drive head and size) | Not blocking. No line of the mission asks a `list` row to carry them; milestone 4 asks for one fact per line with the free text last, and `show` and `--json` keep them; the human `list` keeps them too (checked). But it is a loss for an agent (`list sessions` at the base printed host, start, heartbeat, end and code), and three assertions on it were removed while the report says none was weakened (`sessions.rs`: `line.contains(host)` twice, and `a_board_without_sessions_says_so` now asserts an absence instead of `sessions: none`). Note 1, for the human. |
| Shortfall 2: human `show` prints its fields as dimmed `key: value` lines, not a table | Not blocking. Milestone 5 asks for identifiers in their own column, secondary text dimmed, no boxes: the fields are secondary text, the milestone and session rows have their columns (seen). The prototype could not be opened here. Note 2. |
| R1–R4, R6, R9 | Accepted: they fill gaps the mission leaves, with the stricter reading where the cost differs. |
| R2 (JSON failure on stdout and stderr) | Accepted: the mission says "keep its field names if they differ and say so"; done and said. |
| R5 (`waits <id> <state> <what-with-dashes> <title>`) | Accepted; the title stays last. |
| R7 (`instructions` identical in every form), R8 (diff hunks without keyword) | Accepted: both are documents with their own format, and the guide says so. |
| A `println!` left in `session.rs:1235` | A child-process test helper under `#[cfg(test)]`; not output of a command. |

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: cli unit 374, `tests/cli` 589 (1 ignored), model 283, store 277, doc 1 + 2; 0 failed |
| Size of what the test run wrote to the runner's stdout and stderr | 117,639 + 5,461 bytes, longest line 140 characters; one stray line on stderr (`warning: cannot write the session log /tmp/…/s.log: File exists`, from a `logs` unit test). Holds. |
| New tests (`exit_codes`, `errors`, `forms`, `forms_commands`, with `common.rs` and `main.rs` of the head) on the base `0ad17ff`, own worktree and build dir | 45 of 51 fail. The 6 that pass check what did not change: `done_exits_0`, `a_failure_exits_1`, `wrong_usage_exits_2`, `the_plain_form_is_the_one_line_of_today`, the notebook's missing-drive line, `instructions_is_the_same_document_in_every_form`. |
| Tests commits `f9a9802`, `f2b395d`, `cargo test --no-run`, own build dir | both compile |
| `race::` and store `lock:: allocate:: append:: group::`, five runs | 5 + 39 passed each run; 56, 44, 45, 45, 46 s |

## Checklist

| Line | Covering test or check | Holds |
| --- | --- | --- |
| M1 the reader, once; `NO_COLOR`, `TERM=dumb` | `form::tests` (9: JSON wins, terminal without role is human, pipe and role are plain, hook forces each form, unknown hook ignored, non-empty `NO_COLOR` and `dumb` turn colour off, empty `NO_COLOR` keeps it); on a pty, `NO_COLOR=1` and `TERM=dumb` gave 0 colour codes | yes |
| M2 exit codes | `exit_codes.rs` (one per code and per refusal kind), `run.rs` (124); sweep of every human gate and role step as `coder`, `reviewer`, `author` and a bogus marker: all 3; `question ask` by the human: 3 | **No** for usage: finding 2 |
| M3 errors in each form, warnings | `errors.rs` (plain, human, colour, JSON flat + nested, usage error per form, refusal in three parts) | yes |
| M4 plain form, keyword lines, guide section | `forms.rs`, `forms_commands.rs` (whole outputs compared), changed tests; sample run of `status`, `show` (mission, session, decision), `list`, `log`: every line starts with a lowercase keyword, no glyph, no padding. The guide table matches what I saw | yes (notes 1, 4) |
| M5 human form | `forms.rs` (layouts with `NO_COLOR=1`, one colour test), `forms_commands.rs` | yes (note 2) |
| M6 live screen; plain lines; agent output in the log | `live::tests` (render), plain lines with stand-in agents in `orchestrate.rs`/`run.rs` tests; on a pty: phases, three dimmed lines, `○ checks`/`○ merge`, stop with `→`; agent output not on the terminal and all of it in `SES-0001.log` (`logs SES-0001`); piped: agent output still copied, then `phase coder SES-0004 exited 0 8s`, `stopped …`, `next …` | **No**: finding 1 |
| M7 guide | read | yes |
| No `println!`/`eprintln!` outside the layer | grep: `output.rs`, `live.rs` (redraw), `logs.rs` (`copy`), as the report says | yes |
| Exhaustive matches, no unwrap outside tests | grep of the diff: no unwrap, expect, panic or `let _ =`; the `_` arms match strings or slices, not project enums (note 5) | yes |
| fmt, clippy, test | above | yes |
| No large output to the runner | above | yes |
| `report.md` | present | yes |

## What I tried to break

- **Refusals.** Every `require_human`, `owned_by` and the marker check, through the binary, as each wrong role: all exit 3 with the three-part message. `--launch` of a role whose turn it is not: 3. An ended session behind `question ask` (R4): 1, as ruled. Held.
- **Usage.** Unknown option, unknown command, bad `list` kind, `--lines abc`, `--timeout 0`, `--step` with two ids: 2. `--launch` with two ids: 1 (finding 2). `show nonsense`: 1 (note 4).
- **Live screen.** Long line, ANSI colour and `\r` in the agent's output on an 80-column pty: broken (finding 1). `NO_COLOR=1`: same layout, no colour. `TERM=dumb`: no colour, but the cursor-up sequences are still sent (note 3).
- **Agent output.** Human form on a pty: nothing of the agent reaches the terminal outside the three dimmed lines, all of it is in the log. Plain form: copied as before.
- **Bypass of the layer.** Read `Failure::from_error`: a refusal keeps its code because every `require_*` result is returned with `?`, never wrapped. No caller adds context to one.

## Process checks

- Tests before code: M1 (`f9a9802`) and M2 (`f2b395d`) yes. M3, M4, M5, the second session's 26 tests: written with or after the code, as the report says; run on the base above, 45 of 51 fail.
- `touches`: every changed file is inside, plus the mission folder's `report.md` and `notes/contract.md`.
- Dependencies: none added.
- Assertions: the changed tests follow the new lines; three were dropped with the plain `list` detail (note 1). The report's "none weakened" is not quite true for those.
- Role instructions: `coder.md`, `fixer.md`, `reviewer.md` now point at the `drive` line of `show`, which is there. `reviewer.md:91` (`list drives` to find the notebook) works with the plain row. No other quoted output line changed.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0062 review 1, note 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "f26b046"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The plain `list` rows lost their detail: `list sessions` printed host, start, heartbeat, end and exit code at `0ad17ff`, it prints `session SES-0001 ended coder on MIS-0001` at `f26b046`; `list drives` lost head, files and bytes. The human `list` keeps them. Three test assertions went with it (`sessions.rs`). An agent now needs one `show` per row.

A field order for list rows with the title last (e.g. `session <id> <state> <role> <mission> <host> <started> <ended> <code> <title>`), decided by the human since the plain form changes only with a decision; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0062 review 1, note 2"
file = "crates/minifactory-cli/src/read.rs"
commit = "f26b046"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Human `show` of a mission prints its fields as dimmed `touches: …` and `lane: full, difficulty: medium, model: sonnet` lines, not in columns like the milestone and session rows.

Align the fields as a two-column block when the full-screen `view` mission sets the look; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0062 review 1, note 3"
file = "crates/minifactory-cli/src/live.rs"
commit = "f26b046"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

With `TERM=dumb` on a terminal, `run` draws the live screen with `ESC[<n>A ESC[J`, which a dumb terminal does not understand (16 cursor-up sequences in a 10 s run). Colour is off as the mission asks; the mission says nothing about the redraw.

Treat `TERM=dumb` as no live screen (the plain per-phase lines); one condition in `live::enabled`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0062 review 1, note 4"
file = "crates/minifactory-cli/src/main.rs"
commit = "f26b046"
kind = "question"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A malformed identifier (`minifactory show nonsense`) exits 1, `cannot read identifier "nonsense": … expected a known prefix`. DEC-0041's `2` is "wrong usage"; whether a value clap accepts but the command cannot parse is usage is not said. Same for the notebook's missing-drive line (`no drive named notebook; …`), on stdout, whose keyword `no` is not in the guide's table.

The human says whether identifier parse errors exit 2; then one mapping in `Failure` and one table row.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0062 review 1, note 5"
file = "crates/minifactory-cli/src/ui.rs"
commit = "f26b046"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`ui::mark` gives a state's glyph and colour by matching the state *word*, with `_ => ("○", None)`: a new state variant added to the model gets `○` without colour and no compiler error, where CLAUDE.md wants an exhaustive match. Same for `ui::kind_word` and `status.rs` (`_ => match state_text()`).

Derive the glyph from the model's state enums with exhaustive matches; medium, touches every `Row` producer.
```

From the coder's report, carried as is: `view` should take the human form and the `ui` helpers (its rows still come from `Waiting::line`); `orchestrate::start_session`/`latest_session` repeat what `run` already knows about the session it started.

## Notebook upkeep

No notebook drive in this repository (DEC-0001: missions are plain files); no open note on the touched files to update.
