+++
id = "MIS-0038"
title = "view: minifactory view shows what runs, what waits on the human, what is queued and what was done, full screen and read-only"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0016", "DEC-0019", "DEC-0021", "DEC-0025", "DEC-0027"]
context = ["CLAUDE.md", "work/decisions/DEC-0027-the-terminal-view.md", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/orchestrate/queue.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/tests/cli/inbox.rs"]
touches = ["Cargo.toml", "Cargo.lock", "crates/minifactory-cli/Cargo.toml", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/view.rs", "crates/minifactory-cli/src/view/**", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/view.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

DEC-0027 specifies `minifactory view`. It is a full-screen, read-only terminal view of four sections:
- the sessions that run;
- what waits on the human;
- the orchestrator's queue;
- the missions recently done.

It refreshes every two seconds, moves with the arrow keys and opens an item's detail. Today a human runs `inbox`, `list missions`, `list sessions` and `board` one after another to see the same thing.

After this mission, `minifactory view` shows those four sections from the store, as DEC-0027 lists them. It uses the same readings as `inbox` and `orchestrate`, so the view never disagrees with them.

## Scope

**Out of scope.**
- Any act from the view: answer, release, hold, orchestrate (DEC-0027, read-only first).
- Several repositories (DEC-0019 point 2).
- Colours chosen by the user, themes, configuration.
- A mouse.

**Accepted risks.**
- The store is read again every two seconds, a whole read each time. For today's store sizes this is cheap; NB-0099 already tracks reads that grow with history.

**Review focus.**
- A section that disagrees with the command it mirrors (`inbox`, the queue of `orchestrate`, `list sessions`) for the same store (milestone 1).
- A terminal left in raw mode or the alternate screen after an error, a panic or Ctrl-C (milestone 2).
- A store change made while the view runs that does not appear within one refresh (milestone 2).
- A view that writes to the store (milestone 2).

## Milestones

1. **The screen model, pure, tests first.** A new module `crates/minifactory-cli/src/view.rs` (and files under `view/`), declared in `main.rs` (exists), gives two things:
   - a reading of the store into a `Snapshot` of the four sections and the header;
   - a pure function from a `Snapshot`, a selection and a clock to the rows and the detail text to draw.

   Each section reuses the reading of the command it mirrors:
   - **Waiting on you** uses the gathering of `inbox.rs` (exists). Its gathering is split from its printing as a `pub(crate)` function, and `inbox`'s output is unchanged.
   - **Queued** uses the queue of `orchestrate.rs` (exists): `queue_of` becomes `pub(crate)`. Each mission shows its state, round and turn, from `turn` in `run.rs` (exists).
   - **Running** uses the sessions reading of `run.rs` (exists, `sessions` becomes `pub(crate)`) with the states of DEC-0016. Each session shows its age and the seconds since its last heartbeat at the clock given.
   - **Recently done** lists the last ten missions `done` or `abandoned`, by the time of their last event, newest first.
   - The **detail** of a mission is the text `minifactory board <MIS-ID>` prints. The detail of any other item is the text of `minifactory show <ID>`. Both are reused, not rebuilt.

   Unit tests under `view/`, written first, on a store made in a temporary repository as the CLI tests do, cover:
   - each section's content and order for a store holding one running session, one stale session, an open question, a held mission, a ready and a review mission, and a done mission;
   - the selection moving and wrapping;
   - the detail of a mission and of a question.

   The tests compare against the output of `inbox --json` and of the queue for the same store.

2. **`minifactory view`, the screen and the keys, tests first.** A new command `view` in `cli.rs` and `main.rs` (exist) draws the model of milestone 1 with `ratatui` and `crossterm`. These are added to `crates/minifactory-cli/Cargo.toml`, each with a comment giving the reason, as the file's other dependencies have; their licences are named in the report.

   - **Refresh:** the store is read again every two seconds and on `r`.
   - **Keys** (DEC-0027): up and down, Tab, Enter, Esc, `r`, `q`, and Ctrl-C, which is read as a key in raw mode.
   - **Terminal restored:** on every exit, including an error from the store and a panic, the terminal is restored. A panic hook restores it before the panic message.
   - **No terminal:** when stdout is not a terminal, `view` refuses with one line naming `minifactory inbox` and `minifactory list missions`, and exit 1.
   - **Read-only:** the command never writes to the store.

   Tests, written first:
   - drawing tests with ratatui's `TestBackend` for a whole screen of the store of milestone 1, then after a key down, Tab and Enter;
   - a refresh test: a question asked between two reads appears on the next one;
   - an end-to-end test of the no-terminal refusal;
   - a test that the store's refs are byte-identical before and after a scripted session of keys on the test backend.

## Checklist

- [ ] For the store of milestone 1, the Waiting section lists exactly the items of `inbox --json`, in its order, and the Queued section the missions of the queue, in its order, shown by unit tests that fail before the code.
- [ ] Running lists the running and stale sessions with their mission, role, host, age and seconds since the last heartbeat, and Recently done the last ten done or abandoned missions newest first, shown by unit tests.
- [ ] Enter on a mission shows the text of `board`, and on a question the text of `show`; Esc goes back, shown by drawing tests.
- [ ] Up, down and Tab move the selection as DEC-0027 says, shown by drawing tests.
- [ ] A question asked between two reads appears after `r` or the next two-second read, shown by a test.
- [ ] The terminal is restored after `q`, Ctrl-C, a store error and a panic, shown by a test of the restore path and by reading the panic hook at the reviewed head.
- [ ] `view` with stdout not a terminal refuses with one line naming `minifactory inbox`, exit 1, shown by an end-to-end test.
- [ ] `view` writes nothing to the store, shown by a test comparing the refs before and after a scripted session.
- [ ] `inbox` and `orchestrate` behave as before: their existing tests pass with their assertions unchanged.
- [ ] `ratatui` and `crossterm` are the only new dependencies, MIT licensed, each with its reason in `Cargo.toml`, shown by the diff of `Cargo.toml` and the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `view` tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0027 is the design.
- `inbox.rs`, `orchestrate.rs` with `queue.rs`, and `run.rs` hold the readings to reuse.
- `read.rs` holds `board` and `show`.
- `tests/cli/inbox.rs` shows how to make a store with each kind of waiting item.

**Choices made by the author.**
- The model is pure and separate from the drawing, so most of the view is tested without a terminal. The hypervision will reuse it.
- Reuse over rebuild for every section, so the view cannot drift from the commands.

**Stop conditions.**
- If a reading can be reused only by changing its command's output, stop and say so in the report.
- If a new dependency other than `ratatui` and `crossterm` (and what they pull in) is needed, stop and say so.
- If a change is needed outside `touches`, stop and say so.

This mission starts once MIS-0036 is merged, since both touch `orchestrate.rs`.
