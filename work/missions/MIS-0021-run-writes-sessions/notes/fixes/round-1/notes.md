status: closed
tests commit: 108aff2   code commit: 640bafa
counts: 4 new tests in tests/cli/run_sessions.rs; 3 fail on 108aff2's code (= dae99e1), the timeout guard passes there; 13/13 run_sessions pass on 640bafa
reproduction: notes/review-1/slow_authority.sh, delays 4 and 3, --timeout 6 (agent 2 s) and 2 (agent 0 s): exit=5, exited 5 in all four (before: exit=124, timed out)
checks on 640bafa: fmt ok, clippy ok, workspace tests ok (CLI unit 81, CLI e2e 207, model 211, store 140, doctests 1+2)
