+++
id = "MIS-0040"
title = "view: answer, validate, accept, reject, release, resolve and hold from minifactory view, one confirmed key at a time through the commands' own code; TERM, HUP and the inbox strays"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0010", "DEC-0017", "DEC-0021", "DEC-0025", "DEC-0026", "DEC-0027", "DEC-0028"]
context = ["CLAUDE.md", "work/decisions/DEC-0028-the-view-acts-through-the-commands.md", "work/decisions/DEC-0027-the-terminal-view.md", "work/notebook/NB-0137-the-view-drops-the-inbox-strays.md", "work/notebook/NB-0138-the-view-tests-cwd-guard-is-not-restored-on-panic.md", "work/notebook/NB-0139-the-view-does-not-handle-term-or-hup.md", "crates/minifactory-cli/src/view.rs", "crates/minifactory-cli/src/view/app.rs", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-cli/src/question.rs", "crates/minifactory-cli/src/mission.rs", "crates/minifactory-cli/src/decision.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/session.rs"]
touches = ["crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/view.rs", "crates/minifactory-cli/src/view/**", "crates/minifactory-cli/src/question.rs", "crates/minifactory-cli/src/mission.rs", "crates/minifactory-cli/src/decision.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/tests/cli/view.rs"]
drives = []
+++

## Objective

DEC-0028 lets `minifactory view` act on what waits on the human. Each act is one key on the selected item, confirmed by `y`, and carried out by the function its command calls:
- answer a question;
- validate a draft mission;
- accept or reject a proposed decision;
- release a held mission;
- resolve a mission in problem;
- hold a queued mission.

Today the view only names those commands. The human leaves it, types one, and comes back.

The same decision closes the view's three open notes:
- NB-0137: the strays of `inbox` are counted in the footer;
- NB-0138: the tests' directory guard is restored on a panic;
- NB-0139: TERM and HUP restore the terminal.

After this mission:
- each act of DEC-0028's table works from the view, with the gate, the checks and the record of its command, and one line of result;
- `--read-only` keeps DEC-0027's behaviour;
- the three notes are settled.

## Scope

**Out of scope.**
- Any act DEC-0028 keeps outside the view: `orchestrate`, `run`, `merge`, `worktree`, `checks`, supersede and drives.
- Several repositories (DEC-0019 point 2).
- A mouse. Colours chosen by the user.
- `session.rs`: MIS-0039 changes it in parallel. The view uses its `Watch` as it is.

**Accepted risks.**
- An act refused by a race (the item moved between the read and the key) shows the command's own error, and the next read shows the new state. The view adds no lock of its own.

**Review focus.**
- An act carried out without `y`, or on another item than the one shown in the confirmation line (milestone 1).
- A write that does not go through the command's function, or that skips its gate: an agent's role marker must be refused (milestone 1).
- A key that acts under `--read-only` (milestone 2).
- A terminal left in raw mode or the alternate screen after TERM, HUP, an act's error or a panic (milestone 2).
- A command whose output or tests change (milestones 1 and 2).

## Milestones

1. **The acts in the screen model, pure where they can be, tests first.**

   In `view/app.rs` and `view/model.rs` (exist), the app gains two modes:
   - an **input line**, for `a` and `h`;
   - a **confirmation line**, showing the exact command the act equals, as DEC-0028 writes it.

   Then:
   - Each key of DEC-0028's table is bound only for the item kind and section it names. Any other pairing does nothing.
   - On a question, the digits 1 to 9 fill the input line with the proposed answer at that number, if there is one.
   - Esc leaves either mode with nothing written. In the confirmation mode, only `y` carries the act out.

   **Carrying the act out.** The act runs through the function the command uses: `question::answer`, `mission::ready`, `decision::accept`, `decision::reject`, `mission::release`, `mission::resolve`, `mission::hold`.
   - A hold gives `minifactory mission release <MIS-ID>` as its next command.
   - Where a function opens the store from the process directory, the coder may split it into a variant that takes an opened `&Store` and the actor. The command then calls the variant, with its output and tests unchanged.
   - The result line is the first line of the command's `Output`, or the error and its cause on one line. The store is read again at once.

   The act is a value, so the tests can check what would run without running it. A type such as `enum Act { Answer { id, text }, Ready { id }, … }` has a method that gives the command line and one that carries it out.

   Unit tests under `view/`, written first, on a store made as MIS-0038's tests make it:
   - each act from its key to its record, read back from the store;
   - a key on the wrong item, which does nothing;
   - Esc and a key other than `y` in the confirmation, which write nothing (refs byte-identical);
   - a digit filling a proposed answer;
   - a blank answer or reason, refused with the command's error;
   - an act run with `MINIFACTORY_ROLE` set to an agent role, refused by the gate with its message;
   - a race: the question answered by `question answer` between the read and `y`, which shows the command's error and then the new state.

2. **The screen, the flag, the signals and the notes, tests first.**

   **The screen.**
   - `view.rs` and `view/draw.rs` (exist) draw the input and confirmation lines and the result line at the bottom.
   - The footer lists the keys valid for the selected item, and the count of the inbox strays when there are any (NB-0137).
   - `--read-only` is added to `View` in `cli.rs` (exists). With it, no act key is bound and the footer says "read-only".
   - The detail screen keeps naming the commands DEC-0028 keeps outside.

   **Signals (NB-0139, DEC-0026).** The view holds a `session::Watch` (exists, used as it is) from before it takes the screen to after it gives it back. The loop wakes often enough to see TERM or HUP within 250 ms of the signal. Then:
   - it starts no new act;
   - an act already writing finishes;
   - the view gives the terminal back and exits with the code of an interrupt, 130 for INT, 128 plus the signal otherwise, as `run` does.

   **The directory guard (NB-0138).** The test helper `Fixture::here` restores the process directory by a drop guard. Where a `&Store` variant of `read::board` and `read::show` (exists) removes the need to change directory, the coder may use it instead.

   Tests, written first:
   - drawing tests with ratatui's `TestBackend`: the input line after `a` and a digit, the confirmation line, the result line, the footer with strays, and the read-only footer;
   - a test that `--read-only` binds no act: every act key on every item kind leaves the refs byte-identical;
   - an end-to-end test that TERM sent to a `view` running under a pseudo-terminal restores the terminal and exits 143. The coder may use the restore path's unit test with a raised watch instead, if a pseudo-terminal needs a new dependency; that is a stop condition otherwise.
   - a test that `Fixture::here` restores the directory after a panic in its closure.

## Checklist

- [ ] Each act of DEC-0028's table, from its key and `y`, writes the record of its command, shown by unit tests reading the store back, failing before the code.
- [ ] A key on an item it does not apply to, Esc, and any key but `y` in the confirmation write nothing, shown by tests comparing the refs.
- [ ] The confirmation line shows the exact command the act equals, with its text, shown by drawing tests.
- [ ] An act from an agent's role is refused by the command's gate with its message, shown by a test.
- [ ] A blank answer or reason is refused with the command's error, and a digit fills the proposed answer, shown by tests.
- [ ] An act on an item that moved shows the command's error, then the new state on the next read, shown by a test.
- [ ] `--read-only` binds no act and says so in the footer, shown by a test over every act key and every item kind.
- [ ] TERM and HUP restore the terminal and start no act, with the exit code of `run`'s interrupts, shown by a test.
- [ ] The footer counts the inbox strays (NB-0137), and `Fixture::here` restores the directory on a panic (NB-0138), shown by tests.
- [ ] The commands whose functions the view calls keep their output and their tests unchanged, shown by their existing tests passing with their assertions unchanged.
- [ ] No new dependency, shown by the diff of the `Cargo.toml` files.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `view` tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0028 is the design. DEC-0027 is the view it extends.
- The three notes are the defects to settle.
- The view, `question.rs`, `mission.rs`, `decision.rs` and `read.rs` are the code to reuse.
- `session.rs` holds the `Watch`, used as it is.

**Choices made by the author.**
- The act as a value with a command line, so the confirmation shows exactly what runs, and the tests check it without a terminal.
- The commands' own functions, split to take a `&Store` if needed, so the gates and records cannot drift from the command line.

**Stop conditions.**
- If an act can be carried out only by changing its command's output, stop and say so in the report.
- If a new dependency is needed, stop and say so.
- If a change is needed outside `touches`, stop and say so.

**Notebook.** NB-0137, NB-0138 and NB-0139 are settled here; the reviewer proposes them fixed.

**Parallel work.** MIS-0039 changes `session.rs`, `run.rs` and the store's merge. This mission touches none of them.
