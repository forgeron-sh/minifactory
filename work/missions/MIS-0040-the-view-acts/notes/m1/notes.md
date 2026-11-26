status: tests committed
ruling: a digit fills only an empty answer line with an option at that number, otherwise it is typed; why: DEC-0028 says the digits fill the line, and an answer may start with a digit; if wrong: an answer cannot start with a digit that has a proposal
ruling: Ctrl-C quits in every mode; act keys also work from the detail, on the detail's item; h is bound on every queued row (the model refuses the states that cannot be held)
ruling: a blank answer or reason goes to the confirmation and is refused by the command's error at y, as the checklist says
surprise: the first commit splits the commands' functions into `_in` variants; behaviour-preserving, existing tests unchanged
next: write the code (act.rs, app.rs modes, draw.rs lines) until view::act_tests pass
