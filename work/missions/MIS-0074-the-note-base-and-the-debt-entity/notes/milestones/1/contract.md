# Milestone 1 contract

| Requirement | Variants | Test |
| --- | --- | --- |
| EntityKind::Debt, prefix DBT, name debt, in ALL (eight) | prefix, name, ALL membership and length | model id/tests.rs `a_debt_identifier_is_an_entity_kind_of_its_own` |
| DebtId from numbered_id!, own counter | parse, print, bad forms, other kinds refuse, next(), serde | id/tests.rs `a_debt_identifier_parses_and_prints_back`, `a_debt_has_its_own_counter`, `..._written_as_its_text` |
| EntityId::Debt | parse DBT-0042, kind(), Display | same |
| WorkItemId refuses DBT-0001 | one | `a_debt_is_no_work_item` |
| state_names(Debt) open, fixed, obsolete | names, parse_state | flow/tests.rs |
| Debt arm in id.rs, flow.rs, layout.rs, transport.rs, group.rs, read.rs, search.rs, logs.rs, no `_` | every match on EntityKind/EntityId/Named | `cargo build --workspace --all-targets`; diff has no added `_ =>` |
| store folder debts, refs, named | entity ref, counter ref, named both, misplaced ids | store tests/objects.rs |
| CLI show/log/logs DBT-0001 exit 1, one line | show (text, json), log, logs; list/search arms unreachable (return same failure as show) | cli tests/read.rs |
| Existing kinds unchanged | log, list, search output with a debt ref present | cli read.rs `a_debt_ref_does_not_change_...` (guards preserved behaviour, passes before the code only once it compiles) |

Ruling: the model tests of this milestone name `DebtId`, so the tests commit does not compile alone; the failure is a compile error naming `DebtId`. Why: the type is the subject of the tests; a stub would be the code.
