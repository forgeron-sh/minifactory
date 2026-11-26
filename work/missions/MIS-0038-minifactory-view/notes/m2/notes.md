status: closed
tests commit: f9217ab   code commit: a976019
counts: 16 new tests (14 in view/screen_tests.rs, 2 end to end), all pass; 2 already passed on the inert stub
ruling: an error from the store while the view runs ends the view with that error after the terminal is restored; why: DEC-0027 asks for restore "on an error from the store"; if wrong: keep the last reading and show the error in the header
ruling: in an open detail, up and down scroll it; why: a long board does not fit a screen and nothing else is bound there; if wrong: remove two arms in app.rs
ruling: the detail names the command of each act (answer, accept, reject, ready, release, resolve); why: DEC-0027 says the detail screen names them; if wrong: remove App::acts
ruling: ratatui with default features off and only `crossterm`; why: fewer crates; if wrong: none
surprise: `Terminal::draw` errors are not Send, so they are mapped to a Failure
evidence: a pty run of the binary (30x100) drew header, four sections and footer, entered and left the alternate screen and exited 0 on q and on Ctrl-C
next: report
