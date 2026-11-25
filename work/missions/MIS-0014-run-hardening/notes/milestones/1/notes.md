status: closed
tests commit: 73a9c43   code commit: 4e20556, 6fe5f2d (cfg_attr only)
counts: 8 new unit tests (5 fail at 73a9c43), 3 new e2e tests (1 fails at 73a9c43), all pass at 6fe5f2d
ruling: /proc/self/status read in run.rs just before the spawn, not on --dry-run; why: a dry run launches nothing; if wrong: a dry run without /proc succeeds
ruling: stop_group split into a pure stop() in the tests commit, old behaviour kept; why: the KILL to an empty group is not observable from outside; if wrong: none at run time
surprise: sig_ign_with_none_set_ignores_nothing passes on the stub; evidence: the stub returns an empty mask, the test guards the empty case
surprise: the grace e2e test passes on old code; evidence: old code also sends KILL only after the group is empty, ESRCH has no visible effect; the unit test guards the fix
next: none
