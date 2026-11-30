status: closed
tests commit: see log "M3 tests"   code commit: see log "M3:"
ruling: `show <MIS-ID>` prints the board as it was printed, then, after it, what `show` printed of the mission (touches, lane, body, links); with --json the board's keys plus the old show keys; why: the coder, reviewer and author instructions read the objective and the checklist with `show <MIS-ID>`, and the board holds none of it; if wrong: delete `board_then_entity` in read.rs and give the instructions another way to read the body
ruling: `status` counts running missions as distinct missions with a session running or stale (as the view does) and queued as the queue of orchestrate
ruling: `view --all` conflicts with `--read-only`
surprise: instructions texts named board and question answer, so the instruction texts were changed in M3 (the embedded-texts test would fail otherwise); M7 completes the guide and README
next: M4 model Abandoned event, then CLI abandon and accept writing AGENTS.md
