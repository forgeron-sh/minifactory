+++
id = "MIS-0282"
title = "CLI: `minifactory doctor` checks that a machine can run the factory and says what is missing"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0110",
  "DEC-0111",
  "DEC-0113",
]
context = [
  "CLAUDE.md",
  "docs/self-hosting.md",
  "crates/minifactory-cli/src/machine.rs",
]
touches = [
  "crates/minifactory-cli/src/doctor.rs",
  "crates/minifactory-cli/src/doctor/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

To test the factory today a person needs to know what is missing before a run fails in the middle. After this mission `minifactory doctor` checks, one line each with ok, warn or fail and the fix: the server answers and the token is valid for the project, the project is added, `machine.toml` exists and parses, each pool's agent program is on `PATH` and signed in where the kind needs it (`cloud`: the claude.ai sign-in of DEC-0113), `git` and the code backend's credentials work for the project's repository, the `duckdb` binary is on the server's `PATH`, and a runner is registered. It exits non-zero on any fail and never changes anything.

## Scope

**Out of scope.**
- Fixing what it finds.

**Accepted risks.**
- None.

**Review focus.**
- A check that passes when the thing it checks is only configured: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The checks, tests first.** One function per check with a fake environment, then the command.

## Checklist

- [ ] Each check reports fail with its fix line when its condition is broken and ok when it holds, shown by one test per check.
- [ ] `minifactory doctor` exits 1 on any fail and 0 otherwise, shown by CLI tests against an in-process server.
- [ ] It writes nothing (no file, no event), shown by a test comparing the data directory before and after.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing.
- Name the branch `claude/mis-0282-...` so CI runs `check mission`.
