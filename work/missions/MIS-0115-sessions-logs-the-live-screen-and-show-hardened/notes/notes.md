# Notes

milestone 1: tests 939906d, code e2d6af0; 6 new unit tests (logs/tests.rs), 2 new end-to-end tests (logs.rs)
- ruling: the copier holds the pending bytes of its stream (`LineBuffer`) and writes complete lines, and the full 64 KiB pieces of a line that goes on, under the log's lock; what `run` forwards is unchanged, by chunk; why: DEC-0038 keeps one file in arrival order; if wrong: a line over 64 KiB can still be cut by the other stream between its pieces (the accepted risk says pieces)
- ruling: `logs -f` warns with `warn_now` (stderr, one line) and exits 0 on a stale session; why: it reads and never writes (DEC-0053)
- surprise: the existing follow test started its session in 1970, which is stale by the reader's clock; its setup now starts the session now, assertions unchanged
- guards: the 200 KiB and last-line tests passed on the old code (preserved behaviour); the pieces-in-order, stale-follow and LineBuffer tests failed there

milestone 2: tests 125c9af, code 953a85b
- ruling: `Session::with_round`, `Recorder::start` takes `Option<u8>`; the round comes from the board the launch read (`None` for the steward)
- ruling: `round` is added to `show` only (plain line and JSON field), not to `session_detail`, so rows of `list sessions` are unchanged
- the end-to-end test asserts the rounds of three sessions (coder 0, failed resume 1, fallback 1)

milestone 3: tests 7c5f56d, code 6840c33
- ruling: the class is `drive::SaveClass` (the store error kinds `save_failure` maps, plus `Store` for the rest and `Setup` for what `save_folder` reads before the store); `SaveCause` adds a listing failure and a writer failure
- ruling: the folders `watch` made read-only are kept in the recorder and made writable at the end of the session, after its end is written
- surprise: a fixer launched after a reviewer already passed on the old code (NB-0225's path): its test guards preserved behaviour, as NB-0227's third point asked for a test

milestone 4: tests 16a8199, code fae253f
- ruling: a frame is compared by its rendered lines, not by the `Frame` value: a changed elapsed time is a change
- ruling: `Screen::stop` draws the frame only when nothing was drawn yet (a drawing already there may hold what the frame does not, such as a failed merge) and leaves one blank line; `run_one` and `step_one` call it on a stop. The queue (`orchestrate`) is unchanged
- surprise: the waiting-question scenario is a refused launch (the plan launches the coder, `run` refuses); the old code drew `● coder running` with an empty session there
- NB-0221: the two-mission test passed on the old code; closed obsolete naming it

milestone 5: tests 494bd9e, code 9a126f4
- ruling: the `rule` line of a mission keeps its form (`rule: …`), as the mission names four rows only
- the detail line of a mission is empty for the human form; the rows are spliced after the two header lines, so the plain and JSON forms are untouched
