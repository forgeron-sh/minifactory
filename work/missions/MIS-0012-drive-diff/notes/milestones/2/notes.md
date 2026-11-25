status: closed
tests commit: f96ad52   code commit: dd5564e
counts: 14 new tests; 13 failed on the stub, 1 passed there (an_unchanged_file_is_absent: the stub returns nothing); 14 pass on dd5564e
ruling: count 0 gives the line before as start (git's numbering); why: an added file reads `@@ -0,0 +1,N @@` as in git; if wrong: one line of `start`
ruling: headers always carry both counts; why: the mission writes the form with counts; if wrong: the format string in `text`
ruling: `text` drops `\n` only, a `\r` stays; why: a CRLF change stays visible; if wrong: one strip_suffix
ruling: `mod diff` carries `#[expect(dead_code)]` in main.rs; why: milestone 3 is blocked and clippy denies warnings; if wrong: removed when the command uses it
next: none for this milestone; milestones 1 and 3 wait on the human's answer in report.md
