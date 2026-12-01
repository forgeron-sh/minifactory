# Contract, MIS-0067

Rulings
- R1. FLOW.md and the code launch fix rounds 1 and 2 with role `fixer` (turn() says Fixer; the coder only fits ready, merge round, milestones). DEC-0045's "the coder is called for a fix round 1 or 2" is read as: a launch of role fixer at round < MAX_FIX_ROUNDS resumes the coder's session. Round 3 fixer: fresh. Cost if wrong: rounds 1-2 start fresh.
- R2. "Last coder session" = session of role coder on the mission with the greatest (started_at, id). A fixer session never counts. Not falling back to an earlier coder session when the last has no id or another host.
- R3. "Moves the mission" = the board read after the process differs from the board read before the launch. Fallback only on `Ended::Exited` with a non-success status and an ending that is not Waiting. Timeout, interrupt, wait/launch failures never fall back.
- R4. The fallback line is written to the log of the resumed session (the one that failed), before its end is recorded, and is shown on stderr by warn_now. The fresh session is a normal session.
- R5. Randomness: `getrandom` (already in the tree through tempfile) in the CLI; the model builds the UUID v4 from 16 bytes and does no I/O.
- R6. Resumed session records role of the launch (coder or fixer), `agent_session` = `resumed` = the earlier id.
- R7. `resume`'s program is not a placeholder (as command's); its args are.

| # | requirement | variants | test |
|---|---|---|---|
| 1 | session gains agent session id + resumed id; old sessions read back without | both absent (old JSON), both present roundtrip, absent not serialized | model session/tests.rs |
| 1b | AgentSessionId is a v4 UUID | from bytes sets version/variant; parse rejects non-UUID | model tests |
| 1c | `{agent_session}` placeholder of command, resume, prompt; error lists it | command, prompt, resume; placeholders list | cli run/tests.rs |
| 2 | `resume` optional, validated like command | absent, valid, not a list, non-strings, empty/blank program, placeholder unknown | run/tests.rs |
| 3 | resume exactly when all hold | each false alone: resume unset, role (author/reviewer), fixer round 3, turn (ready/review), no coder session, last coder session without id, other host; true: coder milestones, coder merge round, fixer round 1, fixer round 2 | run/tests.rs |
| 4 | fallback | resume works (fake agent sees id); fails then fresh (line in log); other host fresh; no `resume`: unchanged | tests/cli/run_resume.rs |
| 5 | guide | text names flags and sentence | getting-started.md (read) |
