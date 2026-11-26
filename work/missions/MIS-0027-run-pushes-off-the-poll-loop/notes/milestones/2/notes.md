status: closed
tests commit: 56bb3c8 (and 5bc06b7, measurement only)   code commit: b9134cc
counts: 6 new end-to-end tests in tests/cli/run_push.rs plus 1 ignored helper test; on the old code 5 fail, 1 passes (reachable authority, preserved behaviour)
ruling: each push opens its own Store on the pusher thread; why: Store is not Send; if wrong: a few ms per push
ruling: heartbeats and the end use Store::append without the store lock; why: Store::push holds the store-wide lock for the whole git push, so Store::writer would wait for the push on the poll loop; append moves one ref by compare-and-swap; if wrong: a reviewer wants the lock, and then the poll loop waits for every push again
ruling: a drive save due while this run's own push is busy waits for the next check after it; why: a save writes several refs and needs the lock; if wrong: saves are later by one push under a slow authority
ruling: the end save's push is waited for before the end is written, and that wait and finish share ten seconds; why: existing saved_before_the_end asserts the content reaches the authority in an earlier push than the end; if wrong: finish gets less than ten seconds after an end save
ruling: one push warning per session, built at the end, combining a failed push and an unended last push; why: existing a_slow_creation_push_does_not_time_out_an_agent_that_exits asserts one stderr line; if wrong: none
surprise: git runs core.sshCommand once with -G to probe the ssh variant before each connection; evidence: the transport log of the first red INT run, which passed on the old code because the probe was counted as a push; the transport now skips -G
surprise: an abandoned push leaves .git/minifactory.lock behind, and minifactory sync then reports it held; evidence: slow_authority.sh with 60 s, then sync in that repository
surprise: file times lag SystemTime::now by a few ms (coarse clock); evidence: ws.txt flake, fixed in 5bc06b7
next: none
