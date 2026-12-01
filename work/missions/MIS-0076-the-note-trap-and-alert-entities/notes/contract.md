# MIS-0076 contract

Each checklist line maps to tests. Variants listed; file in brackets.

1. Ids, kinds, state names (M1): id/tests.rs (kinds x3, parse/print, counters, work item refusal, serde), flow/tests.rs (state_names x3).
2. Store names and counters (M1): tests/store/objects.rs, three kinds x (ref, counter, named, folder, cross-folder refusal).
3. CLI show/log/logs x 3 ids, plain and --json for show (M1): tests/cli/read.rs; DBT/DEF/RSK show unchanged.
4. Preserved behaviour: count updates only (id 10->13, debt/defect refused 1+8->1+11, 9->12).
5. No `_ =>` added: cargo build + git diff grep.
6. Claim link refused to NTE/TRP/ALR: debt/tests.rs and defect/tests.rs loops over EntityKind::ALL (count updated).
7. write checks x3 types: plain_note, trap, alert tests (title, body, author, links, self-link, 5 roles x scopes).
8. Note events: 5 roles x Archived/MovedToProject; archived note; project scope move; backwards; refused leaves equal; validate cases; json; replay.
9. Trap events: same with Obsoleted + reason cases, NoteNotIn naming `active`.
10. Level values + near misses (parse and serde); NoEntityLink at write and validate; five roles.
11. Alert: 5 roles x 3 events; 3 statuses x 3 events; close before ack; validate cases; replay; json.
Ruling: milestone 1 tests and code share one commit, as in MIS-0075 (a new variant forces every exhaustive match, so tests-only cannot compile).
