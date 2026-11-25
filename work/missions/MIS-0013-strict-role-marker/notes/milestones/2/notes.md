status: code committed; one test outside touches fails
tests commit: 86a5be5   code commit: 9b05501
counts: 4 new tests in marker.rs, 3 rewritten; cli 139 of 140 pass
ruling: owned_by returns the actor, threaded to the boundary save of fix, milestone and review not-valid; why: one read of the marker, before any write; if wrong: a signature change in two private helpers
ruling: the dry-run test of run.rs also asserted the old rule; rewritten like the one the mission names
surprise: DRV-0001 is the mission's drive (imposed layout), created by mission new; evidence: first marker.rs run
surprise: boundary.rs a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged runs review not-valid with marker "human"; now refused; outside touches; "reviewer" in its place gives no warning, so the case needs the unset marker and a helper change
next: the human decides whether boundary.rs may change; then line 191 runs the human case with the marker unset
