+++
id = "MIS-0013"
title = "CLI: refuse a role marker that is set but is not an agent role"
status = "ready"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0010", "DEC-0012"]
context = ["CLAUDE.md", "work/decisions/DEC-0010-human-gates-have-one-actor.md", "work/decisions/DEC-0012-an-unknown-role-marker-is-refused.md", "work/notebook/NB-0035-a-mistyped-role-marker-is-the-human.md", "work/notebook/NB-0058-a-role-marker-not-exactly-a-role-is-the-human.md", "crates/minifactory-cli/src/actor.rs", "crates/minifactory-cli/tests/cli/roles.rs"]
touches = ["crates/minifactory-cli/src/**", "crates/minifactory-cli/tests/cli/roles.rs", "crates/minifactory-cli/tests/cli/boundary.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/tests/cli/common.rs", "crates/minifactory-cli/tests/cli/marker.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

Today `Actor::from_marker` in `crates/minifactory-cli/src/actor.rs` reads any `MINIFACTORY_ROLE` value that is not exactly an agent role as the human, so `MINIFACTORY_ROLE=Coder minifactory decision accept DEC-0001` passes a human gate and `MINIFACTORY_ROLE=Coder minifactory diff DRV-0001` reads a drive kept from coders (NB-0035, NB-0058). After this mission, per DEC-0012, an unset marker is the human, one of the four agent words is that agent, and any other value makes every command that derives its actor refuse on one line, with exit 1 and nothing written. Read commands, which derive no actor, are unchanged.

## Scope

**Out of scope.**
- Any change to DEC-0010's two actors, to `require_human`, `require_role` or the drive readers rule: only how the marker is read changes.
- Read commands (`init`, `list`, `show`, `log`, `board`, `inbox`, `sync`, `search`): they derive no actor today and keep ignoring the marker.
- A marker that names an agent role but was set by a hand that should not have: DEC-0010 accepts detection after the fact.
- NB-0049 to NB-0054 (`run` hardening) and NB-0057 (help into a closed pipe): later missions.

**Accepted risks.**
- A non-UTF-8 value of `MINIFACTORY_ROLE` is refused like any other unknown value; its bytes are shown lossily in the message. Accepted: no agent role is written that way.

**Review focus.**
- A command that derives its actor and still reads a malformed marker as the human: milestone 2, one end-to-end case per command in the written set.
- A refusal that writes something before refusing (a ref, an object, a drive folder): milestone 2.
- `minifactory run` launched from a shell holding a malformed marker: milestone 2.

## Milestones

1. **Reading the marker, tests first.** In `actor.rs` (exists), reading the marker returns a result: unset gives `Actor::Human`; exactly `author`, `coder`, `reviewer` or `fixer` gives `Actor::Agent`; any other value, including the empty string, `human`, `human via mcp`, `Coder`, ` coder`, `coder ` and `agent:coder`, gives a refusal in the one-line form of `crate::failure::Failure` (exists, reuse), naming `MINIFACTORY_ROLE`, the value in quotes, the four accepted words, and as fix "unset MINIFACTORY_ROLE, or set it to one of them". `Actor::from_env` returns that result. The unit test `anything_else_is_the_human` asserts the rule DEC-0012 reverses: it is replaced by a test of the refusal for each value above and of `None` as the human, and the report says so. Unit tests written first, failing before the code. Leaves the commands to milestone 2.

2. **Every command that derives its actor refuses a malformed marker, end to end.** The written set is the commands whose code calls `Actor::from_env` at commit `08a2820`: `decision accept`, `decision reject`, `decision supersede`, `mission ready`, `mission resolve`, `milestone start`, `milestone tests-written`, `milestone implementation-done`, `milestone done`, `review valid`, `review not-valid`, `fix start`, `fix done`, `drive create`, `drive save`, `drive restore`, `drive status`, `diff` and `run`; if the code shows a call site not in this list, it joins the set and the report names it. Each refuses before reading or writing anything else, so a refused run leaves the repository unchanged. `run` keeps setting the exact role word in the child and removing the inherited value. End-to-end tests in a new file `tests/cli/marker.rs`, written first: for each command of the set, `MINIFACTORY_ROLE=Coder` exits 1 with one line naming the value, and `state_of` is unchanged; for the values of milestone 1, one command (`decision accept`) refuses each; with the variable unset, `decision accept` still passes as the human; `MINIFACTORY_ROLE=Coder minifactory list missions` still exits 0. The end-to-end tests that assert the old reading are rewritten to the new rule: `roles.rs` `anything_but_an_agent_role_marker_is_the_human` and, in `run.rs`, the malformed markers of `the_session_runs_in_the_current_directory_with_the_exact_role_marker`; the unset case of that test stays as it is.

## Checklist

- [ ] Reading the marker: unset is the human; each of `author`, `coder`, `reviewer`, `fixer` is that agent; each of `""`, `human`, `human via mcp`, `Coder`, ` coder`, `coder `, `agent:coder` is refused with one line naming `MINIFACTORY_ROLE` and the value, shown by unit tests that fail before the code.
- [ ] Each command of the written set in milestone 2 run with `MINIFACTORY_ROLE=Coder` exits 1 with one line on stderr naming the value, and the repository (`state_of`) is unchanged, shown by one end-to-end test case per command.
- [ ] `decision accept` refuses each malformed value of the first line, and with the variable unset still passes as the human, shown by end-to-end tests.
- [ ] Preserved behaviour: each agent word still gives that agent's rights (the existing tests of `roles.rs` for gates and owned steps, and of `drive.rs` and `diff.rs` for readers, pass with their assertions unchanged, except the two tests milestone 2 names).
- [ ] Preserved behaviour: `MINIFACTORY_ROLE=Coder minifactory list missions` exits 0 and prints the same as with the variable unset, shown by an end-to-end test.
- [ ] `minifactory run` started with the variable unset still gives the child exactly the role word, and started with `MINIFACTORY_ROLE=Coder` is refused before any session is launched, shown by end-to-end tests in `run.rs`.
- [ ] The replaced tests (`actor.rs` `anything_else_is_the_human`, `roles.rs` `anything_but_an_agent_role_marker_is_the_human`, the malformed cases of `run.rs` `the_session_runs_in_the_current_directory_with_the_exact_role_marker`) are listed in the report, each with the DEC-0012 rule that replaces its assertion.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0012 is why three existing tests change: their assertions encode the rule it reverses. Changing them is part of the mission and not a weakened assertion; every other existing assertion stays. NB-0035 and NB-0058 describe the defect; this mission settles both (the reviewer proposes them `fixed`).

Choices made by the author:
- The empty string is refused, not read as unset: a session whose marker was emptied is more likely a mistake than a human.
- `human` and `human via mcp` are refused: DEC-0010 has no human marker, and a human leaves the variable unset.
- The read commands keep ignoring the marker: they grant nothing.
- Refuse before any other work, so a refused command never writes half of anything.

`touches` covers all of `crates/minifactory-cli/src/` because each command module changes its call of `Actor::from_env`; change only that call and what propagates its error. Widened on 2026-11-25 after the coder stopped: `tests/cli/boundary.rs` passes the marker `human` to mean the human (line 191, through `same_but_warned`). It is in `touches` for a setup change only: the human runs with the variable unset (for example an optional marker on the helper), and every assertion of the file stays. If a change is needed outside `touches`, stop and say so in the report.
