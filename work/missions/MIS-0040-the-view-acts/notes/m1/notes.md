status: tests committed
ruling: a digit fills only an empty answer line with an option at that number, otherwise it is typed; why: DEC-0028 says the digits fill the line, and an answer may start with a digit; if wrong: an answer cannot start with a digit that has a proposal
ruling: Ctrl-C quits in every mode; act keys also work from the detail, on the detail's item; h is bound on every queued row (the model refuses the states that cannot be held)
ruling: a blank answer or reason goes to the confirmation and is refused by the command's error at y, as the checklist says
surprise: the first commit splits the commands' functions into `_in` variants; behaviour-preserving, existing tests unchanged
next: write the code (act.rs, app.rs modes, draw.rs lines) until view::act_tests pass
status: code committed (draw of the input, confirmation and result lines is in this milestone because its tests read the screen; footer, strays and read-only text are milestone 2)
counts: 12 new act tests in view/act_tests.rs, all pass; crate suite 356 pass 1 ignored
surprise: the Script of screen_tests ended with `q`, which is typed in the input line and never quits; it now ends with Ctrl-C (setup only, no assertion changed)
next: milestone 2 tests: draw (footer keys, strays, read-only), signals, here guard, cli flag
