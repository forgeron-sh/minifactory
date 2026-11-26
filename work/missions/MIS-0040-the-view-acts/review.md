# MIS-0040 review

**Reviewed head:** d15b0829089f2716a87aa2c594f384a4eb48e6c8 (base 91b3d7c). Lane: full.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands (at d15b082)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 216, 357 (1 ignored), 247, 195, 1, 2 passed; 0 failed |
| `cargo test -p minifactory-cli view`, five runs | 50 unit + 17 integration passed each time (unit runs 21 to 25 s) |
| `git diff 91b3d7c d15b082 -- '*Cargo.*'` | empty: no dependency added |

## Checklist

| Line | Covering test (read) |
|---|---|
| Each act writes its command's record | `act_tests::answering_from_the_view_records_the_answer_of_the_command`, `validating_accepting_rejecting_releasing_resolving_and_holding_record_their_commands` (store read back) |
| Wrong item, Esc, key but `y` write nothing | `a_key_acts_only_on_the_item_kind_and_section_it_names`, `esc_and_any_key_but_y_write_nothing` (refs compared) |
| Confirmation shows the exact command | `draw_tests::the_confirmation_line_shows_the_exact_command_with_its_text`, `act_tests::the_command_line_of_each_act` |
| Agent role refused by the gate | `an_agent_role_is_refused_by_every_gate_with_its_message` |
| Blank refused; digit fills proposal | `a_blank_answer_or_reason_is_refused_with_the_commands_error`, `a_digit_fills_the_answer_the_agent_proposed_and_is_typed_where_it_cannot` |
| Moved item shows the command's error, then new state | `an_act_on_an_item_that_moved_shows_the_commands_error_then_the_new_state` |
| `--read-only` binds nothing, footer says so | `draw_tests::read_only_binds_no_act_on_any_item_kind_and_the_footer_says_so`, `tests/cli/view.rs` |
| TERM and HUP restore, start no act, codes | `signal_tests::each_signal_ends_the_loop_with_the_code_a_shell_gives_it`, `no_act_starts_once_a_signal_is_caught`, `an_act_already_writing_finishes_and_then_the_loop_ends`, `the_terminal_is_given_back_when_a_signal_ends_the_loop`, `the_wait_is_cut_so_a_signal_is_seen_within_250_ms` |
| Footer counts strays; `Fixture::here` restores on panic | `draw_tests::the_footer_counts_the_strays_of_the_inbox_and_says_nothing_without`, `tests::here_restores_the_directory_after_a_panic_in_its_closure` |
| Commands keep output and tests | existing 195 integration tests pass; no existing assertion changed (see below) |
| No new dependency | empty `Cargo.*` diff |
| fmt, clippy, tests, five view runs | above |
| Report maps lines to proofs | `report.md` table |

## What I tried to break

- **Act without `y`, or on another item than shown** (Review focus, milestone 1). Read `App::press`: the act is built when the confirmation opens, and `y` with no modifier carries that same value; any other key, Release events aside, drops it to browse. A new reading cannot change it. Not broken.
- **A write that skips the command's gate.** Read the diff of `question.rs`, `mission.rs` and `decision.rs`. Each `*_in` calls the same gate, parse and check helper as its command, in the original order, then the shared core. `Act::run` calls only the `*_in` functions. No second path to the store. Not broken.
- **A key that acts under `--read-only`.** `begin` returns none when `read_only`; digits only act inside a typing mode, which cannot open. Not broken.
- **Terminal left raw after a signal.** The loop checks the watch before the draw and after each wait, so a key read while a signal is pending is dropped. `run` restores the screen before it turns `Exit::Signal` into the exit code. Not broken by reading. I did not repeat the report's `script(1)` run.
- **Full lane step 2.** In a worktree with its own target dir, at 1f54a8a 12 new `act_tests` fail; at f10169b 20 tests fail (13 new, 7 existing `view::tests` broken by the panic test, which is NB-0138). The new tests fail on the old code.
- **Full lane step 3.** Changed existing tests: `screen_tests.rs` gets setup changes only (`World` adapter, `pub(super)`, `Script` ends with Ctrl-C because `q` is text in the input line); `view/tests.rs` swaps the manual cwd restore for a drop guard. No assertion weakened.
- **Full lane step 4.** No public path bypasses a gate: `Act` has no way to reach the store except through `run`, and the `*_in` functions take the actor as a value.

## Process checks

- Touched files are all inside `touches` (plus `view/**` and the mission folder).
- Tests before code for each milestone: 1f54a8a then b5bec1d, f10169b then 75e3c10. The refactor commit 920a32f (the `*_in` split) comes before the tests; the mission allows the split, and the 195 existing integration tests cover it.
- Each tests commit compiles alone: both ran above.

## Notebook candidates

```markdown
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0040 review 1, note 1"
file = "crates/minifactory-cli/src/view/app.rs"
commit = "d15b082"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`h` is bound on every row of Queued, which includes done missions waiting for their merge. The report says the model refuses a hold it cannot make and shows the command's error, but names no test for it. Whether a done mission should be holdable at all is a human choice.

A later mission would test one hold on a done mission and either hide the key for it or keep the error; small.
```

```markdown
+++
id = "NB-NEW-2"
status = "open"
source = "MIS-0040 review 1, note 2"
file = "crates/minifactory-cli/src/view.rs"
commit = "d15b082"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Keys::next` and the real terminal wiring have no test in the suite: the signal path and `slices` are unit-tested, and the end-to-end TERM run is a manual `script(1)` run in the report, which I did not repeat. The mission allows this when a pty needs a new dependency.

A later mission would add a pty test if a dependency is accepted; medium.
```

## Notebook upkeep

- NB-0137 (strays in the footer): propose `fixed` by 75e3c10.
- NB-0138 (cwd guard on panic): propose `fixed` by 75e3c10.
- NB-0139 (TERM and HUP): propose `fixed` by 75e3c10.
