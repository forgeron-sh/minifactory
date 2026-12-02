+++
id = "DEC-0064"
title = "The author lists the existing tests a mission makes false, and puts their files in touches"
status = "proposed"
kind = "process"
+++

## Context

Of the five missions run on 2026-12-02, three hit a file or a test the mission had not foreseen:

- MIS-0091: the fix of a blocking finding needed `crates/minifactory-model/src/drive.rs`, outside `touches`. The review went to "needs a human"; the loop (review, ruling, brief, fix, review 2) took 68 minutes.
- MIS-0095: the mission asked `show` to exit 0 on a missing fix item, which an existing test outside `touches` asserts the opposite of. The coder stopped, the human ruled, the line was dropped.
- MIS-0102: the mission removed the view's detail screen, and a test of it in `overview/screen_tests.rs`, outside `touches`, had to change.

Each could have been found before validation by searching the tests for the behaviour the mission changes.

## Choice

- Before writing the checklist, the `author` searches the repository's tests for every behaviour the mission changes or removes (the command and its output, the exit code, the screen, the function), and lists in "Notes for the coder" each existing test that will be false after the mission, with its file.
- Each such file is in `touches`. Each such test is named in a checklist line or in Notes as an assertion that changes, with its new expected result.
- When the existing test asserts what an accepted decision requires, the author does not write the mission against it: the mission stays `draft` and the conflict goes to the human.
- The `write-mission` self-check gains this line.

## Consequences

- `write-mission` changes; the instructions set takes a minor version (MIS-0111).
- A coder who still meets an unforeseen test stops as today; the reviewer names it in the review as a gap of the mission, not of the coder.
- Expected effect: fewer stops and "needs a human" verdicts; measured by counting them in `work/flow-log.md` notes.
