+++
id = "MIS-0118"
title = "View: the next command on every record that waits on the human, and an act's whole result in a panel"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0068", "DEC-0028", "DEC-0041", "DEC-0060"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/decisions/DEC-0028-the-view-acts-through-the-commands.md",
  "work/spikes/2026-12-03/view-model-delta.md",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view/act.rs",
  "crates/minifactory-cli/src/sync.rs",
]
touches = [
  "crates/minifactory-cli/src/view/ledger_draw_tests.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/sync.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/act.rs",
  "crates/minifactory-cli/src/view/app.rs",
  "crates/minifactory-cli/src/view/draw.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/view/pages.rs",
  "crates/minifactory-cli/src/view/ticket_draw.rs",
  "crates/minifactory-cli/src/view/next_tests.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/src/view/shell_tests.rs",
  "crates/minifactory-cli/src/view/ticket_tests.rs",
  "crates/minifactory-cli/src/view/selector_tests.rs",
]
drives = []
+++

## Objective

`minifactory status` prints, for each item that waits on the human and for each orphan (a mission `running` whose agent ended mid-way), the command that settles it: `next <command>` in the plain form, `→ <command>` in the human form (`Waiting::command` and two inline `minifactory run` lines of `status.rs`, exist). The view never shows it (audit gap 1), and an act from the view shows only the first line of its command's result and loses the unsent line that the command adds (audit gap 6, `view/act.rs:86-91`, `decision.rs:113-120`). After this mission the view shows the next command of each such record on its Inbox row, on the selected card or row of the other pages, in its ticket's properties and on the key line as `next <command>`, from the one function `status` uses; and an act from the view shows every line of its command's result, unsent line and `next minifactory sync` included, in a panel that stays until the next key. The human observes it in `minifactory view`; the tests observe it on `TestBackend`. It builds on MIS-0116 and MIS-0117 (wave A), and MIS-0119 (the new acts) builds on its panel.

**The next set.** In this mission, "a record with a next command" means exactly the records `status` prints a `next` line for, read from the same snapshot: each item of `status`'s gathering (a draft mission, a mission in problem, a held mission, a proposed decision, a draft initiative, an open question blocking or not, a raised alert) and each orphan. Every other record (a ready, running, in review, done or abandoned mission that is not an orphan, an accepted decision, an active initiative, an answered question, an acknowledged alert, every other note, every session, every drive) has none.

## Scope

**Out of scope.**
- The new acts of DEC-0068's Acts table (`v`, `d`, `x`, `h` on initiatives, alerts, risks and missions): MIS-0119. The keys bound today, and `App::keys()`, are unchanged here; the tests that assert no key is bound for a raised alert or a draft initiative stay as they are.
- The hold's reason in the mission ticket's properties, touches, decided decisions and the problem's last verdict: MIS-0121 (tickets). This mission adds only the `next` property, which MIS-0121 reuses.
- The kind glyphs of the Inbox, the Notes page, the Project page, Settings on `,`, the warning line under the project selector and the counts: MIS-0117. The phase and merge round on a card: MIS-0120.
- A next command for a record outside the next set, among them a mission that waits on a question (its question carries the command), a ready mission waiting for `orchestrate`, and a done mission waiting for its merge: DEC-0068 names the records the human must act on, and `status` lists no others.
- Running a next command from the view (`run`, `orchestrate`, `merge`, `sync`): DEC-0068 and DEC-0028 keep them outside.
- Any change to `status`'s plain, human or JSON output: its wording is the reference. The JSON of `status` keeps `next` for held missions only.
- The one-line messages that are not an act's result (a view saved or deleted, a refusal to change views, the selector's failure, the Settings file note): they stay on the status line as today.
- Home's "Needs you" card keeps one line per row with its short fact: the selected row's next command shows on the key line only, since the card shares its height with the forge (DEC-0062).

**Accepted risks.**
- On an Inbox row, a board card and a list row, a command wider than the room is cut with `…`: the key line and the ticket's properties show it whole.
- A result panel taller than the content area shows the lines that fit and `+N more` as its last line: no act bound today prints more than five lines (the longest is `decision accept` with an `AGENTS.md` note and an authority: four).
- On a narrow screen the key line leaves `next <command>` out when it does not fit beside the act keys and the way-out hint; it never cuts it.

**Review focus.**
- The wording of each kind in the next set equal to `status`'s, held mission with its recorded `next` and orphan included (milestone 1).
- The key line when the open ticket and the selection disagree, in read-only, and on a record outside the next set (milestone 2).
- The unsent line present with an authority and absent without one, from the view's store and not the process's working directory (milestone 3).
- The panel's long line wrapped whole, an error on one line, and the panel gone at the next key (milestone 3).

## Milestones

1. **One next-command function, used by `status` and the view, tests first.** `status.rs` gains one function that gives the next command of a record by its identifier, from `status`'s gathering and the orphans: `Waiting::command` (exists) for a gathered item, `minifactory run <MIS-ID>` for an orphan, none for any other identifier. The plain `next` lines and the human `→` lines of `waiting_output` call it, so the two inline `minifactory run` lines of `status.rs` and the one of `items` in `view/model.rs` go; `status`'s output is byte for byte unchanged. The view's snapshot answers the same question for any identifier from its `waiting` and `orphans` (exist), through that function. Tests first, in the new `view/next_tests.rs`: on a store with one record of each kind of the next set (a draft mission, a mission in problem, a held mission whose recorded `next` is not the release command, a proposed decision, a draft initiative, a blocking and a non-blocking open question, a raised alert, an orphan) the view's next command of each record equals the text after `next ` of its line in `waiting_output`'s plain form; and for a ready, a running non-orphan, a done mission, an accepted decision, an active initiative, an answered question, an acknowledged alert and a session, there is none. The existing `status` tests of `tests/cli/status.rs` pass unchanged.

2. **The next command on the Inbox row, the selected card or row, the ticket's properties and the key line, tests first.** Each Inbox row of a record in the next set gets a second line under it, `→ <command>`, dimmed and starting under the title, as `status`'s human form prints it; the Inbox moves and scrolls by record as today. On Missions (board and list), Decisions, Questions, Initiatives and Notes, the selected card or row of a record in the next set shows `→ <command>`: on a board card in place of the card's last line (lane and difficulty), on a list row in place of its pills; both come back when it is not selected. A ticket of a record in the next set (mission, decision, question, initiative, note) has `next <command>` as the last row of its properties card, wrapped on spaces to the card's width, never cut. The key line shows `next <command>` for the record the acts are for (the ticket on top, else the selected record of the content when the content has the focus, Home's "Needs you" included), after the act keys and before the screen's keys; the screen's keys give way before it, and it is shown whole or not at all. It shows in read-only too, since it runs nothing. A record outside the next set shows none of these. Tests first, in `next_tests.rs` on `TestBackend`: for each kind of the next set, the Inbox row's second line, the selected row or card, the ticket's property and the key line; a ready mission and an accepted decision selected show no `→` and no `next`; with a ticket open over a page whose selection is another record, the key line names the ticket's record; with `--read-only`, the key line still shows it and binds no act; at 200 columns a held mission's command is whole on the key line and in the properties card at the narrow width. The tests of Notes made false by the key line and the Inbox's second line (`shell_tests.rs`'s key line test, the two `selector_tests.rs` assertions) change in this milestone.

3. **An act's whole result in a panel, unsent line included, tests first.** `sync.rs`'s `unsent` gains a form that takes the store, and `unsent` calls it after opening the store, so the commands do not change; `Act::run` returns its command function's output passed through it, on the store the act ran on, for the seven acts bound today. After `y`, the view shows a panel over the bottom of the content, above the key line, titled with the act's command, holding every line of the result: the plain lines of the output in order, then each warning as `warning: <line>`; an error is its one line (`what: why; fix: ...`). A line wider than the panel wraps on spaces and is never cut. The panel stays until the next key, which then does what it does today; `result_line` goes. Tests first, in `act_tests.rs`: `decision accept` from the view on a store with an authority (a remote added and `set_authority`) shows in the panel, in this order, `decision DEC-0001 accepted Use X`, the `note AGENTS.md is not committed: ...` line whole, `unsent origin` and `next minifactory sync`, the same act without an authority has neither of the last two; an act refused (an agent's session) shows its one error line; a key after the panel removes it; and for each of the seven acts, `Act::run` on a store with an authority ends with `unsent origin` and `next minifactory sync`, and on one without ends with the command function's own last line. The tests of Notes made false by the panel (`shell_tests.rs` line 603, `ticket_tests.rs::acts_from_a_ticket_write_what_the_pages_write`, the rename in `act_tests.rs`) change in this milestone.

## Checklist

- [ ] For each of the nine records of the next set listed in milestone 1, the view's next command equals the text of its `next` line in `status`'s plain form on the same store, and for the eight records outside it listed there, there is none. Shown by a unit test in `view/next_tests.rs` that fails before the change.
- [ ] `status.rs`, `view/model.rs` and the view have one source for an orphan's command: `git grep -n 'minifactory run' -- crates/minifactory-cli/src/status.rs crates/minifactory-cli/src/view ':!*tests.rs'` gives one hit, in the next-command function, and `status`'s plain, human and JSON outputs are unchanged, shown by `tests/cli/status.rs` passing unchanged.
- [ ] On the Inbox, each row of the nine kinds has `→ <command>` on the line under it, and moving down one record moves the selection one record. Shown by a `TestBackend` test in `next_tests.rs`.
- [ ] On Missions (board and list), Decisions, Questions, Initiatives and Notes, the selected record of the next set shows `→ <command>` on its card or row, and a selected ready mission and accepted decision show no `→`. Shown by `TestBackend` tests in `next_tests.rs`.
- [ ] The ticket of a draft mission, a held mission, a proposed decision, an open question, a draft initiative and a raised alert has `next <command>` as the last property, whole at the narrow card width; the ticket of a ready mission and of a session has none. Shown by a `TestBackend` test in `next_tests.rs`.
- [ ] The key line shows `next <command>` for the open ticket's record when the page's selection is another record, for the selected record otherwise, also with `--read-only` (with no act key); it shows none for a record outside the next set. Shown by `TestBackend` tests in `next_tests.rs`.
- [ ] `y` on `decision accept` from the view, with an authority, shows a panel with the four lines of milestone 3 in order, the `AGENTS.md` line whole; without an authority, the first two only; an agent's refused act, one error line; the next key removes the panel. Shown by tests in `act_tests.rs` that fail before the change.
- [ ] `Act::run` for each of the seven acts bound today ends with `unsent origin` and `next minifactory sync` on a store with an authority, and with neither on a store without one. Shown by a unit test in `act_tests.rs`.
- [ ] Preserved behaviour: the keys bound, `App::keys()`, the confirmation line `<command>  [y] run, any other key cancels`, and the one-line messages that are not an act's result are unchanged; every existing test passes, apart from those named in Notes, each changed to its new result. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Start.** Start once MIS-0116 and MIS-0117 are merged, from the base, and read their diffs first: MIS-0117 renames Notebooks to Notes (the page is called Notes here), moves Settings to `,` (the key line test's expected text is the one it left), adds kind glyphs to the Inbox rows in `draw_inbox` and makes Home's "Running now" selectable. MIS-0120 runs beside this mission and also touches `draw.rs` (the card's corner), `ticket_draw.rs` and `app.rs`: keep each hunk local to the function this mission changes (`draw_inbox`, `draw_card`'s last line, `draw_list`'s pills, `draw_props`, `keys_of`, `draw_bottom`, `head_of`), so the second to merge rebases without conflict. MIS-0119 and MIS-0121 come after and reuse the panel and the `next` property.

**Why the context entries are there.** DEC-0068 "### The next command" and the last bullet of "### Acts" are the requirement. DEC-0028 line 50 says an act's result is one line: DEC-0068, accepted later and specific, replaces that for a successful result; an error stays one line as DEC-0028 says. The audit gives the file and line of each gap. `status.rs` holds `Waiting::command` and the orphan lines; `view/act.rs` the acts and `result_line`; `sync.rs` the unsent line, which today opens the store of the working directory.

**Choices made by the author.**
- The next set is exactly what `status` prints a `next` line for, so the view and the CLI cannot disagree (DEC-0068's consequence); records with a next step outside the view that `status` lists (an orphan, a held mission whose `next` is `run` or `merge`) are in it, and others are not.
- The Inbox row is two lines, the second `→ <command>`, because that is `status`'s human form; other pages show it on the selected card or row only, in place of the last card line or the pills, so no layout changes height.
- Home's card shows it on the key line only (see Out of scope).
- On the key line, `next <command>` follows the act keys and precedes the screen's keys, and is whole or absent. It is not an entry of `App::keys()`, which stays the act keys.
- The ticket property is the last one and wraps, so the whole command is readable at 28 columns.
- The panel shows the plain form, not the human form: the human form carries terminal escapes and `→` arrows, and the plain lines are the command's own words (DEC-0041).
- The next key after the panel both closes it and acts, as the result line does today.
- `unsent` keeps its signature; a second form takes the store, so the fifteen command call sites do not change.

**Existing code to reuse.** `Waiting::command`, `gather`, `waiting_output` of `status.rs`; `orphan_note`, `Snapshot.waiting`, `Snapshot.orphans` of `view/model.rs`; `Act::command`, `Act::run` and the `_in` functions; `sync::unsent`; `Store::set_authority` (needs a remote: add one with git in the fixture); `acting`, `seeded`, `goto`, `play`, `play_as`, `typed` of `act_tests.rs` and `tests.rs`; the alert of `a_raised_alert_is_listed_in_waiting_...`, `f.initiative`, and the orphan of `place_tests.rs:155` for the fixture of the next set; `clip`, `put_hints`, `boxed`, `draw_props`.

**Tests this mission makes false (DEC-0064).** Searches run: `git grep -n 'result_line' -- crates` 4 hits (`view.rs:85`, `:470`, `act.rs:86`, a comment), all changed here; `git grep -n 'sync::unsent' -- crates` 15 hits in command files, unchanged (the new form is added beside); `git grep -n 'minifactory run {}' -- crates` 4 hits: `status.rs:297`, `:350` and `view/model.rs:561` changed here, `orchestrate.rs:1273` a false hit (`orchestrate`'s own stop line, not `status`'s); `git grep -n 'lines().last()\|last_row(\|last_line(' -- crates/minifactory-cli/src/view` 29 hits, read one by one:
- `shell_tests.rs::the_key_line_has_the_prototypes_order_and_three_spaces_between_hints`, second assertion (Inbox, QST-0001 selected, 140 columns): the line becomes `a answer`, then `next minifactory answer QST-0001 <text>`, then the screen keys that fit at 140 columns in their order, `q quit` last. The first assertion (Sessions) is unchanged.
- `shell_tests.rs::the_mission_acts_work_from_missions_in_both_layouts_with_the_line_of_the_command` (line 603, `done.lines().last().starts_with(result)`): the result is the panel's first line; the confirmation assertion (line 594) is unchanged.
- `ticket_tests.rs::acts_from_a_ticket_write_what_the_pages_write`: `line_ticket == line_page` compared the last rows, which are now the two different key lines; it compares the panels' lines instead. The confirmation comparison is unchanged.
- `selector_tests.rs` lines 241 and 289 (`contains("minifactory mission ready MIS-0005")` after `v`): still true, but now true without a confirmation because the Inbox row shows the command; they check the last row is the confirmation line.
- `act_tests.rs::the_result_line_is_the_first_line_of_the_commands_output`: still passes (the panel holds the line); renamed to say the panel holds it.
- Not false: the other `last()` reads (`saved_tests.rs`, `settings_tests.rs`, `selector_tests.rs` read-only checks) assert one-line messages or notes, which stay on the status line or before the hints; `ticket_draw_tests.rs::a_mission_ticket_has_its_eight_properties_in_order...` searches in order and counts `none`, and the new last property keeps both true; `act_tests.rs` tests asserting `app.keys().is_empty()` for an alert and a draft initiative stay true since `next` is not in `App::keys()`.
- Mechanical check: any other view test that fails only because the key line now carries `next` or the Inbox row now has a second line gets the new expected text, and the report names it with its reason; any other failure is a stop.

**Stop conditions.** If giving the view the next command needs a change to `status`'s output, stop: its wording is the reference. If `unsent` cannot take the store without changing a command's output, stop and say why. If a file outside `touches` must change (another page's drawing, `overview/`), stop and say which. If DEC-0068 looks wrong on a point, stop and say so; do not edit it.
