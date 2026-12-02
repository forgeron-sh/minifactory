+++
id = "MIS-0106"
title = "CLI tests: a slow fake authority is set after init, so no test waits out a slow transport in its setup"
status = "ready"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0066"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0066-a-test-has-a-time-budget.md",
  "work/spikes/2026-12-02/SPK-MIS-0106.md",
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

Eight CLI end-to-end tests set a slow fake ssh authority (`core.sshCommand` = `sleep N; false`, N in 3, 6, 8, 60) before `minifactory init --authority origin`. Since MIS-0090, `init` contacts the authority twice, so each spends 2×N seconds in its setup before the behaviour under test starts; the two with N = 60 take 130 s each. After this mission, `init` runs against a transport that fails at once, and the slow transport is set right after it. Each test still proves what it proves today. The spike of 2026-12-02 measured the eight tests saving 269.5 s of summed test time and the `cli` binary's wall time falling from 257 s to 191 s.

## Scope

**Out of scope.** `run_push::an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once`: its counter script already makes `init` fast, so it gains nothing (spike: 11.8 s to 11.7 s). Tests slow for another reason (the store's lock wait: MIS-0107; the `checks::` race: MIS-0108). Any change to `init`, `run` or the product. Splitting or renaming tests.

**Accepted risks.** After the change, five of the eight stay over the 10-second budget of DEC-0066 (12 to 28 s), because the slow push they prove takes that long by design: accepted, the reason is the behaviour under test, and the review lists them.

**Review focus.** A test whose assertion depended on `init` meeting the slow transport (for example one that counts `minifactory sync` warnings): milestone 1.

## Milestones

1. **The eight tests set the slow transport after `init`.** The helpers `with_ssh_authority` (in `run_push.rs` and `run_sessions.rs`) and `with_slow_authority` (in `run_sessions.rs`), and the inline setup of `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code`, add the remote, set a transport that fails at once (`false`), run `init --authority origin`, then set the slow transport the test asked for. Every assertion stays as it is. The coder lists the eight tests with their times before and after.

## Checklist

- [ ] `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` and `run_push::a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end` each take under 20 s alone, shown by `cargo test -p minifactory-cli --test cli -- --exact <name>` and its `finished in` time in the report (130 s each at the base).
- [ ] The six other tests whose setup used a 3, 6 or 8-second transport before `init` each take less time than at the base by 2×N seconds, within 1 s, shown by their `finished in` times alone, before and after, in the report.
- [ ] Preserved behaviour: the eight tests keep every assertion unchanged; `git diff` of the three files shows changes in the setup only.
- [ ] The two 130-second tests still fail when the bound they prove is broken: in a scratch edit not committed, the coder sets `LAST_PUSH` in `src/run.rs` from 10 s to 100 s, shows each test fail, and writes the output in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The spike's prototype is the change (`work/spikes/2026-12-02/SPK-MIS-0106.md`): 10 insertions, 4 deletions, every assertion unchanged.
- The eight tests: grep `with_ssh_authority(&` and `with_slow_authority(&` in the three files, and `core.sshCommand` in `run.rs`. Leave out the heartbeat interrupt test named in Scope.
- Run each test alone for the times; the summed `--report-time` needs `RUSTC_BOOTSTRAP=1` and is not required.
- The breaking edit of the fourth line makes each of the two tests take about 100 s; it is reverted, and `src/run.rs` stays out of the diff.
