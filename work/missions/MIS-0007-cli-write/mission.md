+++
id = "MIS-0007"
title = "CLI: the write commands and the whole flow from the command line"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0002", "DEC-0003", "DEC-0006", "DEC-0009", "DEC-0010"]
context = ["CLAUDE.md", "docs/direction.fr.md", "work/decisions/DEC-0002-flow-and-roles.md", "work/decisions/DEC-0003-structured-progress.md", "work/decisions/DEC-0010-human-gates-have-one-actor.md", "work/missions/MIS-0006-cli-read/mission.md", "work/missions/MIS-0006-cli-read/report.md", "work/missions/MIS-0006-cli-read/review.md"]
touches = ["crates/minifactory-cli/**", "crates/minifactory-model/**", "crates/minifactory-store/**", "Cargo.lock"]
drives = []
+++

## Objective

Every step of the flow of DEC-0002 can be taken from the command line, by the role that owns it, and an agent session cannot take a human gate. A whole mission, from its creation to a valid verdict and to a problem after three rounds of fix, runs through the compiled binary in an end-to-end test on a temporary repository with a bare authority. This mission starts from `main` after MIS-0006 is merged.

## Milestones

1. **Create and validate.** `minifactory decision propose --title <t> --body <b>` allocates a `DEC-NNNN` and creates it `proposed`. `minifactory decision accept|reject <DEC>` and `minifactory decision supersede <DEC> --by <DEC>` are human gates. `minifactory mission new --from <plan.toml>` reads a plan (the mission's title, body and `decided` decisions, and its milestones each with a title and a body, in order), allocates a `MIS-NNNN` and one `MIL-NNNN` per milestone, creates the milestones, then the mission with its list, as a draft. A mission's plan is fixed when it is created, because the model has no event that changes a mission's list of milestones: changing a plan is a new mission. A creation that stops half way leaves milestones whose mission does not exist yet, which `list` reports and a retry reuses by not creating them twice. `minifactory mission ready <MIS>` is a human gate: it turns `Declaration::Validate` into a group, refuses a mission whose `decided` decisions are not all accepted, and refuses a plan with issues, naming them.
2. **The coder.** `minifactory milestone start <MIL>`, `tests-written <MIL> --files <path>...`, `implementation-done <MIL> --files <path>...` and `done <MIL>` map to the model's `MilestoneEvent`. The two hashes are computed by the CLI from the content of the given paths, in the model's `ContentHash` format, not typed by the agent. The last `done` of the mission goes through the board so the mission moves to review in the same group.
3. **The reviewer and the fixer.** `minifactory review valid <MIS>` and `minifactory review not-valid <MIS> --finding <text>...` map to `Declaration::Valid` and `NotValid`, allocating a `FIX-NNNN` for each finding. `minifactory fix start|done <FIX>` map to `FixEvent`. After the third round a `not-valid` leaves the mission in `problem`.
4. **Roles and gates.** Each command checks the actor (MIS-0006): the human gates (`decision accept|reject|supersede`, `mission ready`, and the human's decision after a `problem`) are refused to any `agent:<role>`, with the one-line error naming the command and the role; the coder commands are refused to any other role than `coder`, the fixer commands to any other than `fixer`, and `review` to any other than `reviewer`. The human can take any step, as DEC-0010 says: only a role marker restricts.
5. **Conflicts, locks and the whole flow.** Every write command takes the store-wide lock that MIS-0005 adds, so a half group can never be pushed by a concurrent `sync`. The CLI runs `git` for the store with the git configuration decided in this mission: it states, in the report, which user settings it keeps (credentials, URL rewrites) and which it overrides (`push.negotiate`), with a test for each override. A store conflict makes the command read the board again and try once more, at most three times, then fail with the one-line error and the new head. An end-to-end test with assert_cmd runs on a temporary repository with a bare authority: a human creates a decision and a mission with two milestones, accepts and validates it; a `coder` runs both milestones, with the tests-written hash changing between two runs to show it is read from files; a `reviewer` refuses once with two findings; a `fixer` handles both; the `reviewer` accepts, and the mission is `done`. A second test refuses three rounds and ends in `problem`. A third shows every human gate refused to every role, and `sync` carrying the whole history to a second clone.

## Checklist

- [ ] Every command of the five milestones exists, prints one line (or one JSON value with `--json`) and takes only identifiers the model parses.
- [ ] `mission new --from` creates the milestones and the mission, a plan with a gap or a duplicate is refused naming the issue, and no `milestone add` command exists.
- [ ] Every human gate is refused to every agent role, and every role-owned command is refused to the other roles, in tests that run the binary with `MINIFACTORY_ROLE` set.
- [ ] `mission ready` refuses a mission with a decision not accepted, and a plan with issues, naming them.
- [ ] The two content hashes are computed from files by the CLI, and changing a test file between two runs changes the recorded hash.
- [ ] A command that the model refuses writes nothing, checked by comparing the refs before and after, and the refusal names the expected step.
- [ ] The last milestone's `done` and the mission's move to review are one group in one atomic ref transaction.
- [ ] The end-to-end flow reaches `done`, and the three-rounds flow reaches `problem`, through the binary only.
- [ ] A second clone fetches the whole history through `sync`, and its `board` output equals the first clone's.
- [ ] Two writers racing on one entity through the binary: exactly one takes the step, the other retries and then reports the refusal of the model or the conflict, never a corrupted ref.
- [ ] The CLI uses anyhow and the libraries use thiserror; no unwrap, panic, unchecked index or `let _ =` on a fallible result outside tests; exhaustive matches without `_` on this project's enums; `clippy --workspace --all-targets -- -D warnings` passes.
- [ ] A new dependency (a hash function, if the model's `ContentHash` needs one) has its reason in `Cargo.toml` and no copyleft licence.

## Notes for the coder

Tests first, then code, at every milestone. The CLI stays a thin layer: rules come from the model, ref access from the store. Do not build a confirmation prompt, an MCP server, drive synchronization or the orchestration of agent sessions: they belong to later missions. If a command needs a model or store behaviour that does not exist, add it with its tests inside the touches and say so in the report.

Two things from the reviews of MIS-0005 and MIS-0006 are part of this mission. NB-0023: a fix item whose latest commit cannot be read must never let a board read as complete, so a write that advances a mission (the last `fix done`, a `review valid`) refuses when any item of its board is unreadable, with a test that fails before the code. NB-0028: when `sync` prints a fix for a diverged counter it names a `log` command that fails, so give a counter only the `git update-ref` line and take the first diverged entity ref for `log`, with a test that diverges a counter.
