+++
id = "MIS-0106"
title = "CLI tests: a slow fake authority is set after init, so no test waits out a 60-second transport"
status = "draft"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0066-a-test-has-a-time-budget.md",
  "crates/minifactory-cli/tests/cli/run_push.rs",
]
touches = [
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_push.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
]
drives = []
+++

## Objective

Six CLI end-to-end tests set a slow fake ssh authority (`core.sshCommand` = `sleep N; false`, N in 3, 6, 8, 60) before `minifactory init --authority origin`. Since MIS-0090, `init` contacts the authority twice, so each of these tests spends 2×N seconds in its setup before the behaviour under test starts. Two of them take 130 s each (N = 60). After this mission, `init` runs against a transport that fails at once, and the slow transport is set right after it; each test still proves what it proves today, and the six take about 280 s less in all. Shown by `--report-time` on the `cli` binary.

## Scope

**Out of scope.** Tests that are slow for another reason (the store's lock wait: MIS-0107; the flaky `checks::` test: MIS-0108). Any change to `init`, `run` or the product: this mission changes tests only. Splitting or renaming tests.

**Accepted risks.** None.

**Review focus.** A test whose assertion depended on `init` having met the slow transport (for example a test that counts `minifactory sync` warnings from `init` too): milestone 1.

## Milestones

1. **The six tests set the slow transport after `init`.** The two helpers named `with_ssh_authority` (in `run_push.rs` and `run_sessions.rs`) and the inline setup of `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` add the remote, set a transport that fails at once (`false`), run `init --authority origin`, then set the slow transport the test asked for. Every assertion of the six tests stays as it is. The coder lists the six tests with their `--report-time` before and after.

## Checklist

- [ ] `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` and `run_push::a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end` each take under 20 s, shown by `cargo test -p minifactory-cli --test cli -- --exact <name>` run alone, and by `--report-time` in the report.
- [ ] The four other tests that call a `with_ssh_authority` helper with a 3, 6 or 8-second transport each take less time than at the base commit by at least the 2×N seconds `init` spent, shown by `--report-time` before and after in the report.
- [ ] Preserved behaviour: the six tests keep every assertion unchanged; `git diff` of the three files shows changes in the setup only.
- [ ] Each of the six tests still fails when the behaviour it proves is broken: for the two 130-second tests, the coder removes the product's ten-second bound on the last push in a scratch copy (not committed) and shows each test fail, and writes the output in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Cause, measured on 2026-12-02: `init --authority origin` with `core.sshCommand = "sleep 3; false"` takes 6 s, two transport calls. With `sleep 60`, 120 s of the 130 s.
- Six tests: grep `with_ssh_authority(&` (five calls) and `core.sshCommand` in `run.rs` (one inline setup).
- The breaking check of the fourth line is a scratch edit you revert; say in the report what you changed and how each test failed.
