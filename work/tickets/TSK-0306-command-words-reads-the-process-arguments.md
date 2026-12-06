+++
id = "TSK-0306"
type = "TSK"
title = "command_words names the refused command from std::env::args_os, not from the arguments given to run(args)"
status = "triage"
priority = ""
source = "NB-0306, MIS-0091 review 1, note 2"
closed_by = ""
+++

## What

`command_words` names the refused command from `std::env::args_os`, not from the arguments given to `run(args)`. An in-process caller of `run` with its own arguments, such as a unit test, would get the words of the test harness's command line in the steward refusal. The binary always passes its own argv, so normal use is not affected. Same family as NB-0267.

Pass the arguments `run` received to `command_words`; small.

## Where

- Note: `work/archive/notebook/NB-0306-command-words-reads-the-process-arguments.md` (kind `design`)
- File: crates/minifactory-cli/src/main.rs
- Commit: e2a7104
- Actor: crafted
- Evidence: read only
- Disposition: none
