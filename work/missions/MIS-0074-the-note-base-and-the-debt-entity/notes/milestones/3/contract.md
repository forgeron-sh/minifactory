# Milestone 3 contract

Tests are in crates/minifactory-model/src/debt/tests.rs.

| Requirement | Variants | Test |
| --- | --- | --- |
| Debt fields (id, base, status, priority, effort, claims, record) | all | a_debt_is_written_open_with_its_fields_and_no_claim |
| Debt::write runs milestone 2 checks | title, body, link path, commit, same links, author; scope: five roles x scopes | writing_runs_every_check..., writing_applies_the_scope_rules... |
| refuses a link to itself | itself refused, another debt ok | a_debt_cannot_link_to_itself... |
| DebtStatus ALL, as_str | three values, state_names, parse_state | the_status_values... |
| validate: title, body, author, links rules | each case, boundaries 120/121, 2048/2049 | a_stored_debt_that_breaks_a_rule_of_its_writing_is_invalid |
| validate: Initiative scope | refused; Project and any mission accepted | a_stored_debt_at_the_initiative_scope... |
| validate: link to itself | one | a_stored_debt_that_links_to_itself... |
| validate: claim by role other than coder/fixer | coder, fixer ok; author, reviewer, human refused | a_stored_claim_by_a_role... |
| validate: claim link kind | Code, FIX, MIL ok; Drive and each of the six other kinds refused; bad code link | a_stored_claim_holds_a_code_link... |
| validate: time before written_at | claim, record, equal ok | a_stored_time_before... |
| validate: status and record | open+record, fixed/obsolete without, role, no reason, bad reason, fixed with reason | a_stored_status_and_its_record_agree |
| new SnapshotIssue name the note by EntityId | text contains DBT-0001, one line | an_issue_names_the_note... |
| JSON round trip; priority huge / id DEC-0001 do not deserialize | open, claimed, fixed, obsolete, no priority; five bad values | two tests |
| no priority and no effort accepted | stored and deserialized with the fields absent | a_debt_with_no_priority... |

Ruling: validate also refuses a fixed debt whose record holds a reason (status and record disagree); why: only an obsolete debt has a reason, and no fold produces one; if wrong: a reviewer finds a rule the mission did not list.
Ruling: until milestone 4, apply is a stub that returns the debt unchanged; why: the Snapshot trait needs it and its tests are milestone 4.
