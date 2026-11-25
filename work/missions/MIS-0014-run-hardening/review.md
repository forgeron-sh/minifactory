# MIS-0014 review

Reviewed head: `c4cbc39e91484c9a74f330444689980277534886` on `claude/mis-0014-run-hardening` (base `claude/charming-keller-nq6s5p`, pull request #31). The standard is `mission.md` at that head. Lane `full`. The branch did not move during the review.

Review started 2026-11-25 16:06 UTC, finished 16:16 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands, names the tests that change, and explains why no existing wording assertion changed (none asserted "centuries"; checked: the only occurrence at the base is the message in `run.rs`).

## Commands

At `c4cbc39`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 56 (cli unit), 147 (cli end to end), 174 (model), 0 + 121 (store), 0, 1, 2 (doc); 0 failed |
| `cargo test -p minifactory-cli --test cli -- run::`, five times in a row | 31 of 31 each time, 6.10, 6.09, 6.11, 6.13, 6.16 s |

## Checklist

U is the `tests` module of `crates/minifactory-cli/src/session.rs`, N `crates/minifactory-cli/tests/cli/run.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| HUP ignored: neither caught nor forwarded, session ends with its own code, which `run` returns; fails before | N `a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself` (with and without `--timeout`; asserts `SigIgn` has HUP and `SigCgt` has not on `run`'s pid, exit 5, `waited` printed) | yes; fails on the base code |
| Nothing ignored: HUP, INT, TERM forwarded as before | N `a_hangup_to_run_under_a_timeout_reaches_the_session` (exit 129); existing `an_interrupt_to_run_under_a_timeout_reaches_the_session`, `a_session_ended_by_a_signal_exits_as_a_shell_reports_it`, not in the diff | yes |
| `SigIgn` parser reads INT, TERM, HUP; malformed line refused on one line naming `/proc/self/status` | U `sig_ign_reads_int_and_hup_from_the_mask`, `sig_ign_reads_term_from_the_mask`, `sig_ign_with_none_set_ignores_nothing`, `a_malformed_sig_ign_line_is_refused_naming_the_file` (five masks), `a_missing_sig_ign_line_is_refused_naming_the_file` | yes |
| Empty group during the grace: no KILL; alive at the end: KILL; first case fails before | U `a_group_found_empty_during_the_grace_gets_no_kill`, `a_group_alive_at_the_end_of_the_grace_gets_kill`, `a_grace_the_clock_cannot_hold_kills_at_once`; N `a_session_that_ends_during_the_grace_exits_with_its_own_code` | yes; the first fails at `73a9c43` (`stop` with the old order) |
| Absurd `--timeout`: wrong role and unknown mission get their own refusal; fail before | N `an_absurd_timeout_does_not_hide_a_role_that_does_not_fit`, `an_absurd_timeout_does_not_hide_an_unknown_mission` (each with and without `--dry-run`; the unknown-mission line equals the one without `--timeout`) | yes; both fail on the base code |
| Clock refusal: no "centuries", same with `--dry-run`, launches nothing | N `the_clock_refusal_names_no_bound_in_years_and_launches_nothing` (both lines equal, `!setup.ran()`) | yes |
| Deadline computed after store, board, config | code: `run.rs` calls `deadline(...)` after `plan` and `ignored_signals`, right before `spawn_and_wait`; N `the_deadline_starts_after_the_config_is_read` (config is a FIFO written after 3 s, `--timeout 2`, exit 7) | yes; the test fails on the base code |
| Other existing `run` tests unchanged | `git diff` of N: only additions, plus the `AGENT_WAIT` block of the fake agent, which no existing test sets | yes |
| fmt, clippy, tests, code rules, five runs | commands above; no unwrap, panic, `let _ =` or unchecked index outside tests in the new code; `has` uses checked shifts | yes |
| Report maps each line | report table | yes |

## What I tried to break

Through the binary at the reviewed head, from tests added in a scratch worktree (not committed), each started through `/bin/sh -c "<trap> exec minifactory run MIS-0001 coder --lane full ..."` with the fake agent waiting 3 s then exiting 5:

- Ignored signal reaching the session (review focus 1), other signals of the class: `trap '' INT` + `--timeout 60` + `kill -INT`: exit 5, `waited`. `trap '' INT`, no timeout, `kill -INT`: exit 5. `trap '' TERM` + `--timeout 60` + `kill -TERM`: exit 5. All three ignored + `kill -HUP`: exit 5. Holds.
- Same without any trap: `kill -INT` gives 130, `kill -TERM` 143. Forwarding preserved.
- TERM ignored by the caller, then the timeout runs out with a session whose children ignore TERM (`AGENT_HANG`, `--timeout 1`): exit 124 after 3.0 s; leader gone, both children left as zombies of PID 1 killed by signal 9 (stat field 52 = 9). Holds: an inherited ignore does not survive the KILL.
- Refusal order (review focus 2), with `--timeout 18446744073709551615`: malformed id `MIS-x` gets the identifier refusal; role `human` the not-an-agent refusal; a config of `command = 3` the config refusal; a missing config the does-not-exist refusal. None mentions the clock; no session ran. Holds.
- Bypass: `spawn_and_wait` is the only path to `catch`, and `run` is its only caller; the mask comes from `ignored_signals`, read before any handler is set. The CLI is a binary crate: no outside caller. No scratch crate was needed, the invariants live in the binary.

## Process checks

- Tests before code: `73a9c43` before `4e20556` (milestone 1), `1d4fce8` before `eeb1c49` (milestone 2). `73a9c43` also splits `stop_group` into a pure `stop` with the old order (TERM, poll, `break`, KILL); I compared it line by line with the base: same behaviour, so it is the seam the unit test needs, not code of the milestone.
- New tests on the old code, in a worktree under the scratchpad with its own build directory: base code with the head's `tests/cli/run.rs`: 26 pass, 5 fail (`a_hangup_ignored_...`, both `an_absurd_timeout_...`, `the_clock_refusal_...`, `the_deadline_starts_...`); `a_hangup_to_run_under_a_timeout_...` and `a_session_that_ends_during_the_grace_...` pass, as preserved behaviour should. Unit tests at `73a9c43`: 5 fail (four parser tests and `a_group_found_empty_...`), 3 pass (`sig_ign_with_none_set_...` on the stub's empty mask, and the two KILL cases, preserved). Matches the report. Each tests commit compiles alone (`73a9c43` by the unit run, `1d4fce8` by `cargo build --all-targets`).
- Touches: code changes only in `session.rs`, `run.rs` and `tests/cli/run.rs`; the other files are the report and the milestone notes in the mission's folder.
- Changed existing tests: none; the fake agent gains an `AGENT_WAIT` block, setup only.
- No dependency added.

## Notebook candidates

```markdown
+++
id = "NB-0062"
status = "open"
source = "MIS-0014 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "c4cbc39"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A non-interactive shell starts a command run with `&` with INT (and QUIT) ignored. So `minifactory run MIS-0001 coder --timeout 600 &` from a script now leaves INT ignored in `run` and in the session: `kill -INT` on `run` no longer stops the session (reproduced: `trap '' INT`, `kill -INT`, exit 5 after the session's own end), where before `run` caught INT and forwarded it. This is what milestone 1 asks (an ignored signal stays ignored), and TERM and HUP still work, but a script that stops a backgrounded `run` with INT would now need TERM.

If the human wants INT to stay usable for backgrounded runs, a later mission would document TERM as the way to stop `run`, or treat INT apart; small, but it needs a decision.
```

## Notebook upkeep

- NB-0050 (`run` overrides an ignored signal): propose `fixed` by `4e20556`.
- NB-0053 (`stop_group` kills after the group is empty): propose `fixed` by `4e20556` for its first half; its second half (exit 124 by the session itself) is out of scope by the mission and needs no change, so the note can close.
- NB-0054 (timeout check order and wording): propose `fixed` by `eeb1c49`; its last remark (the grace overflow branch has no test) is now covered by U `a_grace_the_clock_cannot_hold_kills_at_once` through `stop`.
- NB-0049, NB-0051, NB-0052 name files this mission touched but are out of its scope: stay `open`.
