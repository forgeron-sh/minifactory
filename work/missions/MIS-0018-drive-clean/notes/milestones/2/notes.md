status: partial; blocked on deleting a ref
tests commit: 9624bac   code commit: 881896d
counts: 7 new tests; 7 failed before the code; 5 pass after, 2 fail on the content-ref deletion assertion only
surprise: append.rs nothing_writes_a_ref_but_the_one_transaction allows ref writes only in write.rs's transaction, whose Move cannot delete; write.rs is outside touches; evidence: crates/minifactory-store/tests/store/append.rs:438
blocked: deleting the content ref (milestone 2), dropping it on fetch (milestone 3) and the command end to end (milestone 4)
next: once write.rs may change, let transact delete (expected head, no new head), call it from clean_drive after the event, then milestones 3 and 4 from their contracts
status: closed after the widening (5a1a0c0)
code commit: 1a50452 (deletion through write.rs's one transaction, now Store::delete_refs)
counts: 7 tests, all pass
