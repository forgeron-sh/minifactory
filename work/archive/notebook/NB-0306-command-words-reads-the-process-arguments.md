+++
id = "NB-0306"
status = "open"
source = "MIS-0091 review 1, note 2"
file = "crates/minifactory-cli/src/main.rs"
commit = "e2a7104"
kind = "design"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`command_words` names the refused command from `std::env::args_os`, not from the arguments given to `run(args)`. An in-process caller of `run` with its own arguments, such as a unit test, would get the words of the test harness's command line in the steward refusal. The binary always passes its own argv, so normal use is not affected. Same family as NB-0267.

Pass the arguments `run` received to `command_words`; small.
