status: closed
tests commit: 94ba3bc   code commit: cda088b
counts: 15 new unit tests (queue and dispose); 13 failed on the empty declarations, 2 guard the default (Hold)
ruling: validation time is the `at` of the first `Validated` event of `store.log::<MissionSnapshot>`; why: it is what `minifactory log` shows; if wrong: none, the store already holds it
next: none
