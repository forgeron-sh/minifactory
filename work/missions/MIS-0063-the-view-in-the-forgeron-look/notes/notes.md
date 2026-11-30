# Notes MIS-0063

status: closed (milestones 1 to 5)
counts: 397 unit tests and 590 CLI tests pass on the final commit; new: 1 ui, 1 model rows, 10 layout, 5+1 orphan, 2 view --all
ruling: R1 to R8 in contract.md
surprise: the queue of orchestrate holds a running mission that has a live session, so it appears under RUNNING and QUEUED; evidence: view/layout_tests.rs rich fixture
surprise: tests/cli/view.rs waited for the word "Queued" of the old screen; evidence: pty tests failed until it waited for "QUEUED"
surprise: one CLI test (orchestrate_queue signal) failed once in a full run under load, passed alone and on a rerun; not touched by this mission
next: none
