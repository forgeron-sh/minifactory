# MIS-0040 report

Complete: 13 of 13 checklist lines covered; format, lint and tests pass on 75e3c10 (the report and notes commits change no code).

## What was built

**Milestone 1.** `view/act.rs` holds `Act` (answer, ready, accept, reject, release, resolve, hold). `Act::command()` is the command line it equals, with the text quoted as one shell word. `Act::run(store, actor)` calls `question::answer_in`, `mission::ready_in`, `decision::accept_in`, `decision::reject_in`, `mission::release_in`, `mission::resolve_in` and `mission::hold_in`. Those are the commands' own functions, split in the first commit. Each command calls the same core after its own gate, parse and check, in the same order as before. A hold gives `minifactory mission release <MIS-ID>` as its next command. `view/app.rs` gains `Mode` (browse, input line, confirmation), `Kind` (what an item is, with its keys), `App::press` (keys), `App::keys`, `commands` and `outside`. `Flow::Carry(act)` leaves the loop to carry out. `view.rs` gains the `World` trait (read, carry, raised), which the loop uses instead of a closure. `model.rs` reads the proposed answers of open questions and the inbox strays.

**Milestone 2.** `draw.rs` draws the input, confirmation and result line above a footer. The footer holds the keys of the selected item, `read-only`, the stray count and the keys of the screen. The detail lists the keys with the commands they equal, and the commands kept outside (`orchestrate`, `run`, `merge`) for a queued mission. `view --read-only` is a flag in `cli.rs`. `run` holds a `session::Watch` from before the screen is taken to after it is given back. `Keys` waits in slices of at most 250 ms (`POLL_SLICE`) and ends a wait when a signal is raised. The loop checks the signals before it draws and after each wait, so it starts no act once one is caught. The exit is `Exit::Signal(code)`, which `run` turns into `Output::with_code`, giving 130, 143 or 129. `Fixture::here` restores the directory by a drop guard.

## Checklist

| Line | Tests | Variants covered | Evidence |
|---|---|---|---|
| Each act, from its key and `y`, writes the record of its command | `act_tests::answering_from_the_view_records_the_answer_of_the_command`, `…validating_accepting_rejecting_releasing_resolving_and_holding_record_their_commands`, `…the_result_line_is_the_first_line_of_the_commands_output` | all 8 acts (answer, ready, accept, reject, release, resolve done, resolve abandoned, hold); the store is read back (answer text, decision status, mission state, hold reason and next) | the act tests failed on the stubs of commit 1f54a8a (`cargo test view::act_tests` printed 13 FAILED lines, the summary included), pass on 75e3c10 |
| A key on the wrong item, Esc, any key but `y` write nothing | `a_key_acts_only_on_the_item_kind_and_section_it_names`, `esc_and_any_key_but_y_write_nothing` | every act key (a v x u d h) on every row of every section (running, waiting of 5 kinds, queued, done); Esc in the input line and in the confirmation; 6 other keys in the confirmation, for each of the 8 acts; refs byte-identical | the matrix covers more than 60 key and row pairs. `esc_and_any_key…` first asserts that the confirmation is shown, so it failed on the stub |
| The confirmation shows the exact command with its text | `draw_tests::the_confirmation_line_shows_the_exact_command_with_its_text`, `act_tests::the_command_line_of_each_act` | 8 acts; text with quotes, `$`, backtick and backslash is escaped | pass; `y_carries_the_act_the_confirmation_showed_even_after_a_new_reading` shows the act `y` carries is the one shown, even after a new reading changed the rows |
| An act from an agent's role is refused by the gate | `an_agent_role_is_refused_by_every_gate_with_its_message` | 4 roles × 8 acts; refs byte-identical; the message is `require_human`'s | pass. The test passes `Actor::Agent(role)` to `Act::run`, the value `MINIFACTORY_ROLE` gives (see "Not done") |
| A blank answer or reason is refused with the command's error; a digit fills the proposed answer | `a_blank_answer_or_reason_is_refused_with_the_commands_error`, `a_digit_fills_the_answer_the_agent_proposed_and_is_typed_where_it_cannot` | blank and spaces only, for an answer and for a hold; digits 1, 2 (proposed), 3 and 0 (none), a digit after text, a digit after a filled line | pass |
| An act on an item that moved shows the command's error, then the new state | `an_act_on_an_item_that_moved_shows_the_commands_error_then_the_new_state` | `question answer` runs between the confirmation and `y`; the line says "already answered", the section count goes from 3 to 2, the stored answer is the other one | pass |
| `--read-only` binds no act and says so | `draw_tests::read_only_binds_no_act_on_any_item_kind_and_the_footer_says_so`, `tests/cli/view.rs::view_read_only_is_accepted_and_still_needs_a_terminal` | every act key and every digit on every row of every section (more than 100 pairs); the 8 full scripts with `y`, refs identical; the same keys act without the flag | pass |
| TERM and HUP restore the terminal, start no act, with `run`'s codes | `signal_tests::each_signal_ends_the_loop_with_the_code_a_shell_gives_it`, `no_act_starts_once_a_signal_is_caught`, `an_act_already_writing_finishes_and_then_the_loop_ends`, `the_terminal_is_given_back_when_a_signal_ends_the_loop`, `the_wait_is_cut_so_a_signal_is_seen_within_250_ms` | INT 130, TERM 143, HUP 129; the 8 acts after a signal (nothing written); a signal during an act (it finishes, the next one never starts); the screen and the cursor given back; wait slices of 250 ms or less; a raised signal ends a wait at once | pass. Real run, below |
| The footer counts the inbox strays; `Fixture::here` restores the directory | `draw_tests::the_footer_counts_the_strays_of_the_inbox_and_says_nothing_without`, `tests::here_restores_the_directory_after_a_panic_in_its_closure` | 0 and 2 strays (one in `decisions`, one in `questions`), the count equal to `inbox::gather`'s; a panic in the closure | both failed on f10169b; the panic test also left 7 other `view::tests` in a deleted directory, which is NB-0138 |
| The footer lists the keys valid for the selected item | `draw_tests::the_footer_lists_the_keys_valid_for_the_selected_item` | the 6 kinds with an act and a running session, each key present only for its kind | pass |
| The detail keeps naming the commands kept outside | `draw_tests::the_detail_names_the_commands_kept_outside_the_view_and_the_keys_of_the_item` | queued mission (orchestrate, run, merge, hold key); question; read-only wording | pass |
| The commands keep their output and tests | the existing suites (the 195 `cli` integration tests, among them questions, held, marker and race) | unchanged assertions | `git diff` of existing test files shows only setup lines removed (listed below); workspace passes |
| No new dependency; fmt, clippy, tests; five runs of the `view` tests | `git diff 91b3d7c --stat -- '*Cargo.toml' '*Cargo.lock'` is empty | | see commands below |
| The report maps each line to its proof | this table | | |

## Commands on the final commit (75e3c10)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no output |
| `cargo test --workspace` | exit 0: 216 (model), 357 (cli unit, 1 ignored), 247, 195 (cli integration), 1, 2 passed; 0 failed |
| `cargo test -p minifactory-cli view`, five runs in a row | 50 passed in each of the five runs, plus the 17 `tests/cli` that match `view` |

**Pseudo-terminal run.** The mission allows the unit test with a raised watch when a pty needs a new dependency, so no pty test is in the suite. I ran the real binary under `script(1)` and sent each signal to its pid:

| Signal | Exit code | Alternate screen entered / left | Cursor shown |
|---|---|---|---|
| TERM | 143 | 1 / 1 | 1 |
| HUP | 129 | 1 / 1 | 1 |
| INT | 130 | 1 / 1 | 1 |

## Tests run against the code before the change

Tests commits: 1f54a8a (milestone 1) and f10169b (milestone 2); the items they use were empty or stubs.
- Milestone 1: 12 new tests. Before the tests commit, `esc_and_any_key_but_y_write_nothing` passed on the stub, as a guard of unchanged behaviour; I added its first assertion (the confirmation is shown) so it fails there. The tests then failed on the stubs for the reason their requirement gives (no mode, empty command, no record); I counted 13 FAILED lines, the summary included.
- Milestone 2: 20 failing on the stubs. 13 are the new view tests; 7 are existing `view::tests`, broken only because the panic test leaves the process in a deleted directory (NB-0138). The drawing tests of the input, confirmation and result lines passed at once, because milestone 1's code draws them (its tests read the screen); they stay as the drawing coverage that milestone asks for.

I made no run of the new tests on the pre-change code in a separate worktree, because the tests use items that did not exist; the stubs run above are that evidence.

## Commits that changed tests

- `view/screen_tests.rs` (1f54a8a): the loop takes a `World`, so each call to `event_loop` goes through a `Reads` adapter; four `event_loop` call sites, setup only. `key`, `ctrl_c`, `screen_of`, `Script`, `refs`, `restored` became `pub(super)`.
- `view/screen_tests.rs` (b5bec1d): `Script` ends with Ctrl-C instead of `q`, because `q` is a character in the input line and never quits it. No assertion changed: in browse, both quit.
- `view/tests.rs` (75e3c10): `Fixture::here` uses a drop guard. This is the fix NB-0138 asks for; no assertion.
- My own new tests: two of them made their keys for another store or replayed an act on a store the first play had changed (`the_result_line_*`). Fixed in 75e3c10: setup only.

## Decisions where the mission left room

| Ruling | Why | If wrong |
|---|---|---|
| A digit fills the answer only on an empty line with an option at that number; otherwise it is typed | DEC-0028 says the digits fill the line; an answer may start with a digit | an answer cannot start with a digit that has a proposal; the line can be filled then edited |
| Ctrl-C quits in every mode, including the input line and the confirmation | raw mode has no signal for it, and it writes nothing | none found |
| Act keys also work with the detail open, on the detail's item | the detail lists them | a person who expects the detail to be read-only; `--read-only` covers it |
| `h` is bound on every row of Queued, which is the queue of `orchestrate` and includes done missions waiting for their merge | DEC-0028 binds it to a "queued mission"; the model refuses a hold it cannot make, with the command's error | a hold on a mission the model refuses shows an error line; I did not test that case |
| A blank answer or reason goes to the confirmation and is refused at `y` | the checklist says refused with the command's error | none |
| The input and confirmation share one line above the footer; the result takes that line when no mode is open | one line, as DEC-0028 says | long commands are cut at the width of the terminal |
| The view reads `MINIFACTORY_ROLE` once at start; a mistyped marker refuses the view with the command's own message | `Actor::from_env` is the one place that rule lives | none |
| `Watch::start` fails with "cannot catch signals" and no fix line | the fix text of `run` names `/proc`; I did not copy it | one line less of advice |

## Assumptions that turned out false

- NB-0138 suggested `read::board` and `read::show` variants taking a `&Store`; the drop guard was enough, so `read.rs` is untouched.
- Waiting rows do not keep a stable order across fixtures: it follows the commit second, so tests that build keys must build them for the store they play on.

## Not done, and why

- No pty test in the suite (see above); the real run is in this report.
- No test sets `MINIFACTORY_ROLE` in the process: `set_var` is unsafe in this edition and the tests run in parallel. The view reads the variable through `Actor::from_env` in `run`, and the unit tests give `Act::run` the same `Actor::Agent(role)` value.
- No test of a hold on a queued mission in a state the model refuses.

## Notebook candidates

- `crates/minifactory-cli/src/view/app.rs` at 75e3c10: `h` is bound on done missions of the queue; whether a done mission awaiting its merge should be holdable is a human choice.
- `crates/minifactory-cli/src/view.rs` at 75e3c10: `Keys::next` has no test against a real terminal event; only its signal path and `slices` are tested.

NB-0137, NB-0138 and NB-0139 are settled here; the reviewer proposes them fixed.
