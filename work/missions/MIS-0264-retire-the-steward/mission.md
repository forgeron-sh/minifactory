+++
id = "MIS-0264"
title = "Triage: the steward is retired from the model, the server and the CLI, and its role becomes `triage`"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0114",
  "DEC-0065",
  "DEC-0092",
  "DEC-0110",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0114-the-steward-is-dropped-and-a-triage-agent-treats-the-tickets.md",
  "work/missions/MIS-0238-delivery-and-initiative-commands/report.md",
  "work/missions/MIS-0178-delivery-and-initiative-commands-and-the-steward/report.md",
  "crates/minifactory-model/src/role.rs",
  "crates/minifactory-model/src/rule/steward.rs",
]
touches = [
  "crates/minifactory-model/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/**",
  "instructions/**",
  ".claude/skills/**",
  ".minifactory/**",
]
drives = []
+++

## Objective

DEC-0114 drops the steward. After this mission nothing named steward is left in the code: `Role::Steward` is `Role::Triage` with the same project-bound handling (a session with no mission, a drive bound to the project, non-blocking questions at the project scope only), `Origin::Steward` is `Origin::Triage` and the server refuses an initiative written by it as it did for the steward, the `[steward]` table and `rule/steward.rs` and the every-N-missions rule are gone, `run --steward` is `run --triage` (a request, no more), `delivery new` takes `origin = triage` where it took `steward`, the factory agent list names `triage` in place of `steward`, and Settings drop the steward interval. `crates/minifactory-cli/instructions/steward.md` is replaced by `triage.md` holding a short placeholder text that MIS-0265 writes in full; the instructions version moves to the next minor and the changelog says so, and its entry also names the texts of the coder, fixer and reviewer that MIS-0184 changed without a bump (its report, "Not done").

## Scope

**Out of scope.**
- What the triage agent does and the job the server queues for it: MIS-0265.
- The `triage` and `triage_batch` Settings keys: MIS-0265 (this mission only removes the steward interval).
- Any migration of stored rows (DEC-0109).

**Accepted risks.**
- The `triage` agent exists after this mission with a placeholder text and does nothing until MIS-0265; nothing runs it meanwhile.

**Review focus.**
- A match on roles left with a `_` that now answers wrongly for `triage`: milestone 1.
- A test removed that was not about the steward, and a removed test missing from the report: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The rename and the removals.** Replace the role, the origin, the server rule and the CLI flag and verbs; delete the `[steward]` rule table, `rule/steward.rs`, the init text, the settings interval and `steward.md`; move every steward test to its `triage` equivalent when the behaviour stays, and remove it when the behaviour goes, listing each removed test under "Tests removed" with its reason.
2. **The instructions.** `triage.md` as a placeholder, the instructions version and the changelog, the factory agent list of `minifactory agents`.

## Checklist

- [ ] `git grep -i steward -- crates instructions .claude .minifactory` finds nothing but the changelog's history, shown by the command in the report.
- [ ] A session of role `triage` has no mission and its question is refused outside the project scope or when blocking, and any other role with no mission is refused, shown by the tests that guarded the steward, moved.
- [ ] The server refuses an initiative written by `triage`, and `delivery new` accepts `origin = triage` only, shown by server and CLI tests.
- [ ] `minifactory agents` lists `triage` and no `steward`, shown by a CLI test.
- [ ] Every removed test is named in the report under "Tests removed" with its reason, and `minifactory check mission MIS-0264` passes.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0184 and MIS-0238 are merged.
- The steward's traces are many (model role, drive, question, session, ticket gate, rules, view tests, bench text); `git grep -il steward` lists them. Touches are wide on purpose.
- Name the branch `claude/mis-0264-...` so CI runs `check mission`.
