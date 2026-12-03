+++
id = "MIS-0121"
title = "View tickets: a mission's touches, decisions, hold and verdict with Activity in sentences; a session's facts and drive; an initiative's Gathers; a question's links and rule; a drive's binding and caps"
status = "draft"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0068", "DEC-0060", "DEC-0032", "DEC-0047"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/decisions/DEC-0060-the-view-is-a-shell-of-pages.md",
  "work/spikes/2026-12-03/view-model-delta.md",
  "docs/prototypes/view-shell.py",
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-cli/src/view/ticket_draw.rs",
]
touches = [
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-cli/src/view/ticket_draw.rs",
  "crates/minifactory-cli/src/view/ticket_tests.rs",
  "crates/minifactory-cli/src/view/ticket_draw_tests.rs",
  "crates/minifactory-cli/src/view/ticket_facts_tests.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/time.rs",
  "work/missions/MIS-0121-the-tickets-show-what-the-model-holds/report.md",
]
drives = []
+++

## Objective

DEC-0068's section "Tickets" lists what five tickets of the view lack against the model; the audit `work/spikes/2026-12-03/view-model-delta.md` (rows "Mission ticket", "Session", "Drive", "Initiative", "Question", and gaps 4, 10, 11 and 17) cites the code. Today a mission ticket has no touches, no decided decisions, no hold reason and no cause for a problem, and its Activity tab prints bare event names (`review_requested`); a session ticket has one tab and no round, agent session, resume, drive or question; an initiative ticket does not show the notes it gathers, so a steward's draft cannot be judged; a question ticket hides its links and its rule; a drive ticket shows `lifetime`, which DEC-0047 made a consequence of the scope, and not what the drive is bound to or its caps. After this mission each of those tickets shows what the decision lists, read from the same store and words as `show`, `log` and `drive caps`, observed on `TestBackend` renders of the view. The mission runs in wave C: it starts from the tree where MIS-0116, MIS-0117, MIS-0118 and MIS-0120 are merged, and runs beside MIS-0119.

## Scope

**Out of scope.**
- The pills of an alert's level, a defect's severity and a debt's priority on Notes rows, and the Notes filters: MIS-0117.
- The Phases tab, the phase and merge round on a mission card, and the Live tab keeping the last ended log: MIS-0120. This mission does not change the mission's tab list or the Live tab.
- The next command in the ticket's properties, on the Inbox row, on the selected card and on the key line, the held mission's recorded `next` among them: MIS-0118. This mission adds the hold's reason only (see Notes for the stop condition).
- The new acts (`v`, `d`, `x`, `h` on initiatives, alerts, risks and missions) and their keys on tickets: MIS-0119.
- An initiative's drive and the open notes of its scope: not in DEC-0068's "Tickets".
- What superseded a decision, on the decision ticket: not decided (the audit lists it as not verified).
- Readable dates outside the session ticket: the Activity tab keeps the UTC time `log` prints, so a line of Activity and a line of `log` carry the same time; the drive History and the note and question tickets keep theirs.
- Interleaving other records' events (session starts and ends, questions, merges) into a mission's Activity: Activity lists the events of the mission's own log, as `minifactory log MIS-ID` does; sessions have their tab, and phases have MIS-0120's.
- Colouring the type word of a Gathers row as the Notes page colours its type pill: that mapping lives in `view/draw.rs`, which MIS-0117 owns; Gathers shows the word in the dim tone.

**Accepted risks.**
- At 80 by 24 the properties card and the side cards under it are cut at the bottom of the ticket by the existing clipping: accepted, every row is there from 30 rows down, and the order puts the facts a human reads first at the top.
- The agent session id (a 36-character UUID) is clipped in the narrow properties card (28 columns below 110): accepted, the wide card shows it whole and `show SES-ID` prints it.
- A mission whose log cannot be read shows the existing problem line and an empty Activity: accepted, the Overview's red line already says why.

**Review focus.**
1. A verdict `not valid` that lists both fix items and findings (as the fixtures of `act_tests.rs` write it) gets the fix-round sentence, not the last-round one: milestone 1.
2. The steward's session (no mission): its mission row reads `project`, and Enter on its Log tab opens nothing: milestone 2.
3. A gathered link that the ledger lacks, and a question link to a code path, which opens nothing: milestone 3.
4. A drive of scope `mission` whose mission the snapshot lacks, and a drive stored before caps (`caps` absent) whose caps come from its name: milestone 4.
5. The tab lists that change (session and initiative) and the existing tests that walked the old ones: milestones 2 and 3.

## Milestones

1. **The mission ticket shows its touches, decided decisions, hold reason, last verdict and Activity in sentences, tests first.** Under the Properties card, two side cards titled `Touches` (one row per glob, in the mission's order, `Icon::File` glyph) and `Decided` (one row `DEC-NNNN  <title>` per decided decision, the title from the ledger, the id alone when the ledger lacks it, `Icon::Decision` glyph), as the prototype's `mission_side` draws them (`view-shell.py:1336-1340`); an empty list shows one row `none`; a card whose rows do not fit shows those that fit with the last replaced by `+N more`, and a card with less than 3 rows of room is not drawn. A held mission gains the property row `held: <reason>` (orange) right after the state row. A mission in `problem` gains, after the state row, `verdict not valid · N findings` (`1 finding` when one, red) from the last `Verdict` event of its log, and its Overview starts with the heading `Blocking`, then each finding as `N. <title>` with its body wrapped under it, indented two columns, dim; a last verdict with no findings shows `The last verdict kept no findings.` under `Blocking`. Activity gives each event of the mission's log one line: a bullet, the sentence of the table in Notes, two spaces, the UTC time as `log` prints it, two spaces, the first seven characters of the commit; the sentence is clipped so the time and commit stay on the line when the tab is at least 60 columns wide. The sentence comes from a pure function over the typed record (`Record<Mission, MissionEvent>`) and its actor, with an exhaustive match on `MissionEvent`, `Verdict` and `Resolution`. Tests first, each failing before the code: a unit test of the sentence function for each row of the table; `TestBackend` renders of a mission with touches and two decided decisions (one the ledger lacks), of one with neither, of a held mission, and of `acting()`'s MIS-0007 in problem (its finding titles under `Blocking`, the verdict row); and the Activity of MIS-0007 with its literal sentences, newest first.

2. **The session ticket shows its facts with readable dates, a Drive tab, and Enter opens its mission, tests first.** `crate::time::readable(at)` exists and returns `YYYY-MM-DD HH:MM UTC` (seconds dropped), from the same calendar as `utc`. The session's properties, in this order: the state (exists), the role (exists), the mission as `MIS-NNNN  <title>` or `project` for the steward, `round N` when the session recorded one, `agent <id>` when it has an agent session, `resumed from SES-NNNN` when a session of the snapshot has the resumed agent id (`resumed from <id>` otherwise, nothing when it did not resume), `drive DRV-NNNN` for the drive of scope `session` bound to it (the lowest id when several, nothing when none), `waits on QST-NNNN` (accent) from the snapshot's `asked_by`, the host (exists), `started <readable>`, `ended <readable>` once ended, the duration (exists) and how it ended (exists). The tabs become `Log`, `Drive`: Drive browses the session drive as the mission's Drive tab does (`draw_browser`, exists, reuse), and says `This session has no drive.` without one. On the Log tab, Enter opens the mission's ticket over the session's, Esc goes back, and the key line shows `⏎ mission`; for the steward's session Enter opens nothing and the key line shows no `⏎`. Tests first: a unit test of `readable` on 0 and 1 700 000 000 (`1970-01-01 00:00 UTC`, `2023-11-14 22:13 UTC`); renders of a coder session with round, agent id, a resume of another session, a bound drive with a saved file and an open question, of a session resumed from an id no session has, and of a steward session; Enter and Esc on the Log tab of both.

3. **The initiative ticket has a Gathers tab and the question ticket shows its links and rule, tests first.** The initiative's tabs become `Overview`, `Gathers`, `Missions`. Gathers lists the records of `Initiative.links` in their order, one row each: the id, the type word (the ledger's word for the six note types, `question` for a question), the status (the ledger's, or `open` / `answered`), the title; Up and Down select, the selected row is highlighted as on the Missions tab, Enter opens the record's ticket over the initiative's. A link the ledger lacks shows `<id>  not in the store` faint, and Enter on it opens nothing. No link: `This initiative gathers no note.` The question ticket gains the property row `rule <name>` after `asked by the <role>` when a rule wrote it, and, between the proposed answers and the answer section, a `Links` section drawn as the note ticket's (`note_lines`, exists): each link of `Question.links` as `show` words it, Up and Down select among those that open a ticket, Enter opens one; `a` and the digits keep their meaning. The link rows come from one function in `read.rs` that the note ticket and the question ticket both use, extracted from `note_view` (no second copy of the wording). Tests first: renders and Enter on an initiative gathering a defect, a question and an id the ledger lacks, and on one gathering none; a question written by a rule with an entity link, a drive link and a code link, and one with neither.

4. **The drive ticket shows what it is bound to and its caps, and no lifetime, tests first.** The row `<lifetime> lifetime` leaves. After the scope row comes `bound to the project` for scope `project`, `bound to MIS-NNNN` for scope `mission` (the mission of the snapshot whose own drive it is), `bound to INI-NNNN` and `bound to SES-NNNN` from the drive's `initiative` and `session`; when that record is absent, `bound to no mission`, `bound to no initiative`, `bound to no session`; the match on `Scope` is exhaustive. Then `caps <text>`, where the text is `crate::drive::caps_text` (exists, reuse) of `Drive::caps()`, so a drive stored before caps shows those of its name. Tests first: renders of a drive of each of the four scopes, of a mission-scope drive no mission owns, of a drive with caps set by the human, and the word `lifetime` absent from each.

## Checklist

- [ ] A mission ticket shows a `Touches` card with each glob of the mission and a `Decided` card with `DEC-NNNN  <title>` for each decided decision (the id alone for one the ledger lacks), and `none` in each for a mission without them, shown by a `TestBackend` render test.
- [ ] A held mission's properties show `held: <reason>` right after the state row; a mission in state `running` shows no `held:` row, shown by a render test.
- [ ] A mission in `problem` (`acting()`'s MIS-0007) shows `verdict not valid · N findings` in its properties and, first in its Overview, `Blocking` with each finding's title and body; a problem whose last verdict kept no findings says `The last verdict kept no findings.`, shown by render tests.
- [ ] The Activity tab of MIS-0007 shows, newest first, the literal sentence of each event of its log from the table in Notes, with the UTC time and the 7-character commit, and no bare event name such as `review_requested`, shown by a render test.
- [ ] The sentence function returns the table's sentence for each of its 14 rows, a `not valid` verdict with both fix items and findings giving the fix-round sentence, shown by unit tests.
- [ ] `crate::time::readable` prints `1970-01-01 00:00 UTC` for 0 and `2023-11-14 22:13 UTC` for 1 700 000 000, shown by a unit test.
- [ ] A session ticket shows, in the order of milestone 2, its mission with title, `round N`, `agent <id>`, `resumed from SES-NNNN`, `drive DRV-NNNN`, `waits on QST-NNNN`, `started <readable>` and, once ended, `ended <readable>`; a session without round, agent id, resume, drive or question shows none of those rows; a resume of an unknown id shows `resumed from <id>`, shown by render tests.
- [ ] A session ticket has the tabs `Log` and `Drive`; Drive shows the files of the session drive, or `This session has no drive.`, shown by a render test.
- [ ] Enter on the Log tab of a coder session opens its mission's ticket and Esc returns to the session; on the steward's session Enter opens nothing and its mission row reads `project`, shown by a key-driven test.
- [ ] An initiative ticket has the tabs `Overview`, `Gathers`, `Missions`; Gathers lists each linked record with id, type word, status and title, Enter opens the selected one, a link the ledger lacks shows `not in the store` and opens nothing, and an initiative with no link says `This initiative gathers no note.`, shown by render and key-driven tests.
- [ ] A question ticket written by a rule shows `rule <name>` and a `Links` section with its entity, drive and code links; Enter opens the entity link's ticket and the code link is not selectable; a question with no rule and no link shows neither, and `a` still opens the answer line, shown by render and key-driven tests.
- [ ] The note ticket's Links section is unchanged after the link rows move to the shared function in `read.rs`: the existing test `a_link_of_a_note_opens_the_ticket_of_the_record_it_names` still passes unchanged.
- [ ] A drive ticket shows `bound to the project`, `bound to MIS-NNNN`, `bound to INI-NNNN` or `bound to SES-NNNN` by scope, `bound to no mission` for a mission-scope drive no mission owns, and `caps <bytes> bytes, <files> files` as `drive caps` words them (the caps set by the human when set, those of the name otherwise), and the word `lifetime` appears nowhere on it, shown by render tests over the four scopes.
- [ ] Every kind of ticket still draws its title and every tab name at 80 by 24 (`every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24`, with the session's and the initiative's new tabs), shown by that test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Start.** This mission starts after MIS-0118 and MIS-0120 are merged (wave C). Read their diffs to `view/ticket.rs` and `view/ticket_draw.rs` first: MIS-0120 added the Phases tab and changed Live, MIS-0118 added the next command to the properties, MIS-0117 renamed the Notes page. Build on what they left. MIS-0119 runs beside this one and adds acts, likely in `view/app.rs`, `view/act.rs`, `view/act_tests.rs` and the key hints of `ticket_draw.rs`: keep your hunks in `ticket_draw.rs` to the functions named here (`mission_props`, `session_props`, `head_of`'s drive and question arms, `overview_lines`, `activity_lines`, `question_lines`, `draw_body`, `draw_props`, `keys_of_ticket`) and put your new tests in the new file `view/ticket_facts_tests.rs` (registered in `view.rs` beside the other `#[cfg(test)]` modules), not in `act_tests.rs`. `view/tests.rs` is in touches for fixture helpers only (a session with agent id, resume and round; a bound drive; a linked initiative; a question with links and a rule); add helpers, change none.

**Context.** DEC-0068 is the authority; DEC-0060 is the ticket layout it extends; the prototype is read for two places only: `ticket_mission`, `events` and `mission_side` (`view-shell.py:1177-1340`), which show the Activity sentences and the Touches and Decided cards. Its data predates the model: follow its look, not its fields.

**Activity sentences** (the actor word is the commit's role as `Role` displays it, `human` for the human, `unknown` when the commit names none; not `log`'s `agent:` form, which reads badly inside a sentence):

| Record | Sentence |
| --- | --- |
| created | `<actor> created the mission` |
| validated | `<actor> validated it` |
| started | `<actor> started the first milestone` |
| review requested | `<actor> asked for a review` |
| verdict valid | `<actor>: valid` |
| verdict not valid, fix items listed | `<actor>: not valid, a fix round of N items` (`1 item`) |
| verdict not valid, no fix item, findings kept | `<actor>: not valid after the last round, N findings` (`1 finding`) |
| verdict not valid, neither | `<actor>: not valid` |
| resolved done | `<actor> resolved it: done` |
| resolved abandoned | `<actor> resolved it: abandoned` |
| held | `<actor> held it: <reason> · next <next>` |
| released | `<actor> released it` |
| abandoned | `<actor> abandoned it` |
| conflicted | `merge conflicted in <path>, <path>: merge round opened with FIX-NNNN`; with no path, `merge conflicted: merge round opened with FIX-NNNN` |

Tones: green for `valid` and `resolved it: done`, red for `not valid` and `conflicted`, orange for `held`, dim otherwise. The typed log is `Store::log::<MissionSnapshot>`, which `read.rs`'s `events_of` already calls; `events_in` and `EventLine` (`read.rs`) serve only this tab today (4 and 6 hits of `git grep`, all in `read.rs` and `view/ticket.rs`): replace them or extend them, and remove what ends up unused.

**Choices made by the author** (no decision answered them; each fits DEC-0068 and the prototype):
- Touches and Decided are side cards under Properties, titled, as the prototype draws them, rather than more property rows: a mission has up to a dozen globs.
- The cause of a problem is the findings of the last `not valid` verdict (DEC-0032 keeps them for that reader); they go first in the Overview, since a mission in problem is not running and Overview is its first tab.
- Readable dates are `YYYY-MM-DD HH:MM UTC`, a new `crate::time::readable`, used on the session ticket only; no local time zone, since the CLI prints UTC everywhere.
- Enter on the session's Log tab opens the mission: the properties card is not selectable, and the Log tab selects nothing, so Enter had no meaning there.
- Gathers is the second tab of an initiative: the human reads it before activating a steward's draft, which has no mission yet.
- A question's Links sit between its proposed answers and its answer section, so the answer line stays last, where `a` puts the cursor.
- The drive's caps are worded as `drive caps` words them (`caps_text`), so the view and the CLI agree (DEC-0068, Consequences).

**Stop condition.** A held mission's properties must show its hold's `next` command after MIS-0118. The held-mission test of milestone 1 asserts both `held: <reason>` and the hold's `next` text; if the second is absent from the ticket, do not add it here: stop and say so in the report.

**Tests this mission makes false** (searches: `git grep -n '&\["Log"\]'` 1 hit, `'"Overview", "Missions"'` 1 hit, `'time::utc'` 15 hits of which 2 in view tests, `'lifetime'` 56 hits of which 1 in `view/`, `events_in` 4, `EventLine` 6, `activity_lines` 2, `session_props` 2, `'fn note_view'` 2):
- `view/ticket_tests.rs` `the_activity_tab_lists_the_events_of_log_newest_first`: it looks for each event's name; after, it looks for each event's time and 7-character commit, newest first, and the new Activity test checks the sentences.
- `view/ticket_tests.rs` `a_session_ticket_shows_its_log_and_its_facts`: it looks for `crate::time::utc(facts.started_at)`; after, for `started ` followed by `crate::time::readable(facts.started_at)`.
- `view/ticket_tests.rs` `an_initiative_ticket_has_its_overview_and_its_missions`: one Tab now lands on Gathers (tab 1); after, two Tabs reach Missions, tab 2.
- `view/ticket_draw_tests.rs` `a_mission_ticket_has_its_eight_properties_in_order_and_none_where_a_value_is_absent`: MIS-0005 has no touches and no decided decision, so the count of `  none` rows rises by two from what it is after MIS-0118.
- `view/ticket_tests.rs` line 995 (`utc(save.at)` in the drive History) stays true: History keeps UTC.
- False hits: the 55 `lifetime` hits outside `view/` (the model, `drive.rs` and `tests/cli/drive.rs`) are the drive's JSON and model field, which keep it; the other 13 `time::utc` hits are CLI outputs this mission does not change.

**Existing code to reuse.** `draw_browser` and the drive tree of `ticket.rs` (exist, reuse for the session's Drive tab), `note_lines` and `NoteLinkView` (exist, reuse for the question's Links), `crate::drive::caps_text` and `Drive::caps` (exist), `snapshot.asked_by` (exists: the open question each session waits on), `crate::shown::mission_word` (exists: `project` for the steward), `how_text` and `span` (exist).
