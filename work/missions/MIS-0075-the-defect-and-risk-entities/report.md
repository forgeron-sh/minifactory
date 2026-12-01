# MIS-0075 report

Complete: 15 of 15 checklist lines covered; format, lint and tests pass on the commit that carries this report (parent: the commit of milestones 3 and 4). Started from 2dd0cb6, which holds MIS-0074 as at b8033a8 (valid at review 1, no fix round).

## What was built

1. `EntityKind::Defect` (`DEF`, "defect") and `Risk` (`RSK`, "risk") sit after `Debt` in `ALL` (ten kinds). `DefectId` and `RiskId` come from `numbered_id!`; `EntityId` has both arms; `WorkItemId` refuses them; `state_names` is set as asked. Each exhaustive match in `id.rs`, `flow.rs`, `layout.rs`, `transport.rs` (no tampering finding; a `counter_moved_back` per counter; no mission), `tests/store/group.rs`, `read.rs`, `search.rs`, `logs.rs` and `debt.rs`'s `is_claim_link` has an arm of its own. `debts_not_kept` became `not_kept(kind, what)`, which names the kind in the plural from `EntityKind`'s name, so Debt's text is unchanged.
2. `note.rs` holds `Severity`, `Evidence` and `Actor` on the shape of `Priority`, with `NoteError::UnknownSeverity`, `UnknownEvidence` and `UnknownActor`. `Actor` is not re-exported.
3. `defect.rs`: `Defect`, `DefectStatus`, `DefectEvent`, with `FixClaim`, `StatusRecord`, `is_claim_link` and `is_reviewer_or_human` reused from `debt.rs` (the last two are now `pub(crate)`, unchanged).
4. `risk.rs`: `Risk`, `RiskStatus`, `RiskEvent`, and `SnapshotIssue::NoteGateRole` in `progress.rs`. `Accepted` requires `Role::is_human`; the four agent roles get `Refusal::NoteRole`.

## Checklist

| Line | Tests | Evidence |
| --- | --- | --- |
| 1 ids, kinds, `ALL`, work item, `state_names` | `id/tests.rs` (`a_defect_and_a_risk_*`), `flow/tests.rs` (`a_defect_has_the_states_*`, `a_risk_has_the_states_*`) | model tests pass |
| 2 store names and `named` | `tests/store/objects.rs` `ref_names_are_exactly_those_of_dec_0009` (rows added) | store tests pass |
| 3 `show`, `log`, `logs` | `tests/cli/read.rs` `show_of_a_defect_or_a_risk_*`, `log_of_*`, `logs_of_*`; the three Debt tests are unchanged | 662 pass |
| 4 preserved behaviour | only assertions changed: `ALL.len()` 8 to 10, claim-link counts `1 + 6` to `1 + 8` and `7` to `9` | `git diff --stat 2dd0cb6 HEAD` lists only `touches` files and the report |
| 5 no `_` arm | `cargo build`/`clippy --workspace --all-targets`; `git diff` has no added `_ =>` | clean |
| 6 claim link to `DEF-`/`RSK-` | loops over `EntityKind::ALL` in `debt/tests.rs` and `defect/tests.rs`, at `apply` and `validate` | pass |
| 7 values | `note/tests.rs`: round trips, near misses by `parse` and by deserializing, messages list values; `grep -inE "debt\|defect\|risk" note.rs` prints nothing | pass |
| 8 `Defect::write` | `defect/tests.rs` `a_defect_is_written_open_*`, `writing_runs_every_check_*`, `writing_applies_the_scope_rules_*` | pass |
| 9 defect events | `defect/tests.rs` claim, fix, obsolete, move, closed-status, time, refused-leaves-equal tests | pass |
| 10 defect `validate` | `defect/tests.rs` stored-rule tests, none-of-four-properties, replay claim then fix | pass |
| 11 risk roles | `risk/tests.rs` `mitigated_obsolete_and_moved_*`, `accepted_is_the_human_gate_*`, `an_obsolete_reason_*`, `moving_a_project_risk_*` | pass |
| 12 risk statuses and time | `risk/tests.rs` `only_an_open_risk_*`, `an_event_before_the_time_written_*`, `a_refused_event_leaves_*` | pass |
| 13 risk `validate` | `risk/tests.rs` `a_stored_status_and_its_record_agree`, `..._set_by_an_agent_other_than_a_reviewer_...`, `..._accepted_risk_set_by_any_agent_role_...` (message names DEC-0010), time, base cases, no severity or actor, replay of `Accepted`, JSON round trip, `"severity": "urgent"` refused | pass |
| 14 fmt, clippy, test | see below | pass |
| 15 report | this table | |

## Commands on the final commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 476, cli end-to-end 662 (1 ignored, as before), model 423, store 307, doc tests 1 and 2; 0 failed.

## Tests run against the code before the change

Not run in a separate worktree. The new tests name types that did not exist, so on the old code they fail to compile; see the next section.

## Commits that changed tests

Deviation from the skill: tests and code are one commit per milestone group, not a tests commit then a code commit. A test that names `EntityKind::Defect`, `Severity` or `Defect` cannot compile alone, and declaring empty items would have needed a panic or a wrong value. I did not see each new test fail on its own before the code. Commits: ee20428 (milestone 1), the milestone 2 commit, and the milestone 3 and 4 commit.

Existing tests changed, assertions only for counts that follow from `ALL`: `id/tests.rs` `ALL.len()` 8 to 10; `debt/tests.rs` the two claim-link counts (`1 + 6` to `1 + 8`, `7` to `9`); `tests/store/group.rs` one added arm; `tests/store/objects.rs` added rows and assertions. No assertion weakened.

## Decisions where the mission left room

- `not_kept` builds the plural as the kind's name plus `s`; this gives "debts", "defects", "risks". If a kind's name ever had an irregular plural, this would need a match.
- `list` and `search` of Defect and Risk return the same "not kept" failure as Debt (no `Stored` impl yet).
- In `Risk::validate`, a mitigated or obsolete risk checks role before time and a reason on a mitigated or accepted risk after them, as Debt does for `fixed`. An accepted risk checks the gate role first.

## Assumptions that turned out false

None.

## Not done, and why

Everything in the mission's Out of scope list.

## Notebook candidates

- `defect.rs` and `debt.rs` repeat `apply` and `validate`; the mission accepted this, a later hardening mission may factor them (`crates/minifactory-model/src/defect.rs`).
