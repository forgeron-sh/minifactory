status: code committed; one line blocked
tests commit: 90ea54c   code commit: 65b783a
counts: 7 new tests; 5 failed before the code, 7 pass after
surprise: a_drive_never_cleaned_reads_and_writes_as_before and a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned passed on the stubs: the first guards preserved behaviour, the second was green only because the stub returned Ok; the refusal tests fail on that stub
blocked: "Applying Cleaned twice is refused" needs a variant of progress::Refusal (progress.rs, outside touches); apply keeps the first time on a second Cleaned
next: once a Refusal variant is allowed, add it, make apply refuse a second Cleaned, add the unit test
status: closed after the widening (5a1a0c0)
tests commit: 88fb394   code commit: 1a306ee
counts: 1 more test, failed at 88fb394, passes at 1a306ee; 8 in all
