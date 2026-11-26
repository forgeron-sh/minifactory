status: closed
tests commit: dac4320   code commit: 835d810
counts: 5 new unit tests in run/push/tests.rs; 5 fail on dac4320 (stubs), 5 pass on 835d810
ruling: the pusher takes a Send closure, not a Store; why: gix is built without its parallel feature, so a Store holds Rcs and cannot cross threads; if wrong: none, the closure is the seam the fake uses
ruling: requests are a flag, not a count; why: each push sends every ref as it is when it starts; if wrong: fewer pushes, no lost record (accepted risk of the mission)
ruling: finish takes &mut self; why: failures of the last pushes are asked for after it; if wrong: none
surprise: clippy reports the pusher unused at 835d810, until milestone 2 wires it; evidence: cargo clippy at 835d810
next: none
