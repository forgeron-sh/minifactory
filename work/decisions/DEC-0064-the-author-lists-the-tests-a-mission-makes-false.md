+++
id = "DEC-0064"
title = "The author lists the existing tests a mission makes false, and puts their files in touches"
status = "accepted"
kind = "process"
+++

## Context

Of the five missions run on 2026-12-02, three hit a file or a test the mission had not foreseen:

- MIS-0091: the fix of a blocking finding needed `crates/minifactory-model/src/drive.rs`, outside `touches`. The review went to "needs a human"; the loop (review, ruling, brief, fix, review 2) took 68 minutes.
- MIS-0095: the mission asked `show` to exit 0 on a missing fix item, which an existing test outside `touches` asserts the opposite of. The coder stopped, the human ruled, the line was dropped.
- MIS-0102: the mission removed the view's detail screen, and a test of it in `overview/screen_tests.rs`, outside `touches`, had to change.

Each could have been found before validation by searching the tests for the behaviour the mission changes.

## Choice

- Before writing the checklist, the `author` searches the repository's tests, and the source files that decide the behaviour, for every behaviour the mission changes or removes: the command with its failure condition, the exit code, the screen, each function the mission changes and each symbol it removes. The searches use the behaviour's own words (`git grep -n '<symbol or condition>'`), not a bare command name, which returns hundreds of hits.
- The author lists in "Notes for the coder" each existing test that will be false after the mission, with its file, and the searches run with their hit counts.
- Each such file is in `touches`. Each such test is named in a checklist line or in Notes as an assertion that changes, with its new expected result.
- A mechanical check closes the step: every file outside `touches` that a `git grep` of the changed or removed symbols hits is in `touches` or named in Notes as a false hit with its reason.
- When the existing test asserts what an accepted decision requires, the author does not write the mission against it: the mission stays `draft` and the conflict goes to the human.
- The `write-mission` self-check gains this line.

## Consequences

- `write-mission` changes; the instructions set takes a minor version (MIS-0111).
- A coder who still meets an unforeseen test stops as today; the reviewer names it in the review as a gap of the mission, not of the coder.
- Replayed on the three missions above, searches on the behaviour's own words found the file or test of each, among 1 to 6 files, for 3 to 20 minutes of the author's time (`work/spikes/2026-12-02/SPK-DEC-0064.md`).
- Measure: per mission, the files of the final diff outside `touches`, the changed tests that Notes did not name, and the stops and "needs a human" verdicts, counted in `work/flow-log.md` notes.
