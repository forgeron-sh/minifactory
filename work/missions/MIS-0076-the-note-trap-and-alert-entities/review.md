# MIS-0076 review

Reviewed head: dc70ebc (work c0c3ffd..dc70ebc).

Verdict: **valid**.

Blocking findings: none. Chores: none.

## Commands (at dc70ebc)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 476, cli e2e 666 (1 ignored), model 494, store 307, others 3; 0 failures.
- `git diff --stat c0c3ffd dc70ebc`: every file is inside `touches` or the mission folder. No dependency added. No added `_ =>` in code.
- Changed existing tests: only the count assertions named in milestone 1 (`debt/tests.rs`, `defect/tests.rs`: 9 to 12) and the added arm in `store/group.rs`. No assertion weakened.

## Checklist and covering tests

| Line | Covering tests |
| --- | --- |
| Ids, kinds, `ALL`, work-item refusal, `state_names` | `id/tests.rs`, `flow/tests.rs` |
| Store refs and counters | `tests/store/objects.rs` |
| CLI `show`/`log`/`logs` refusals | `tests/cli/read.rs` |
| Claim link refused | `debt::tests::a_fix_claim_links_*`, `a_stored_claim_holds_*` (fail under mutation C1) |
| Write rules, scopes, link to itself | `plain_note`, `trap`, `alert` `tests.rs` |
| Note, Trap, Alert role x event tables | see mutation table |
| `level` values and near misses, `NoEntityLink` | `alert/tests.rs`, `note` tests |
| Event before `written_at`, refused event leaves entity unchanged | `*_refused_event_leaves_*`, `*_before_the_time_written_*` |
| `validate` cases, replay, JSON round trip | `a_stored_*`, `replaying_*`, `*_round_trip_*` |

## What I tried to break

The coder did not show the new tests failing before the code (report, Rulings). The new modules do not exist at c0c3ffd, so I broke each rule in a scratch copy (`git archive dc70ebc`, own target dir) and ran `cargo test -p minifactory-model --lib`. Each mutation made at least one named test fail.

| Mutation | Result |
| --- | --- |
| Alert: `Acknowledged` allowed to reviewer | 3 failed (`acknowledged_and_closed_are_accepted_from_the_human_and_refused_to_the_four_agents`) |
| Alert: `Closed` allowed to reviewer | 2 failed (same test) |
| Alert: no entity link check at writing | 1 failed (`an_alert_with_no_entity_link_is_refused_at_writing`) |
| Alert: no entity link check in `validate` | 1 failed (`a_stored_alert_with_no_entity_link_is_invalid`) |
| Alert: close before acknowledgment allowed | 1 failed (`a_close_dated_before_the_acknowledgment_is_refused`) |
| Alert: `Closed` on a raised alert allowed | 3 failed |
| Alert: `Acknowledged` twice allowed | 1 failed |
| Alert `validate`: agent role on a record, close before ack, record before `written_at`, status/record mismatch, reason on a record | each 1 failed |
| Alert: event before `written_at`, move by any role, move on project scope | each caught |
| Trap: `Obsoleted` by any role, obsolete twice, move on project scope | each caught |
| Trap `validate`: role, no reason, bad reason line, time, active with record, obsolete without record | each 1 failed |
| Note: archive by any role, `validate` role, reason, time, open with record, move on project scope | each caught |
| `is_claim_link` accepting `Note` | 4 failed |

Two of my first mutations did not compile or were no-ops (non-exhaustive pattern); I redid them correctly and they are caught. I did not mutate the CLI and store arms: they are covered by the e2e and store tests, which pass, and no existing kind changed behaviour (all existing tests pass unchanged).

## Process checks

- Tests and code share one commit per milestone for milestones 2 to 4, and the failing-first evidence was not shown. The mission asked for "tests first, each failing before the code". The coder disclosed it. The mutation run above supplies the evidence, so this is a note, not a block.
- Public API: `Alert` fields are public, as for Debt and Risk; a caller can build an invalid value, and `validate` is the gate. No bypass found beyond that.

## Notebook candidates

- kind: process. Milestones 2 to 4 were committed tests and code together, with no failing-first run. Cheap fix for next time: write the tests against a stub that compiles, commit, then add the code. Evidence: report.md Rulings.
- kind: question. `alert.rs` `Alert::write` checks the link to itself before the entity link, so an alert linking only itself reports `LinkToItself`, not `NoEntityLink`. Consistent with the mission; recorded in the report.

## Notebook upkeep

None: the mission's notebook holds only `notes/contract.md`, which is not a note on touched files.
