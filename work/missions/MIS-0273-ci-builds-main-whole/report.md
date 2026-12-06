# Report MIS-0273

A push to `main` now sets the scope to ALL, so every crate's tests run. The concurrency group is the commit sha on a push, and `cancel-in-progress` is true only for pull requests. The reviewer found that a per-ref group would still replace a queued run when a third push arrives, so the sha key is what makes two quick merges both run to the end. `work/FLOW.md` gains the rule that a pull request merges only on a head containing the current `main`, updated with `PUT pulls/{n}/update-branch` (a merge commit, never a force-push) and re-checked. The mission status moved from draft to ready, a file outside the listed touches, as the launch asked.

Checklist, line by line:
- Scope prints ALL on `main` and every crate's tests run: provable only after the merge, from the log of the run on `main`.
- Two pushes to `main` in a row both finish: provable only after the merge, from two run links.
- A pull request still cancels its own older run: the pull request group stays keyed by ref with cancel-in-progress true; proven by a second push on this pull request.
- FLOW.md names the rule and the `update-branch` call: shown by the diff.

Outside the touches, under Ely's authorization to widen them: `crates/minifactory-server/tests/server/ticket_follow.rs` held two copies of `job_log`, `workflow` and `rerun_failed` in the `Issues` test backend (a merge of #221 and the issues flow), so the server tests did not compile and `main` was red. The second copy is removed; the server tests build again.
