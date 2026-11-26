# MIS-0038 report

Complete: 12 of 12 checklist lines covered; format, lint and tests pass on the commit that carries this report (see "Commands"). One mission file needed a ruling outside what the mission spelled out: `read.rs` is not in `touches` (ruling 2).

## What was built

**Milestone 1, the screen model.** `view/model.rs` holds `Snapshot` (header, running sessions, waiting items, queued missions, finished missions), `read(store, now)`, `items(snapshot, section, now)` (rows as text, each with the id Enter opens), `Selection` (`up`, `down`, `tab`, `settle`) and `detail(id)`. Each section reuses the reading of the command it mirrors: `inbox::gather` and `Waiting::line` (split out of `inbox::run`, whose output is unchanged), `orchestrate::queue_of` and `questions_of` (now `pub(crate)`), `run::sessions` (now `pub(crate)`) filtered on `SessionState::Running | Stale`, and `run::turn` for the turn of a queued mission. `detail` is the output of `read::board` for `MIS-` ids and of `read::show` for anything else.

**Milestone 2, the screen and the keys.** `view/app.rs` holds `Action`, the key mapping (`action`), `App` (selection, open detail, `handle`, `refresh`, `acts`). `view/draw.rs` draws a header, four sections and a footer with ratatui. `view.rs` holds `scoped` (alternate screen and raw mode, always given back), `leave`, `event_loop` generic over the backend and an `Input`, the panic hook, and `run`. `cli.rs` and `main.rs` gain the `view` command.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Waiting = `inbox --json`, in its order; Queued = the queue, in its order | `view/tests.rs`: `waiting_is_the_inbox_in_its_order_and_its_words`, `queued_is_the_queue_of_orchestrate_in_its_order_with_state_round_and_turn` | open question, held, draft (waiting); review and done (queued); each row equals the line of `inbox` text | failed on the empty stub (commit 87db32a), pass on 90d0968 |
| Running (running and stale, mission, role, host, age, silence); Recently done (ten, newest first) | `running_lists_the_running_and_the_stale_session_and_not_the_ended_one`, `age_and_silence_follow_the_clock_given`, `recently_done_has_the_done_mission_and_at_most_ten_newest_first` | running, stale, ended (excluded); clock moved; 12 done missions cut to 10, newest first | same |
| Enter on a mission shows `board`, on a question `show`; Esc goes back | `view/screen_tests.rs`: `enter_opens_the_detail_of_a_question_with_show_and_esc_goes_back`, `enter_on_a_mission_shows_the_text_of_board`; `view/tests.rs`: `the_detail_of_a_mission_is_the_text_of_board_and_of_a_question_the_text_of_show` | question, queued mission; back restores the list and the selection | failed on the inert stub (f9217ab) |
| Up, down, Tab move the selection | `down_then_tab_move_the_mark`; `the_selection_moves_within_a_section_and_wraps`, `tab_moves_to_the_next_section_and_wraps_past_the_last`, `tab_skips_empty_sections_and_settle_keeps_the_selection_inside`; `each_key_asks_for_its_action_and_nothing_else_is_bound` | up wrapping, down wrapping, Tab wrapping, empty sections, key release ignored | same |
| A question asked between two reads appears after `r` or the next read | `a_question_asked_between_two_reads_appears_on_the_next_one`, `the_loop_reads_again_when_the_wait_runs_out_and_on_r` | not shown before the reading, shown after; reads on timeout and on `r`, not on a resize | same |
| Terminal restored after `q`, Ctrl-C, a store error and a panic | `the_terminal_is_restored_after_a_result_an_error_and_a_panic`, `leave_writes_what_puts_the_terminal_back`, `ctrl_c_ends_the_loop`, `q_and_ctrl_c_quit_and_r_asks_for_a_reading`, `an_error_from_the_store_ends_the_loop_with_that_error` | result, error, panic (which goes on after the restore); the panic hook is `run()` in `view.rs`: it disables raw mode and writes `leave` before calling the previous hook | `ctrl_c_ends_the_loop` already passed on the inert stub (it guards behaviour); the others failed |
| `view` with stdout not a terminal refuses in one line naming `minifactory inbox`, exit 1 | `tests/cli/view.rs`: `view_without_a_terminal_refuses_in_one_line_naming_the_commands_that_work` (also with `--json`), `view_refuses_before_it_reads_the_store` | pipe, `--json`, outside any repository | failed on the stub (exit 0) |
| `view` writes nothing to the store | `a_scripted_session_of_keys_writes_nothing_to_the_store` (refs byte-identical across ten keys including Enter, Esc, `r`) | all refs of the repository | passes on the stub too: it guards behaviour the stub also has; the code only reads (`list`, `read`, `written_at`, `workdir`) |
| `inbox` and `orchestrate` as before | their existing tests, assertions unchanged | n/a | `git diff 9c2462b -- crates/minifactory-cli/tests` touches only `tests/cli/main.rs` (module line) and adds `tests/cli/view.rs`; all pass |
| Only `ratatui` and `crossterm` are new, MIT, each with its reason | `crates/minifactory-cli/Cargo.toml` diff | n/a | below |
| fmt, clippy, tests; `view` tests five times | commands below | n/a | below |
| This report maps each line | this table | n/a | n/a |

**Dependencies.** `ratatui 0.30.2` (default features off, `crossterm` feature) and `crossterm 0.29.0`, both MIT. They pull `ratatui-core`, `ratatui-widgets`, `ratatui-crossterm` (all MIT) and their dependencies. `cargo metadata` for the Linux target lists 198 crates with no GPL, AGPL or LGPL licence and none without a licence field (MIT OR Apache-2.0 for 135, MIT for 29, plus Apache-2.0, Unlicense, Zlib, Unicode-3.0 combinations). One copy of `crossterm` is in the tree (`cargo tree -i crossterm`). Cargo.lock lost 872 lines against the first `cargo add` because default features were turned off.

## Commands on the final commit

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | unit 191, `tests/cli` 356 (1 ignored, as before), model 247; 0 failed |
| `cargo test -p minifactory-cli view` x5 | 5 of 5 runs: 25 unit tests and 16 end-to-end tests pass each time, 0 failed |
| pty run of the binary, 30x100 | drew header, four sections and footer; entered and left the alternate screen; showed the cursor; exit 0 after `q` and after Ctrl-C |

## Tests that changed

- `view/tests.rs`, `tab_skips_empty_sections_...`: between the tests commit and the code commit the fixture changed from one done mission to one draft, because a done mission is also in the orchestrator's queue (so Queued is not empty). The assertions are of the same kind, not weaker.
- `view/screen_tests.rs`, `drawn()`: the test backend went from 110x36 to 200x40 so no fixture row wraps. Setup only.
- No test that existed at the base was changed.

## Rulings

1. **Selection.** Up and down move inside a section and wrap; Tab goes to the first row of the next section that has one and wraps. Why: DEC-0027 gives Up/Down for the selection and Tab for sections. If wrong: `Selection` in `view/model.rs`.
2. **Detail through `read::board` and `read::show`.** `read.rs` is not in `touches`, and both open the repository of the current directory. `detail` calls them as they are, so the view is the same text as the commands. Cost: unit tests that open a detail change the process directory under a lock (`Fixture::here`). A refactor of `read.rs` to take a store would remove that; it needs a mission that touches `read.rs`.
3. **Done is also queued.** A `done` mission whose merge is not made is in the queue (`queue::carried`), so it shows in Queued and in Recently done. The view mirrors the queue.
4. **Recently done order.** By the commit time of the mission's head (`Store::written_at`, as the inbox uses for "since"); the higher number first on equal times. Cost if wrong: a mission whose last event is not its head commit sorts by the head.
5. **A store error ends the view** after the terminal is restored, with the failure on one line. The alternative is to keep the last reading and show the error.
6. **Open detail scrolls** with up and down; nothing else is bound there.
7. **The detail names the act's command** (answer, accept, reject, ready, release, resolve), as DEC-0027 says the detail screen does. Not in the checklist; covered by the question detail test.
8. **Header.** Repository directory name, the branch checked out (`git rev-parse --abbrev-ref HEAD`, `-` when unavailable), the time of the last reading in UTC.

## Assumptions that turned out false

I assumed Queued would be empty in a store with only a done mission. It is not (ruling 3).

## Not done, and why

- The contract of each milestone was not written before the code, as the implement-mission skill asks. The checklist lines and variants above were worked from the mission directly; `notes/` holds the rulings and commits.
- The old-code run: no test guards a fix, so none was needed.

## Notebook candidates

- `crates/minifactory-cli/src/read.rs`: `board` and `show` are bound to the current directory; a variant taking a `&Store` would let any view or test avoid changing directory (ruling 2).
- `crates/minifactory-cli/src/view/model.rs`, `read()`: it reads every mission up to three times (queue, inbox, done); NB-0099 already tracks reads that grow with history.
