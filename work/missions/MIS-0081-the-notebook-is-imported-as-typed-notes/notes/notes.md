# MIS-0081 notes

milestone 1: status closed; tests commit a51e2c7; code commit 37712b8; 24 unit tests, 24 failed on the stub, 24 pass
milestone 2: status closed; tests commit a833efd; code commit d9749d9; 19 e2e tests + marker row + lock row, all failed on the binary without `note import`, all pass
milestone 3: status closed; tests commit a86fa0f; code commit 937ee15; 14 of 33 e2e tests failed on the code of milestone 2, 33 pass
ruling: id or status that is not a string is reported by `field` ("its id is not a string"); why: reuses the reader of `notebook`; if wrong: only the wording
ruling: a file skipped for another reason does not take its id from a later file with the same id; why: "met earlier" read as met by a file that can be imported; if wrong: one more skip line
ruling: a stored note of another type than the plan, linking the file, is `already` and is not moved; why: the plan's move may not exist for that type; if wrong: a hand-made note of the wrong type stays in its first status
ruling: a dry run counts what it would do under the words of the run (would-import in `imported`); why: a count of zero would hide the plan; if wrong: only the count line of a dry run
ruling: human form of a dry run has the same lines as a run (count, skipped, `→ minifactory notes --all`); why: milestone 2 states that form once; if wrong: the next-step line
ruling: dry run does not take the store lock; why: it writes nothing; if wrong: a dry run may read a note being written
surprise: the drive refuses a file that is not UTF-8 at save, so the skip "not UTF-8" is reachable by unit test only; evidence: `drive save` error in the first run of note_import.rs, the e2e case was dropped
surprise: `git log` of the branch shows a commit bdf13df "MIS-0082 draft" on top of mine, not made by this session
next: none
