status: closed
tests commit: 4c623c8   code commit: 354987f
counts: 2 end-to-end new tests, both fail on 4c623c8; 1 unit test added with the code
ruling: the previous session is the latest by (started_at, id); why: start times have one-second resolution and ids are allocated in order; if wrong: none in practice
ruling: dry run adds a second `environment:` line and a JSON key only when the variable would be set; why: the existing dry-run test stays unchanged; if wrong: format change for consumers
next: none
