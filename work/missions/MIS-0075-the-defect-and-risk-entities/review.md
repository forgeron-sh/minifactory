# MIS-0075 review 1

Reviewed head: e874b16 (work: 2dd0cb6..e874b16).

**Verdict: valid.** No blocking finding. No chore: the report holds every section the mission asks for.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 476, cli end-to-end 662 (1 ignored), model 423, store 307, doc tests 1 and 2; 0 failed.
- `grep -inE "debt|defect|risk" crates/minifactory-model/src/note.rs`: no output.
- `git diff 2dd0cb6 e874b16 -- crates | grep '^+.*_ =>'`: no output. `git diff --stat` lists only files in `touches`, plus `report.md`.

## Checklist

| Line | Covering test (read) |
| --- | --- |
| 1 ids, kinds, `ALL`, work item, `state_names` | `id/tests.rs` `a_defect_and_a_risk_*`; `flow/tests.rs` `a_defect_has_the_states_*`, `a_risk_has_the_states_*` |
| 2 store names, `named` | `tests/store/objects.rs` `ref_names_are_exactly_those_of_dec_0009` |
| 3 `show`, `log`, `logs` | `tests/cli/read.rs` `show_of_a_defect_or_a_risk_*`, `log_of_*`, `logs_of_*`; Debt tests untouched |
| 4 preserved behaviour | diff of existing tests: only `ALL.len()` 8 to 10, claim-link counts `1 + 6` to `1 + 8` and `7` to `9`, one arm in `group.rs`, added rows in `objects.rs` |
| 5 no `_` arm | build and clippy clean; no added `_ =>` |
| 6 claim link to `DEF-`/`RSK-` | loops over `EntityKind::ALL` in `debt/tests.rs` and `defect/tests.rs` |
| 7 values | `note/tests.rs` round trips and near misses by `parse` and by deserializing; grep empty |
| 8 to 10 Defect | `defect/tests.rs`. `defect.rs` differs from `debt.rs` only by the names and the two extra properties (checked with a renamed diff), so Debt's rules hold |
| 11 to 13 Risk | `risk/tests.rs`; `risk.rs` read: time, then role (`Accepted` needs `is_human`), then status, then rules; `validate` has the `NoteGateRole` arm |
| 14 fmt, clippy, test | commands above |
| 15 report | present, maps each line |

## What I tried to break

- Scratch crate outside the repository, depending on the model by path. `Accepted` on an open risk: refused for author, coder, reviewer and fixer with `NoteRole`, accepted for the human; the result passes `validate`. A stored risk `accepted` by a reviewer, built through JSON: `validate` returns "RSK-0001 is accepted, set by reviewer: only the human sets that status (DEC-0010)". Severity `read-only` in JSON: does not deserialize. Obsolete with a reason holding a line break: refused. Nothing broke.
- Property texts with a space and near misses: covered by the tests in `note/tests.rs`, and the parsers compare against `as_str` exactly, so no normalization exists.
- Debt's claim-link rule after `EntityKind` grew: the two counts changed as the mission allowed, the rule's arm lists the new variants as refused.

## Process checks

- New tests against the old code (worktree at 2dd0cb6, own target dir): `tests/cli/read.rs` with the new cases runs 3 new tests, all FAILED on the old binary; `tests/store/objects.rs` does not compile (no `DefectId`, `RiskId`, `Defect`, `Risk`). The model's new tests name types that did not exist and so fail by not compiling. Not done one by one: each new model test failing on its own.
- Tests and code share one commit per milestone group (NB-0230). Each commit's tests could not compile alone, and the failure on old code is shown above, so this does not block.
- Changed existing tests: count assertions only, no assertion weakened.
- Public API: `is_claim_link` and `is_reviewer_or_human` became `pub(crate)`, not public. `Risk` fields are public, as `Debt`'s are, so a caller can build an accepted risk by hand; `validate` is the gate for stored risks, as for Debt. No new open trait or closure.
- No dependency added. No concurrency code changed, so the five-run concurrency step was not repeated.

## Notebook candidates

None.

## Notebook upkeep

None of the open notes concern files this mission touched in a way I could verify; no proposal.
