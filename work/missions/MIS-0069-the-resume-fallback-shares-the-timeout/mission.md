+++
id = "MIS-0069"
title = "A failed resume and its fresh fallback share one timeout, the next round resumes the latest coder-lineage session, and the merge round's resume has an integration test (NB-0216)"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0045", "DEC-0042", "DEC-0021"]
context = ["CLAUDE.md", "work/decisions/DEC-0045-a-coder-session-is-resumed-when-the-agent-can.md", "work/notebook/NB-0216-resume-fallback-edges.md", "work/notebook/NB-0217-getrandom-comment-names-the-wrong-path.md", "work/missions/MIS-0067-the-coder-session-is-resumed/review.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/run_resume.rs"]
touches = [
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/Cargo.toml",
  "crates/minifactory-cli/tests/cli/run_resume.rs",
  "crates/minifactory-cli/tests/cli/merge_round.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

MIS-0067 built DEC-0045. Its review left three edges (NB-0216). The supervisor rules, on the human's delegation of 2026-12-01:

- **One budget.** `--timeout` bounds the whole phase: a resume that fails and its fresh fallback share it. The fallback gets what is left; if nothing is left, the phase times out as any phase does, without launching the fallback.
- **The latest session.** The session a later round resumes is the latest coder-lineage session of the mission that recorded an agent session id: the coder, or a fixer of round 1 or 2, including a fresh fallback. After a fallback, round 2 resumes the fallback's session, which holds the work of round 1.
- **A test of the merge round.** The merge round's resume gets an integration test, as the fix rounds have.

Do not touch `status.rs`, `view/` or `overview`: another mission changes them at the same time.

## Milestones

1. **One budget.** Integration tests with a fake agent that records its arguments and the time it starts: a resume that fails after most of the timeout leaves the fallback only the rest (the fallback is stopped at the phase's deadline); a resume that fails at the deadline launches no fallback and the phase ends as a timeout.

2. **The latest session.** Round 1's resume fails, the fallback runs; round 2 resumes the fallback's agent session id, not the coder's. Unit tests on the choice, and an integration test on the recorded arguments.

3. **The merge round.** An integration test: a mission whose merge conflicts opens a merge round, and the coder launched for it resumes the latest coder-lineage agent session with `resume`.

4. **Small fixes.** The comment on `getrandom` in `crates/minifactory-cli/Cargo.toml` says it comes through gix-utils, not tempfile (NB-0217). The guide's "Resuming the coder" paragraph says the timeout is shared and which session a round resumes, in one sentence each.

## Checklist

- [ ] Without `resume`, behaviour and output are unchanged.
- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0216 and NB-0217.

## Scope

- Out of scope: resuming the reviewer or round 3, other hosts, vendor-specific code.
- Review focus: the deadline arithmetic and the choice of session.
