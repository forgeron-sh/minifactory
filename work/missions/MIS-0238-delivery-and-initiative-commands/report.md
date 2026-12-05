# MIS-0238 report

The client now has `minifactory delivery` and `minifactory initiative`. Each move is one protocol call that the server judges, so an agent role refused a move gets the server's own gate failure (exit 1, one line, "moved on by the human alone"), and the client repeats no role rule. The steward writes a draft delivery with `delivery new`, marked `origin = steward`, and the server refuses it any initiative.

## What was built

- `delivery`: `list`, `show`, `new --title --goal [--initiative]`, `plan`, `start`, `review`, `done`, `abandon`. `start` activates the delivery and creates its drive in one write, as the old `initiative activate` did.
- `initiative`: `list`, `show`, `new --title --why --measure --target [--from] --to`, `plan`, `start`, `review`, `achieve`, `drop`, `measure <ID> <value>`, `retarget <ID> <target>`. Dates are `YYYY-MM-DD` or seconds. `retarget` is the command that lets the "an agent never changes the target" rule be shown.
- `plan` on either kind writes a proposed decision that authorizes the record, as MIS-0178 built. Open to every role, since a proposal moves nothing. The steward may not run it.
- `list initiatives` and `initiative list` now read initiatives: `read.rs` listed them as deliveries after MIS-0237.

## Differences from the mission text

- "Each move but the draft is refused to each agent role": `plan` is not a move, it writes a proposal, so the refused moves are `start`, `review`, `done`, `abandon` for a delivery and `start`, `review`, `achieve`, `drop`, `retarget` for an initiative. Accepting the plan is the human's, shown by `an_agent_may_propose_a_plan_and_the_human_alone_accepts_it`.
- A server refusal exits 1, not 3: the client does not know it is a gate, and the line carries the server's reason. Exit 3 stays for the refusals the client itself makes.
- The steward draft gathers no tickets or notes: a delivery holds no link since DEC-0063, and no ticket command exists to gather from yet (the mission's out of scope names it). The steward's goal text names the notes it groups.
- `done` does not check that no mission of the delivery is under way: the mission does not ask for it. Possible follow-up.

## Touches widened (authorized by Ely)

Outside the listed touches: `crates/minifactory-cli/src/read.rs` (initiative listing), `src/instructions.rs` (the steward's required words), `src/help.rs` (the two commands in a circle, an exhaustive test), `instructions/steward.md` (the command it writes with, the text version is not bumped), `tests/cli/main.rs` (module list), `tests/cli/help.rs` (the Work circle lists the two commands), and `work/missions/MIS-0238-*/mission.md` (status ready).

## Checklist

- `delivery plan` and `initiative plan` write a proposed decision naming the record, accepting it plans it: `a_delivery_plan_is_a_proposed_decision_and_accepting_it_plans_the_delivery`, `a_human_creates_plans_and_moves_an_initiative` (tests/cli/deliveries.rs, against an in-process server).
- Each move refused to author, coder, reviewer, fixer and steward, for both kinds: `each_agent_role_is_refused_each_delivery_move_with_the_gate_failure` and `each_agent_role_is_refused_each_initiative_move_with_the_gate_failure`, which loop over the five roles and check that the record did not move.
- `measure` by an agent updates `current` and appends to the history, a target change by an agent is refused: `an_agent_measures_an_active_initiative_and_cannot_change_its_target`. A reading of an initiative that is not active is refused: `a_reading_of_an_initiative_that_is_not_active_is_refused`.
- The steward writes a draft delivery with `origin = steward` and no initiative: `a_steward_writes_a_draft_delivery_marked_as_its_own` and `a_steward_writes_no_initiative_and_proposes_no_plan`. The fake agent of the mission is the test running the binary with `MINIFACTORY_ROLE=steward`.
- Dates: `initiative::tests::a_time_is_a_date_or_seconds` and `a_date_that_does_not_exist_is_refused`.
- `cargo fmt` done. `cargo test -p minifactory-cli --no-fail-fast`: the unit tests (675), the `cli` binary (565 with the help fix), `client`, `cache`, `sync` and `report` pass. Four failures are not from this change: `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, `events::every_builtin_view_answers_on_an_empty_server_warehouse` and `events::events_sent_to_the_server_are_answered_by_it` need the `duckdb` binary, absent here, and `debrief::each_ends_with_the_debrief_in_its_five_fields` reads `.claude/skills/run-bench/SKILL.md`, which this checkout lacks. Clippy and the full workspace suite are left to CI (project method).

## Tests removed

None.
