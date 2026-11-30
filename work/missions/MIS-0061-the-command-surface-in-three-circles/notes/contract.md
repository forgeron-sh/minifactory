# Contract, MIS-0061

Rows: requirement | variants | test (file) | ruling. Existing tests are rewritten on the new forms and keep their assertions.

## M1 run carries missions, --step one phase
- `run <MIS-ID>...` in the order given | one mission; two missions, second runs only after the first merged; a stop on the first ends the run (exit 1), second not launched | orchestrate.rs `run_two_missions_in_order`, `run_a_stop_on_the_first_mission_ends_the_run` | ruling: a stop ends the run, as the single-mission form does
- worktree, role whose turn, resume coder at round 0, read after each session, merge done, stop with reason and next | from ready, from review, from running round 0, from running round>0, from done, held, problem, draft, question, interrupt, signal-ended agent | existing orchestrate.rs tests, rewritten on `run <id>` | no assertion changed except names of commands
- `--step` takes the next phase, prints `next: minifactory run <MIS> --step` or the human's command | ready->coder, review->reviewer, done->merge, running round 0 resumes coder, next is the human's | orchestrate.rs `step_goes_coder_reviewer_merge`, `step_resumes_a_coder`, `step_names_the_human_when_the_next_phase_is_theirs` | exit 0 after a phase that ran, 1 when nothing could run or the session did not move the mission
- `--step` takes exactly one MIS-ID | zero ids, two ids | `step_takes_exactly_one_mission` | usage error, exit 2
- `--timeout`, `--dry-run` keep their meaning | timeout reaches the agent session; dry-run for each next phase (coder, reviewer, merge), launches nothing, `--step --dry-run` | existing run.rs dry-run tests on the hidden launch form + `run_dry_run_prints_the_next_phase` | ruling: the session child is `run <id> --launch <role>`, hidden; it is the launcher's internal entry, not a command a human is told about
- old forms removed | `run MIS-0001 coder`, `orchestrate MIS-0001` | `old_forms_are_refused` | exit 1 for the first (coder is no mission id), 2 for the second (milestone 2)
- `--lane` of the old form | not in the new public form; kept on the hidden launch form | | ruling: dropped from the human form; the mission names none
## M2 orchestrate carries the queue and re-reads it
- no mission argument | an argument -> exit 2 | `orchestrate_takes_no_mission`
- validated missions in turn, oldest validation first; current stop rules | question or problem left; other stop holds; interrupt ends | existing orchestrate_queue.rs tests, queue/tests.rs
- re-read after each mission; ends when none left that it has not stopped on | mission validated during the run is carried; a stopped mission is not retried; a merged one not re-queued | queue/tests.rs `next_*`, orchestrate_queue.rs `a_mission_validated_during_the_run_is_carried`
## M3 status, show, view --all, answer
- `inbox` -> `status` + one line counting running and queued, with `minifactory view` | no running/queued; some of each | inbox.rs renamed `status.rs`
- `board` gone; `show <MIS-ID>` prints what board printed; `--json` same | mission text; mission json; other entity unchanged; `board` refused | read.rs
- `overview` -> `view --all`, same behaviour | terminal or not, --json; `overview` refused | overview.rs
- `question answer` -> `answer <QST-ID> "<text>"`; `question ask` stays | `question answer` refused | questions.rs
- view's act on a question runs `answer` | view/act tests
## M4 abandon, accept writes AGENTS.md
- model: Abandoned human event accepted from draft, ready, running, review, held, problem; refused from done, abandoned; resolve unchanged | one test per state | flow.rs tests
- `mission abandon <MIS-ID>` human gate, refused while a session of it is live (end not recorded, heartbeat younger than 3x configured), reason + `minifactory logs <MIS-ID>` | with and without a live session; agent actor refused | tests/cli/abandon.rs
- `decision accept` writes AGENTS.md in the main tree after the record, one line "commit it", write failure is a warning | writes file; failure warns, accept still succeeds | tests/cli/agents.rs or decision tests
## M5 list filters
- `--state`, `--mission` | mission for question, session, fix, milestone; refused with a fix for missions, decisions, drives | read.rs
- `--json` one object per line | empty list, one, several | read.rs
## M6 help circles
- headings Work, Read in order; hidden commands; Agent heading first under MINIFACTORY_ROLE agent role | help text tests; hidden commands answer --help and run | tests/cli/help.rs
- exit codes in --help; usage error exits 2 | tests
## M7 instructions, guide, README
- four texts + guide + README name new commands; instructions test keeps passing | grep for removed names
