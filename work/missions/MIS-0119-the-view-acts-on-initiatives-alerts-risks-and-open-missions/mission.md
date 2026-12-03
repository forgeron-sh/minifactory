+++
id = "MIS-0119"
title = "View: the acts of DEC-0068 on initiatives, alerts, risks and any open mission"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0068", "DEC-0028", "DEC-0061"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/decisions/DEC-0028-the-view-acts-through-the-commands.md",
  "crates/minifactory-cli/src/view/act.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
]
touches = [
  "crates/minifactory-cli/src/view/ledger_draw_tests.rs",
  "crates/minifactory-cli/src/view/act.rs",
  "crates/minifactory-cli/src/view/app.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/src/view/shell_tests.rs",
  "crates/minifactory-cli/src/view/ticket_tests.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/mission.rs",
]
drives = []
+++

## Objective

Today the view acts only on DEC-0028's table: a draft initiative, a raised alert and an open risk wait on the human with no key (`view/app.rs` filters the initiative out on purpose and has no kind for notes), `h` holds only a mission of `orchestrate`'s queue, and no key abandons a mission outside problem. After this mission the view binds the acts of DEC-0068's "Acts" table: `v` activates a draft initiative, acknowledges a raised alert and accepts an open risk; `d` finishes an active initiative; `x` abandons an initiative, closes an acknowledged alert and abandons an open mission with no live session; `h` holds any mission the model can hold. Each shows its command line, runs only on `y` (DEC-0028), calls the function its command calls, and shows its whole result in the result panel MIS-0118 adds. The human sees it on the Inbox, Missions, Initiatives and Notes pages and in the tickets of those records. This mission starts from MIS-0118 (and, before it, MIS-0116 and MIS-0117).

## Scope

**Out of scope.**
- The result panel itself and making the existing `_in` functions return the command's whole output, unsent line included: MIS-0118. This mission reuses both.
- The `next <command>` on rows, cards, ticket properties and the key line: MIS-0118.
- View acts for `note fix`, `mitigate`, `obsolete`, `archive`, `move-to-project`, `decision supersede`, drives, `run`, `orchestrate`, `merge`: DEC-0068 leaves them undecided; DEC-0028 keeps the last ones out.
- The initiative ticket's Gathers tab, the note pills and filters, the Notes rename: MIS-0121 and MIS-0117.
- Any change to the output, exit code or refusals of `initiative activate|done|abandon`, `note accept|acknowledge|close`, `mission abandon|hold`: the view calls them as they are.
- The help overlay line `a v x u d h   the acts of the selected item, each asks first` (`view/draw.rs`): it stays true, no key is added.

**Accepted risks.**
- The keys are chosen from the snapshot read at the last refresh: a record that moved since is offered an act its command then refuses. Accepted: DEC-0028 already shows the command's error and reads the store again; this mission proves it for each new act.
- "No live session" is judged at the snapshot's read time, the command judges it at its own `now`: a session that starts or goes silent in between is caught by the command. Accepted for the same reason.
- `h` on a running mission with a live session holds it while its agent works, as the command does: DEC-0068 binds `h` on any mission the model can hold.

**Review focus.**
- A mission's keys in each of its eight states, with and without a live session, and the same keys from the Inbox, Missions (board and list) and its ticket: milestone 2.
- `x` on an alert: bound on an acknowledged alert only, never on a raised one (see Notes): milestone 2.
- `d` on the Initiatives page: the act on an active initiative, the deletion of a saved view on any other row (DEC-0061): milestone 2.
- The command's own error, word for word, when the record moved between the confirmation and `y`: milestone 3.
- Read-only binds none of the new keys: milestone 2.

## Milestones

1. **Each new act has its command line and runs through its command's function, tests first.** `Act` (exists in `view/act.rs`) gains seven variants, each `{ id: String }`: `Activate`, `Finish`, `AbandonInitiative`, `Acknowledge`, `AcceptRisk`, `Close`, `AbandonMission`. `Act::command` gives, for example, `minifactory initiative activate INI-0001`, `minifactory initiative done INI-0002`, `minifactory initiative abandon INI-0001`, `minifactory note acknowledge ALR-0001`, `minifactory note accept RSK-0001`, `minifactory note close ALR-0002`, `minifactory mission abandon MIS-0005`. `Act::run` calls new functions on an opened store, each `(store: &Store, actor: Actor, input: &str) -> Result<Output>` after the pattern of `mission::ready_in` (exists): `initiative::{activate_in, done_in, abandon_in}`, `note::{acknowledge_in, accept_in, close_in}`, `mission::abandon_in`. Each command and its `_in` share one body, so the gate, the checks, the refusals and the output lines are the command's; the unsent line is added the way MIS-0118 adds it to the existing `_in` functions (exists after MIS-0118, reuse it). Unit tests first in `view/act_tests.rs`: the command line of each variant; `Act::run` as the human moves each record of the fixture (draft to active with the `drive DRV-NNNN INI-NNNN` line in the output, active to done, draft and active to abandoned, raised to acknowledged, open risk to accepted, acknowledged to closed, a draft, ready and held mission to abandoned); each refused for the five agent roles with the gate's message and nothing written. The CLI tests of these commands stay unchanged and pass. Leaves the keys to milestone 2.

2. **The keys follow the record, on every page and ticket that shows it, tests first.** `App::keys` and the key that starts an act (exist in `view/app.rs`) follow this table, for a record selected on the Inbox, Home's "Needs you", Missions (board and list), Initiatives and Notes, and for the open ticket of that record. Mission: draft `v validate, x abandon`; ready, running and review `h hold, x abandon`; held `u release, x abandon`; problem `d done, x abandoned` (unchanged); done while its merge is still to do (in `orchestrate`'s queue) `h hold`; done and merged, abandoned: none. `x abandon` is left out when a session of the mission is live, `Session::state` (exists) `Running` at the snapshot's read time; a stale or ended session does not remove it. Initiative: draft `v activate, x abandon`; active `d done, x abandon`; done, abandoned: none. Alert: raised `v acknowledge`; acknowledged `x close`; closed: none. Risk: open `v accept`; any other status: none. The other note types, sessions, drives, decisions and questions keep what they have. A mission's keys are the same from every place listed. `h` still opens the reason line and gives `--next "minifactory mission release <ID>"`. On Initiatives, `d` on an active initiative starts its act and the views line says `d done`; on any other row `d` deletes a saved view as before (DEC-0061, `App::d_acts` exists). Read-only binds none. Tests first on `TestBackend` and `App`: the table over every row of the `acting()` and `ledger()` fixtures, from each place, each key of `avxudh`, each failing before the code. Leaves running through `y` to milestone 3.

3. **From the key to the record, through the loop, tests first.** Through `event_loop` with the `Seen` world (exists in `view/act_tests.rs`): for each new act, the last row shows `<command>  [y] run, any other key cancels` and nothing is written; any key but `y` cancels; `y` writes what the command writes, the store is read again, and the result panel (MIS-0118) shows every line of the command's output, the `drive` line of `initiative activate` included, and, with an authority configured, `unsent <authority>` and `next minifactory sync`. When the record moved between the confirmation and `y`, the panel shows the command's own one-line error and nothing more is written: an initiative activated, finished or abandoned by the command in between; an alert acknowledged or closed in between; a risk accepted in between; a mission abandoned in between; a live session of the mission started in between (the error names the session and `minifactory logs <MIS-ID>`); an active initiative with a mission under way (`ledger()`'s INI-0002) on `d`. An agent role is refused for each new act with the gate's message. Each test is written first and fails before the code.

## Checklist

- [ ] On a selected mission, from the Inbox, Home, Missions board, Missions list and its ticket, `App::keys` is: draft `[v validate, x abandon]`, ready/running/review with no live session `[h hold, x abandon]`, the same with a live session `[h hold]`, held `[u release, x abandon]`, problem `[d done, x abandoned]`, done in the queue `[h hold]`, done and merged or abandoned `[]` (plus `a answer` first on a ticket with an open question, as today), shown by a unit test over every mission of `acting()` that fails before the change.
- [ ] A stale or ended session of a mission keeps `x abandon` bound (MIS-0002 of `seeded()`, review, stale reviewer), a live one removes it (MIS-0001, live coder), shown by a unit test.
- [ ] On a selected initiative, from the Inbox, Initiatives and its ticket: draft `[v activate, x abandon]`, active `[d done, x abandon]`, done and abandoned `[]`, shown by a unit test over the four initiatives of `ledger()`.
- [ ] On a selected note, from the Inbox, Notes and its ticket: raised alert `[v acknowledge]`, acknowledged alert `[x close]`, closed alert `[]`, open risk `[v accept]`, accepted risk `[]`, and `[]` for the debt, defect, note and trap rows of `ledger()`, shown by a unit test; `x` on a raised alert starts nothing.
- [ ] Each new act's confirmation is the last row `<command>  [y] run, any other key cancels` with the command lines of milestone 1, written records unchanged before `y`, and Esc or any key but `y` writes nothing, shown by `TestBackend` tests for the seven acts.
- [ ] `y` carries each act out: the record's status after it is the command's (`active`, `done`, `abandoned`, `acknowledged`, `accepted`, `closed`, mission `abandoned`) and the result panel holds every line of the command's output, `initiative activate`'s `drive DRV-NNNN INI-NNNN` line included, shown by `TestBackend` tests.
- [ ] With an authority configured, the panel of each new act ends with `unsent <authority>` and `next minifactory sync`, shown by a `TestBackend` test.
- [ ] When the record moved between the confirmation and `y` (the eight cases of milestone 3), the panel shows the command's own one-line error, nothing is written by the view, and the screen shows the record's new state at once, shown by `event_loop` tests that fail before the change.
- [ ] Each new act and `h` on a running mission are refused to the five agent roles (author, coder, reviewer, fixer, steward) with `is a human gate, which an agent session with a role never passes`, nothing written, shown by extending `an_agent_role_is_refused_by_every_gate_with_its_message`.
- [ ] `h` on a running, a review and a ready mission holds it with the reason typed and `--next "minifactory mission release <ID>"`, and the hold records the state it came from; `h` on draft, held, problem, merged done and abandoned starts nothing, shown by unit tests.
- [ ] On Initiatives, with the active initiative selected, `d` shows `minifactory initiative done INI-0002  [y] run, …` and the views line says `d done`; with the draft initiative selected, `d` deletes the current saved view of the human's as before, shown by a unit test.
- [ ] With `--read-only` and on a project opened from the selector, none of `v d x h` starts anything on any row or ticket of the Inbox, Missions, Initiatives and Notes, the key line binds none, and `y` writes nothing, shown by extending the read-only tests.
- [ ] Still unchanged: `a`, `v`, `x`, `u`, `d`, `h` on the records DEC-0028 binds give the same command lines and results, shown by the existing tests listed in Notes passing unchanged.
- [ ] `initiative activate|done|abandon`, `note accept|acknowledge|close` and `mission abandon` keep their output, refusals and exit codes: `tests/cli/initiatives.rs`, `tests/cli/notes.rs` and `tests/cli/abandon.rs` pass unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Context.** DEC-0068's "### Acts" table is the authority for the keys; DEC-0028 for how an act is asked, confirmed and carried out; DEC-0061 for `d` deleting a saved view where no act takes it. `view/act.rs` and `mission.rs` show the `Act` value and the `_in` pattern to follow. `act_tests.rs` holds the fixtures (`acting()`, `Seen`, `play`, `play_as`, `goto`, `with_y`) to reuse; `ledger()` in `view/ledger_tests.rs` (exists, reuse it, it is `pub(super)`) has draft, active, done and abandoned initiatives (INI-0001 to INI-0004, INI-0002 with missions under way), open and accepted risks, and raised, acknowledged and closed alerts.

**Built on MIS-0118.** MIS-0118 replaces the one result line with a panel that shows the whole result, and makes the `_in` functions return what the command prints, unsent line included. Reuse both; do not build another. If MIS-0118 is not merged, or its panel does not show the whole output of an act, stop and say so in the report. Its mission is `work/missions/MIS-0118-*/mission.md`; read it before milestone 1.

**Choices made by the author.**
- `x` on an alert is bound on an acknowledged alert only. DEC-0068's table says "raised or acknowledged alert", but the model refuses to close a raised alert (`Refusal::NoteClosedBeforeAcknowledged`, `minifactory-model/src/alert.rs`), and the `note close` help says "Close an acknowledged alert": a key on a raised alert would always fail. DEC-0068's own title is that the view follows the model. If the human decides otherwise, this is the line to change.
- `h` on a done mission only while its merge is still to do (it is in `orchestrate`'s queue), as today: the model holds any done mission, but holding a merged one stops nothing.
- "Live session" is the command's rule (`mission::live_session`: `Session::state` is `Running`), judged at the snapshot's read time, not "listed in `snapshot.running`", which includes stale sessions the command lets pass.
- A mission's keys come from its state, wherever it is picked: the Inbox row of an orphan (running, no live session) offers `h` and `x` like its card.
- Key labels: `activate`, `done`, `abandon`, `acknowledge`, `accept`, `close`, `hold`, `abandon` for a mission; problem keeps `abandoned`.
- The variant and function names of milestone 1 are fixed because tests name them.

**Existing tests this mission makes false** (searched with `git grep -n 'offer_nothing\|offers_no_key\|no_act_but_the_questions\|read_only_binds_no_act_key_on_any_ticket\|fn bound(\|fn bound_mission' crates/minifactory-cli/src`: 6 hits in 3 files, all below):
- `view/act_tests.rs`, `bound`: `(Waiting, "MIS-0005")` becomes `"vx"`, `(Waiting, "MIS-0003")` becomes `"ux"`; `(Queued, _)` follows the mission table. `bound_mission` becomes the mission table of milestone 2, with the live-session rule. `a_key_acts_only_on_the_item_kind_and_page_it_names` then holds with them.
- `view/act_tests.rs`, `a_raised_alert_is_listed_in_waiting_and_the_act_keys_offer_nothing_for_it`: the keys are `[('v', "acknowledge")]`, and `v` then `y` acknowledges it.
- `view/act_tests.rs`, `a_draft_initiative_offers_no_key_and_v_runs_nothing_while_a_draft_mission_keeps_v`: the keys are `[('v', "activate"), ('x', "abandon")]`, and `v` then `y` activates it; the draft mission keeps `v`.
- `view/shell_tests.rs`, `a_draft_initiative_and_a_non_blocking_question_are_inbox_rows_with_no_act_but_the_questions`: the initiative row binds `v` and `x`; the question half is unchanged.
- `view/ticket_tests.rs`, `read_only_binds_no_act_key_on_any_ticket`: the control column becomes MIS-0005 `"vx"`, MIS-0003 `"uax"`, MIS-0008 `"hx"`, "Active initiative" `"dx"`, "a live alert" `"v"`; the read-only half is unchanged.

**Searched and still true.** `git grep -n "Kind::\(Draft\|Held\|Problem\|Queued\|Proposed\|Question\)" crates/minifactory-cli/src` hits 10 files, but outside `view/app.rs` every hit is another enum (`EntityKind`, `TicketKind`, the ticket's `Kind`): the act kind of `view/app.rs` is matched only there. `git grep -n 'Act::' crates/minifactory-cli/src` hits `view/act.rs`, `view/app.rs`, `view/act_tests.rs`, `view/shell_tests.rs`, `view/ticket_tests.rs`, `view/ledger_tests.rs` (line 256, an answer that stays true) and `view/tabs_tests.rs` (line 442, a resolve that stays true); `view.rs` calls `act.run(store, actor)` (line 528), whose signature does not change: no other file. `d_acts` is read by `view/views_draw.rs`, which follows the keys and needs no change. `signal_tests.rs` presses `x` after an act on a decision whose loop has ended: still true. The `d` tests of `saved_tests.rs` and `tabs_tests.rs` run on Decisions, where no new act binds `d`: still true. `initiative::gate` and `note::moved` are private, called only in their files. The commands' public functions keep their signatures: `main.rs` is not touched.

**Siblings on shared files.** MIS-0121 (same wave) also edits `view/app.rs` (Enter on the Gathers tab, the session ticket) and the ticket tests: keep hunks to `begin`, `target`, `keys`, the act kind and `origin_of`. MIS-0117 renamed Notebooks to Notes and Settings to `,`; MIS-0118 changed the result in `view.rs` and `view/draw.rs`, which this mission does not touch.

**Stop conditions.** If a new act needs a file outside `touches` (for example `view.rs` to carry an act), stop and say so. If a command's existing CLI test fails after the `_in` split, the split changed the command: stop and say so.
