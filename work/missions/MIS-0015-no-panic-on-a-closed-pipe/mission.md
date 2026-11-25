+++
id = "MIS-0015"
title = "CLI: help, version and failures into a closed pipe end without a panic"
status = "ready"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = []
context = ["CLAUDE.md", "work/notebook/NB-0057-help-into-a-closed-pipe-panics.md", "crates/minifactory-cli/src/main.rs"]
touches = ["crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/tests/cli/pipe.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

`minifactory decision --help | head -1` panics with "failed printing to stdout: Broken pipe" and a backtrace (NB-0057), because `usage` in `crates/minifactory-cli/src/main.rs` writes with `print!`, and `fail` writes with `println!` and `eprintln!`, which panic when the stream is closed. The `print` function of the same file already writes through a handle and turns a write error into exit code 1. After this mission, every write of `main.rs` goes through a handle the same way: help, version and failures into a closed stdout or stderr end without a panic, with the exit codes written below.

## Scope

**Out of scope.**
- Writes outside `main.rs`: the command modules return an `Output` and do not print.
- `run`'s session output: the session writes to the inherited stdio, not through `minifactory`.
- Any change to the text of help, version or failures.

**Accepted risks.**
- A write error on stderr cannot be reported anywhere: it is dropped, as `print` already drops it.

**Review focus.**
- A `print!`, `println!`, `eprint!` or `eprintln!` left in `main.rs`: milestone 1, checked by a search of the file.

## Milestones

1. **No panic on a closed pipe, tests first.** In `main.rs` (exists), `usage` writes help and version to stdout through a locked handle, as `print` does (exists, follow it); a write error ends with exit code 1 and no panic; a complete write keeps exit code 0. `fail` writes its line to stderr and, with `--json`, its value to stdout, through handles; a write error on either ends with exit code 1, the code a failure has today. The warnings `print` writes to stderr go through a handle too. No `print!`, `println!`, `eprint!` or `eprintln!` stays in `main.rs`. End-to-end tests in a new file `tests/cli/pipe.rs`, written first, each running the compiled binary with stdout or stderr connected to a pipe whose read end is closed before the binary writes: `decision --help` exits 1 and its stderr holds no "panicked"; `--version` the same; a failure (`show MIS-9999` in an initialised repository) with stderr closed exits 1 without a panic, and with `--json` and stdout closed exits 1 without a panic; with both streams open, `decision --help` still exits 0 and prints the same text as before. Each test fails before the change where the old code panics.

## Checklist

- [ ] `decision --help` and `--version` with stdout closed exit 1 and print no panic message, shown by end-to-end tests that fail before the change.
- [ ] A failure with stderr closed, and a failure with `--json` and stdout closed, exit 1 without a panic, shown by end-to-end tests.
- [ ] Preserved behaviour: with both streams open, help exits 0 and prints the same text, and the existing tests of the binary pass with their assertions unchanged.
- [ ] `main.rs` contains no `print!`, `println!`, `eprint!` or `eprintln!`, shown by `grep -nE '\b(e?print(ln)?!)' crates/minifactory-cli/src/main.rs` printing nothing.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

Choices made by the author: exit code 1 on any write error, as `print` does today, so the four output paths of `main.rs` behave alike. A closed pipe can be made in a test by spawning the binary with `Stdio::piped()` and dropping the read end before waiting, or by a shell pipeline into a command that exits at once; choose one and say which in the report. No new dependency. NB-0057 is settled here; the reviewer proposes it `fixed`. If a change is needed outside `touches`, stop and say so in the report.
