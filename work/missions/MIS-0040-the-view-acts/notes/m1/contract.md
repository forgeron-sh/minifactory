# Milestone 1 contract

Tests are in `view/act_tests.rs` (unit, on `Fixture`), driven through `event_loop` with a scripted input and a fixture `World` unless said otherwise.

| # | Requirement | Variants | Test |
|---|---|---|---|
| 1 | each act from its key to its record | answer (a, text, Enter, y), ready (v on draft), accept (v on proposed), reject (x on proposed), release (u on held), resolve done (d), resolve abandoned (x on problem), hold (h on queued, text, Enter, y; next = `mission release ID`) | `each_act_*` , store read back |
| 2 | key bound only for kind and section it names | every act key on every item kind: question, draft, proposed, held, problem, queued mission, running session, done mission | `a_key_on_the_wrong_item_does_nothing` (refs identical, no mode) |
| 3 | Esc and key other than y write nothing | Esc in input, Esc in confirm, other keys in confirm, per act | `esc_and_other_keys_write_nothing` (refs identical) |
| 4 | digits 1 to 9 fill the proposed answer | digit with an option, digit with none (typed literally), non-empty line (typed literally) | `a_digit_fills_a_proposed_answer` |
| 5 | blank answer or reason refused with the command's error | blank answer, blank reason, whitespace only | `a_blank_*_is_refused_with_the_commands_error` |
| 6 | agent role refused by the gate | every act under `Actor::Agent(coder)`; message is `require_human`'s | `an_agent_role_is_refused_by_every_gate` |
| 7 | race: answered by `question answer` between read and y | answer then y: command's error, next read shows answered | `a_race_shows_the_commands_error_then_the_new_state` |
| 8 | act is a value: command line and carry out | `command()` for all 8 acts, quoting of text | `the_command_line_of_each_act` |
| 9 | result line = first line of Output or error and cause on one line; store read again at once | success and failure | in 1, 7 |
| 10 | commands keep output and tests | existing suite passes unchanged | full run |

Rulings:
- A digit fills only on an empty answer line with an option at that number; otherwise it is typed. Cost if wrong: an answer cannot start with a digit that has a proposal.
- Ctrl-C quits in every mode.
- `h` is bound on every row of Queued (a mission); the model's own refusal shows for states that cannot be held.
- Act keys also work with the detail open, on the detail's item.
