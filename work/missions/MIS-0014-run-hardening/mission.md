+++
id = "MIS-0014"
title = "run: keep ignored signals ignored, no KILL into an empty group, timeout checked after the reads"
status = "draft"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0010"]
context = ["CLAUDE.md", "work/missions/MIS-0010-run-an-agent-session/mission.md", "work/missions/MIS-0010-run-an-agent-session/review-2.md", "work/notebook/NB-0050-run-overrides-an-ignored-signal.md", "work/notebook/NB-0053-stop-group-kills-after-the-group-is-empty.md", "work/notebook/NB-0054-timeout-check-order-and-wording.md", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/run.rs"]
touches = ["crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

`minifactory run` (MIS-0010) launches an agent session and waits for it. Three of its review notes are settled here. NB-0050: `run` registers handlers for INT, TERM and HUP even when its caller started it with one of them ignored, so `nohup minifactory run` does not protect the session. NB-0053: after a timeout, `stop_group` sends KILL to the process group even when it has just seen the group empty. NB-0054: the timeout is checked before the mission and its turn are read, so an absurd `--timeout` hides a wrong role or an unknown mission, its message says "a few centuries" for a limit that is far larger, and the deadline starts before the store and the config are read. After this mission, each of these behaves as stated in the checklist, observed through the binary and the unit tests of `run`.

## Scope

**Out of scope.**
- NB-0049 (a descendant that calls `setsid` escapes the timeout): it needs a subreaper or a cgroup; a later mission.
- NB-0051 (two runs of one role both launch) and NB-0052 (the agent config is writable by the sessions): each needs a decision first.
- The second half of NB-0053 (a session that exits 124 by itself looks like a timeout by its code): the JSON `status` already says `"timed out"`; no change.
- The grace overflow branch of `stop_group` named in NB-0054: the grace is a constant, so the branch is unreachable without injecting a clock; no test is required for it.
- Signal handling on systems other than Linux: see Accepted risks.

**Accepted risks.**
- Knowing that a signal is ignored at startup needs its disposition. With `unsafe_code` forbidden in the workspace, it is read from `SigIgn` in `/proc/self/status`, which exists on Linux only. On other Unix systems `run` keeps today's behaviour (it catches all three). Accepted: CI and the supported setups run Linux.

**Review focus.**
- A signal ignored by the caller still reaching the session through `run` (milestone 1, through the binary with a real signal).
- A refusal order that still lets the timeout hide a wrong role or an unknown mission (milestone 2).

## Milestones

1. **An ignored signal stays ignored, and no KILL after an empty group, tests first.** In `session.rs` (exists), `run` reads at startup which of INT, TERM and HUP its process ignores, from the `SigIgn` mask of `/proc/self/status` on Linux; a signal ignored there is neither registered nor forwarded, so the session inherits it ignored; the others behave as today. If `/proc/self/status` cannot be read or parsed on Linux, `run` refuses to launch with one line naming the file. On other systems all three are caught, as today. In `stop_group`, when the group is found empty during the grace, no KILL is sent; KILL is sent only when the grace ends with the group still alive. Tests written first: a unit test of the `SigIgn` parser (a mask with INT and HUP set, with none set, a malformed line); an end-to-end test where `run` is started with HUP ignored (through `nohup`, or a shell `trap '' HUP`), receives HUP, and the session (a fake agent script, as `tests/cli/run.rs` does) runs to its end with its own exit code; the same test without the ignore still forwards HUP and the session stops; a test that a session that ends during the grace receives TERM and no KILL (the fake agent traps TERM, writes a mark and exits; the test checks it exited with its own code, not by KILL). Leaves the check order to milestone 2.

2. **The timeout is checked last before the spawn, with an exact message, tests first.** In `run.rs` (exists), the order of checks becomes: actor, role is an agent, mission identifier, store, board, turn (`fits`), config and plan, then the timeout; the deadline is computed from the instant just before the spawn, so the reads do not count against it. A timeout the clock cannot hold is refused with a message that no longer says "a few centuries": it says the value is past what the system clock can hold and gives as fix a timeout in seconds (no stated bound in years). `--dry-run` with such a timeout is refused the same way. Tests written first, through the binary: with `--timeout 18446744073709551615`, a role that does not fit the mission's state gets the turn refusal, and an unknown mission gets the unknown-mission refusal, not the timeout refusal; with a valid mission and role, the same timeout gets the clock refusal, whose text does not contain "centuries", and no session is launched. The existing timeout tests of `tests/cli/run.rs` keep their assertions, except one that asserts the old wording, which changes to the new text and is named in the report.

## Checklist

- [ ] Started with HUP ignored, `run` neither catches nor forwards HUP: the session receives no HUP from `run` and ends with its own exit code, which `run` returns, shown by an end-to-end test that fails before the change.
- [ ] Started with nothing ignored, `run` still forwards HUP, INT and TERM as before, shown by the existing end-to-end tests, unchanged, and by the HUP case of the new test.
- [ ] The `SigIgn` parser reads INT, TERM and HUP from a mask, and a malformed line is refused with one line naming `/proc/self/status`, shown by unit tests.
- [ ] After a timeout, a group found empty during the grace gets no KILL, and a group still alive at the end of the grace gets KILL, shown by tests that fail before the change for the first case.
- [ ] With an absurd `--timeout`, a role that does not fit the state and an unknown mission get their own refusal, not the clock refusal, shown by end-to-end tests that fail before the change.
- [ ] The clock refusal no longer contains "centuries", is the same with `--dry-run`, and launches nothing, shown by end-to-end tests.
- [ ] The deadline is computed after the store, the board and the config are read, shown by reading the code at the reviewed head and by a unit or end-to-end test the coder chooses and names in the report.
- [ ] Preserved behaviour: every other existing test of `run` passes with its assertions unchanged; the one wording assertion that changes is named in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `run` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

Context: MIS-0010 built `run`; its review-2 records the timeout fix these notes come from. `session.rs` and `run.rs` are the only code this mission changes. `unsafe_code` is forbidden in the workspace (root `Cargo.toml`), which is why the ignored signals are read from `/proc/self/status` and not with `sigaction`.

Choices made by the author:
- `/proc/self/status` rather than a new dependency: no crate reads a signal's disposition without unsafe code in this crate's dependency tree, and the file is stable on Linux.
- Refuse to launch when `/proc/self/status` cannot be read on Linux, rather than guess: a guess could forward a signal the caller ignored.
- The timeout last: a refusal about what the user asked (role, mission) is more useful than one about the clock.

Notebook notes: NB-0050, NB-0053 (first half) and NB-0054 are settled here; the reviewer proposes them `fixed`. NB-0049, NB-0051 and NB-0052 stay open and are not settled here. NB-0012 (never pass a caller string where git parses options) does not apply: no git call changes.

No new dependency. If one seems needed, stop and say so in the report. If a change is needed outside `touches`, stop and say so in the report.
