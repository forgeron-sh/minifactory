+++
id = "DEC-0027"
title = "The terminal view: minifactory view, a read-only full-screen list of what runs, what waits and what is queued, built on ratatui"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0019 asks for an interactive terminal view, "in the spirit of `docker ps` and of Linear's lists", that shows three things:
- what runs;
- what waits on the human (the inbox);
- what is queued.

The orchestrator (MIS-0029 to MIS-0035) now exists. On 2026-11-26 the human asked the supervising agent to build this view and to take its design decisions coherently. This decision is that answer. Before a mission can be written, five choices are needed:
- the library;
- the command;
- what the view shows;
- what keys do;
- whether it acts on the store.

## Choice

**Library.** The view uses `ratatui` with the `crossterm` backend. Both are under the MIT licence and maintained, and `crossterm` works on Linux, macOS and Windows. No other new dependency.

**Command.** `minifactory view` takes the full screen of the terminal and leaves it as it found it on exit, including on an error or a panic. It needs a terminal: with stdout not a terminal, it refuses with one line and points to `minifactory inbox` and `minifactory list missions`. It works in any repository the CLI opens, and only reads.

**What it shows**, from the store, refreshed every two seconds and on a key:
- **Running.** The sessions in state `running` or `stale` (DEC-0016): mission, role, host, age, and seconds since the last heartbeat.
- **Waiting on you.** The items of `minifactory inbox` (exists), in its order and with its words: open questions, held missions, missions in `problem`, draft missions and proposed decisions.
- **Queued.** The missions of `orchestrate`'s queue (MIS-0035), in its order, each with its state, its round and whose turn it is.
- **Recently done.** The last ten missions that are `done` or `abandoned`.
- A header with the repository, the base branch and the time of the last read. A footer with the keys.

**Keys.**
- Up and down move the selection. Tab moves between sections.
- Enter opens the selected item's detail, as `minifactory board` or `minifactory show` prints it. Esc goes back.
- `r` reads now. `q` and Ctrl-C quit.
- Nothing else in this first version.

**Read-only, first.** The view does not answer a question, release a hold, or launch the orchestrator. Those acts stay with their commands, which the detail screen names. Acting from the view is a later decision, once the view has been used.

## Consequences

- One mission builds the view in two steps:
  - the model of the screen, as pure functions from the store's data to rows, tested without a terminal;
  - the drawing and the keys, tested with ratatui's test backend.
- The hypervision of DEC-0019 point 2 reuses the screen model with one section per repository. That is a later decision.
- `cargo-deny` or an equivalent licence check is not added here. The two new crates are checked by hand in the mission's report.
