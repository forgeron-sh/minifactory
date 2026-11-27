+++
id = "MIS-0041"
title = "finishing: the ref guard reads the argument list, a hold on a done mission from the view is tested, and the view's terminal wiring has a pty test"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0025", "DEC-0026", "DEC-0028"]
context = ["CLAUDE.md", "work/decisions/DEC-0025-a-stopped-mission-is-held.md", "work/notebook/NB-0141-the-ref-guard-reads-an-eight-line-window.md", "work/notebook/NB-0142-a-done-mission-in-the-queue-can-be-held-from-the-view.md", "work/notebook/NB-0143-the-view-terminal-wiring-has-no-pty-test.md", "work/missions/MIS-0040-the-view-acts/report.md", "crates/minifactory-store/tests/store/append.rs", "crates/minifactory-cli/src/view/act_tests.rs", "crates/minifactory-cli/src/view.rs", "crates/minifactory-cli/tests/cli/view.rs"]
touches = ["crates/minifactory-store/tests/store/append.rs", "crates/minifactory-cli/src/view/act_tests.rs", "crates/minifactory-cli/tests/cli/view.rs", "crates/minifactory-cli/Cargo.toml"]
drives = []
+++

## Objective

The reviews of MIS-0039 and MIS-0040 left four notes. Three are settled here. None needs a new decision.
- NB-0141: the store test `nothing_writes_a_ref_but_the_one_transaction` lets an `update-ref` in `src/merge.rs` through when `refs/heads` or `&full` appears in the next eight lines. A write to another ref placed near the existing one passes.
- NB-0142: in `minifactory view`, `h` is bound on every row of Queued, done missions included. The note asks whether a done mission may be held. DEC-0025 answers it: "A `done` mission whose merge failed is held as `done`". The model accepts that hold. What is missing is a test.
- NB-0143: `Keys::next` and the real terminal wiring of `view` have no test. MIS-0040 checked them by hand under `script(1)`.

After this mission:
- the guard reads the argument list of the call and names the ref it writes;
- a test holds a done mission from the view and releases it back to `done`;
- a test runs `minifactory view` under a pseudo-terminal, with no new crate.

## Scope

**Out of scope.**
- NB-0140 (a changed signature leaves callers outside `touches`). It is a change to the author's skill, not to code. The instructions set is versioned (`instructions/README.md`), and a change in a role's behaviour is a MINOR version with a changelog entry, at the human's request. The human applies it, outside this mission. The coder does not settle NB-0140.
- Hiding `h` on done missions. DEC-0025 allows the hold and DEC-0028 binds `h` to a queued mission; the queue carries `done` for its merge.
- Any change to `view.rs`, `view/app.rs`, `view/model.rs`, `view/tests.rs` or `tests/cli/main.rs`: MIS-0043 changes them in parallel.
- The store's `src/merge.rs`: the guard changes, the code it judges does not.
- Acts typed through the pseudo-terminal. The acts are unit-tested (MIS-0040); the pty test covers the wiring only.

**Accepted risks.**
- The pty test does not detach the child from the runner's controlling terminal. When the suite runs from a terminal, crossterm may read the window size from it. The test asserts nothing on the size, so this changes nothing it checks.
- The pty test is unix only (`#[cfg(unix)]`), as the other signal tests of `tests/cli` are.

**Review focus.**
- A planted `update-ref` on another ref that the new guard still lets through (milestone 1).
- A guard that now refuses the existing base move (milestone 1).
- A pty test that passes on a stub: a wait on a fixed sleep instead of the first drawing, or an exit code read without the terminal restore (milestone 3).
- A new crate in `Cargo.lock` (milestone 3).

## Milestones

1. **The ref guard reads the argument list of `update-ref`, tests first.**

   In `tests/store/append.rs` (exists), `base_move` judges the call by its arguments, not by an eight-line window. Its inputs are the text of the store's `src/merge.rs` and the line of `"update-ref"`. It returns true only when all hold:
   - the line is code, not a comment;
   - its only ref-writing call is `update-ref`, as today;
   - the argument slice of the call, from the line of `"update-ref"` to the `]` that closes the slice, has `&full` or a string literal starting with `refs/heads/` as its first argument that does not start with `--`;
   - when that argument is `&full`, every `let full` in the file is bound by `format!("refs/heads/`.

   Unit tests of `base_move` on planted text, in `append.rs`, written first. Each fails on the current window:
   - a second `update-ref` on `&other` placed within eight lines after the existing `&full` (the case of NB-0141);
   - an `update-ref` whose first non-flag argument is `"refs/minifactory/x"`, with `&full` later in the slice;
   - `let full = format!("refs/minifactory/{}", …)` before an `update-ref` on `&full`.

   Two more cases are tested and pass before and after: a comment holding `update-ref`, which is refused, and the base move as `src/merge.rs` writes it today, which is allowed. `nothing_writes_a_ref_but_the_one_transaction` passes with its assertions unchanged.

   If the guard cannot allow today's `src/merge.rs` without changing that file, stop and say so in the report.

2. **A hold on a done mission in Queued, from the view, tested.**

   In `view/act_tests.rs` (exists), a test on `seeded()` (exists in `view/tests.rs`, reuse it): its done mission "Done one" is in Queued, carried for its merge. The test does the following, through the keys and `y`, and reads the store back at each step:
   - with that row selected, the keys of the item (`App::keys`, exists) include `h`;
   - `h`, a reason and `y` leave the mission `held`, its hold recording `done` as the state it came from, and the reason;
   - `u` on the same mission, now in Waiting, with `y`, returns it to `done`, back in Queued.

   This pins behaviour that exists: the test may pass at once. The report says whether it did. If it fails, the fix belongs in `view/app.rs` or the model, outside `touches`: stop and say so in the report.

3. **`minifactory view` under a pseudo-terminal, with no new crate, tests first.**

   `crates/minifactory-cli/Cargo.toml` gains, with a one-line reason:

   ```toml
   [target.'cfg(unix)'.dev-dependencies]
   rustix = { version = "1", features = ["pty", "termios", "process"] }
   ```

   rustix is already a dependency of the crate (with `process`). `Cargo.lock` does not change; the author checked it.

   In `tests/cli/view.rs` (exists), behind `#[cfg(unix)]`, a harness:
   - opens a pseudo-terminal with `rustix::pty` (`openpt`, `grantpt`, `unlockpt`, `ptsname`) and sets its size with `rustix::termios::tcsetwinsize`;
   - runs the built binary (`CARGO_BIN_EXE_minifactory`) in an initialised `Repo` (exists in `common.rs`, reuse it), with the slave as stdin, stdout and stderr, and `MINIFACTORY_ROLE` and `MINIFACTORY_SESSION` removed, as `common::minifactory` does;
   - drains the master on a thread from the start;
   - waits for the first drawing (the alternate screen entered, then a word of the screen), at most 10 s, before it acts.

   Four cases, one per input:

   | Input | Exit code |
   | --- | --- |
   | `q` written to the master | 0 |
   | TERM sent to the child | 143 |
   | HUP sent to the child | 129 |
   | INT sent to the child | 130 |

   In each case:
   - the output has `\x1b[?1049h` once, then `\x1b[?1049l`, then `\x1b[?25h`;
   - after the exit, the slave's termios has `ICANON` and `ECHO` set again.

   The author ran a spike of the TERM and `q` cases this way: it passed, with no `unsafe`. Show each case failing once by a broken expectation in a scratch run, and name the output in the report.

   If a case needs `unsafe`, a new crate or a change outside `touches`, stop and say so in the report.

## Checklist

- [ ] The guard refuses each planted line of milestone 1 (a second `update-ref` on `&other` within eight lines of `&full`, a first non-flag argument `"refs/minifactory/x"`, a `full` bound to `refs/minifactory/`), shown by unit tests that fail on the eight-line window.
- [ ] The guard still refuses a comment holding `update-ref` and still allows the base move of today's `src/merge.rs`, and `nothing_writes_a_ref_but_the_one_transaction` passes with its assertions unchanged, shown by the tests.
- [ ] From the view, `h`, a reason and `y` on the done mission in Queued leave it `held` from `done` with that reason, and `u` with `y` returns it to `done` in Queued, shown by a unit test reading the store back at each step.
- [ ] Under a pseudo-terminal, `minifactory view` exits 0 on `q`, 143 on TERM, 129 on HUP and 130 on INT, shown by a test per input.
- [ ] In each of those four runs, the alternate screen is entered once and left, the cursor is shown, and the terminal is back in canonical mode with echo, shown by the same tests.
- [ ] The only change to the `Cargo.toml` files is the rustix dev-dependency of milestone 3, and `Cargo.lock` is unchanged, shown by `git diff --stat <base> -- '*Cargo.toml' Cargo.lock`.
- [ ] Preserved behaviour: the existing tests of `tests/store/append.rs`, `view::` and `tests/cli/view.rs` pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the pty tests and the `view::act_tests` pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0025 says a done mission may be held. It settles the question of NB-0142.
- The three notes are the defects.
- MIS-0040's report describes the manual `script(1)` run the pty test replaces, with its codes.
- `append.rs`, `act_tests.rs`, `view.rs` and `tests/cli/view.rs` are the code. `view.rs` is read only: `run`, `scoped`, `leave` and `Keys` are what the pty test exercises.

**Choices made by the author.**
- NB-0142: keep `h` on done missions and test it. MIS-0040's report says "the model refuses a hold it cannot make". In the queue that case does not arise: the queue carries `ready`, `running`, `review` and `done`, and DEC-0025 allows a hold from each. A refusal comes only from a race, which MIS-0040 already tests.
- NB-0143: a rustix dev-dependency with three features, not the `script` command. rustix is already in the tree and `Cargo.lock` does not change. `script` differs between util-linux and macOS, and the test could not read the child's own pid through it.
- NB-0141: parse the argument slice rather than widen or narrow the window. A window of any size has the same hole.
- The pty test lives in `tests/cli/view.rs`, not a new file, so `tests/cli/main.rs`, which MIS-0043 changes, is not touched.

**Existing code to reuse.** `Repo`, its `run(&["init"])` and `common::minifactory` in `tests/cli/common.rs` exist. `seeded()`, `Fixture` and `done_mission` in `view/tests.rs` exist. `goto`, `typed`, `with_y`, `state_of` and `play` in `view/act_tests.rs` exist.

**Stop conditions.**
- If a change is needed outside `touches`, stop and say so.
- If a pty case needs `unsafe` or a new crate, stop and say so.

**Notebook.** NB-0141, NB-0142 and NB-0143 are settled here; the reviewer proposes them fixed. NB-0140 stays open (Out of scope).

**Parallel work.**
- MIS-0043 changes `view.rs`, `view/app.rs`, `view/model.rs`, `view/tests.rs`, `read.rs`, `cli.rs`, `main.rs` and `tests/cli/main.rs`. This mission touches none of them; it reads `view.rs` and `view/tests.rs`.
- MIS-0042 (lane, difficulty and model in the store) changes the model's entities, `plan.rs`, `read.rs`, `cli.rs`, `main.rs`, `run.rs` and some CLI tests. Its draft touches no file of this mission.
