# MIS-0020 notes

## Milestone 1
status: closed
tests commit: 6ff90b5   code commit: 25e7233
counts: 19 new tests; 14 failed on the tests commit, 5 passed there (they check the declared kind, identifier, state names, start for agent roles and a reader clock behind the heartbeat: declarations or stub behaviour that is already right); 211 model tests pass
ruling: workspace does not build at the milestone 1 commits, only minifactory-model; why: the mission gives the store and CLI arms to milestone 2; if wrong: the reviewer must build the model crate alone for those two commits

## Milestone 2
status: closed in src; tests binary blocked
tests commit: da145e2   code commit: 4de4484
counts: 6 new store tests; they did not build before the code (no Stored for Session, no layout arm)
surprise: crates/minifactory-store/tests/store/group.rs:125 matches EntityId exhaustively and needs a Session arm; that file is outside touches; evidence: cargo test --workspace on 4de4484
ruling: not edited; with the one-line arm applied locally and not committed, 140 store tests pass, 5 runs of the sync tests pass

## Milestone 3
status: closed
tests commit: e8f1b27   code commit: c9fc8ee
counts: 7 new CLI tests; 6 failed on the tests commit; the log test passed there because milestone 2 gave log its Session arm
next: a human answers the question in report.md; if yes, add the arm to tests/store/group.rs:125 and rerun cargo test --workspace
