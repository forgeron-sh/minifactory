status: closed
tests commit: dc2e091   code commit: 90a6e11
counts: 10 new model tests (9 in the tests commit, 1 guard added with the code), 247 model tests pass
ruling: Hold also records reason and next; why: inbox and run read them without replay; if wrong: two extra snapshot fields
ruling: no snapshot validation of "held iff hold present"; why: SnapshotIssue is in progress.rs, outside touches; if wrong: a hand-edited held snapshot without a hold reads back and cannot be released
surprise: the CLI unit tests of the arms passed in the tests commit because the arms are real there; evidence: dc2e091
surprise: lib.rs re-export of Hold was outside touches; evidence: reverted in d50161b, CLI imports minifactory_model::flow::Hold
next: none
