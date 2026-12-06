# MIS-0220 report

## What was done

The human can answer a bench's workshop and choose, and a choice writes a proposed decision.

Model (`crates/minifactory-model/src/bench.rs`). A new event `Chose` (option, proposed decision, who, when) takes a `recommended` bench to `decided` and stores a `chosen` record on the bench. Both `Chose` and the workshop's `Feedback` are refused unless the actor is the human (`BenchError::NotHuman`), so the server enforces the gate and not only the CLI. A choice names a surviving option. A decided bench cannot be dropped.

CLI (`crates/minifactory-cli/src/bench/workshop.rs`).
- `bench feedback <BEN-ID> <TEXT> [--changed <TEXT>]` records a round with the human as author, place `feedback`, the text and what it changed. With `--changed` the bench goes back to `trying`, so the tries are measured again. Without it the bench stays in the workshop and the agent recommends next; sending every round back to `trying` would make the recommend stage unreachable.
- `bench workshop <BEN-ID> [--said <TEXT>] [--changed <TEXT>]` prints the bench's state, options with their measures, rounds and the next command, for the human's own Claude. With `--said` it records the answer with place `workshop`.
- `bench choose <BEN-ID> [--option <NAME>] [--add/--change/--end ...]` writes a proposed decision and marks the bench decided. The template comes from the bench: gain is what the chosen option measured, risk is the recommendation's confidence plus what the other options measured, size is by the number of delta entries (XS for one or none, S for two or three, M beyond), review condition names the bench's script, and `from` is the bench id. A tech bench with no delta given drafts the chosen library as `adopt`, numbered after the Architecture's last `LIB`. The bench is checked before a decision number is allocated, so a refused choice burns none.

All three refuse an agent role marker. The steward and agent permission tables in `cli.rs` list them as not allowed.

## Checklist

- Feedback records a round and sends the bench back to trying: `cargo test -p minifactory-cli --test cli bench` (`feedback_records_a_round_and_sends_the_bench_back_to_trying`, and `feedback_with_no_change_leaves_the_bench_in_the_workshop_for_the_recommendation`).
- Workshop prints the state and takes the human's answer, refused under an agent marker: `workshop_prints_the_state_and_takes_the_humans_answer`, `an_agent_role_cannot_answer_the_workshop_or_choose`; model: `an_agent_cannot_choose_or_answer_the_workshop`.
- Choose by the human writes a proposed decision adding the library, refused by an agent and when out of order: `choosing_a_recommended_bench_proposes_a_decision_that_adds_the_library`; model tests `the_human_chooses_a_recommended_bench_and_it_is_decided`, `a_choice_needs_a_recommendation_and_a_surviving_option`.
- Local gates: fmt; tests of the model (891 unit), protocol, CLI (558 end to end, 687 of 688 unit) pass. The server has 16 failures and the CLI one, all needing the `duckdb` binary that this machine lacks (warehouse, checks and query tests); they fail the same way on `main`. Clippy and the rest are left to the CI.

## Touches widened

Ely authorised widening on 2026-12-05. Files outside the listed touches: `crates/minifactory-model/src/stored.rs` (the new `chosen` field is reset when a bench is created) and `crates/minifactory-cli/src/decision.rs` (the delta parser is shared with `bench choose`) and `crates/minifactory-cli/src/main.rs` (the new commands are dispatched there).

## Tests removed

None.

## After the review

`choose` writes the decision once, outside the retries, and retries only the link on the bench, so a conflict cannot write a second decision. `feedback` records the round and the return to try as two writes, so a conflict on the second does not record the round twice. A model test for the refusal of an agent and CLI tests for the happy paths stand; a test that moves the bench's head between the two writes was not added.
