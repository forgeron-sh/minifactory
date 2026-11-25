status: closed
tests commit: 50a893b   code commit: 27b1c4f
counts: 8 new end-to-end tests, all fail on 50a893b (unrecognized subcommand), all pass on 27b1c4f; 1 unit test of the front matter split
ruling: the refusal is notebook.rs's own `failure`, a copy of diff's; why: diff's is private and diff.rs is outside touches; if wrong: two copies to keep in step (notebook candidate)
ruling: a notebook never saved prints `<DRV> was never saved: no note`, exit 0
ruling: `--for` on an unknown mission fails with one line, as `show` does
ruling: the reason of an unreadable note is checked in this order: UTF-8, front matter, TOML, status, id, file
next: none, milestone closed
