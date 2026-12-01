# Review of MIS-0068

- **Reviewed head:** `fba1fda` (branch `claude/mis-0068-review`, base `34608c7`), two coder commits.
- **Verdict:** not valid.
- **Blocking finding:** 1, in `fix-brief-1.md`. **Chores:** none.

## Blocking finding 1: the NEEDS YOU count is rows, not missions

Objective: "every count is the number of missions in its section". `status` (`waiting`), the `view` header and title, and `view --all` all count rows of the waiting list (one per question, per held mission, per decision, per orphan). The three screens agree with each other, but not with the missions.

Replay at `fba1fda` (80x24 pty, scratch store: the `everything()` store of the coder's test plus MIS-0010, held, with two open questions):

```
status          waiting 6   (QST-0001, QST-0002, QST-0003, MIS-0003, MIS-0010, MIS-0002)
view            ◆ 6 need you   NEEDS YOU · 6   (MIS-0010 on one row, QST-0002 and QST-0003 on two more)
view --all      ◆ 6 waiting
```

Missions in NEEDS YOU: MIS-0001, MIS-0002, MIS-0003, MIS-0010, so 4. Actor: a human with a held mission that has an open question, or a mission that asked two questions; normal use. The report's ruling "NEEDS YOU counts rows, as `status` always did" contradicts the objective line, which the mission says is the specification. The coder's test hardcodes `waiting = 3` ("three rows for three waits"), so its fixture cannot show the gap.

## Commands (at `fba1fda`)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 444 unit, 633 cli (1 ignored), 304, 294, 1, 2 passed; 0 failed.

## Checklist

| Line | Covered by |
| --- | --- |
| One function, three screens, placement and counts | `view::model::place`; `status.rs`, `overview/model.rs` and `view::model::count` all read `Snapshot::places`. Counts: running, queued, done are missions; waiting is rows (finding 1). |
| M1 unit tests, one per case plus the four named | `view/place_tests.rs` (`a_held_mission_...`, `a_mission_waiting_on_a_question_...`, `a_running_mission_with_no_session_...`, `a_review_mission_runs_...`, `a_done_mission_with_its_merge_to_do_...`, `a_done_merged_or_abandoned_...`). Read; they would fail with a different order in `place`. |
| M2 three screens | `place_tests.rs::status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place`. Lives in the crate, not `tests/cli`; it passes only because its waiting count is hardcoded to 3. |
| M3 review mark colour | `layout_tests.rs::the_review_mark_is_in_the_warning_colour` (yellow with colour, none without). |
| M4 guide | `docs/getting-started.md`, `status` and `view` rows: two sentences of the rule. Wording says "number of missions", which finding 1 makes false in the code. |
| No large output to the real stdout/stderr | No `print!`/`eprintln!` in the new tests; they read `Output` and draw on `TestBackend`. |
| `report.md` citing NB-0214, NB-0215 | present. |

## Rulings of the coder, judged against the rule

- Draft under NEEDS YOU: holds (waits on the human). Replayed through the unit test.
- Live session counts for every state except done and abandoned, no phase check: the cases the supervisor named hold. Replayed: a done merged mission with a live leftover session is under DONE only and its session is not a row under RUNNING (MIS-0006); a done mission with its merge to do is under QUEUED only (MIS-0007); a review mission with a question is under NEEDS YOU, not running (MIS-0001); an orphan running mission is under NEEDS YOU, not counted running (MIS-0002). Running 2, queued 2, done 2 agree on all three screens. The missing phase check is note N1.
- `tests/cli/forms.rs` and `forms_commands.rs` outside `touches`: only expected strings changed (`done` counts added), none weakened. Accepted as a chore of the rule, not a block.
- The `view --all` row of the guide still lists three counts: note N2.

## Process checks

- Tests committed before code: no, one commit holds both (reported by the coder). Not blocking.
- Files inside `touches`: yes except the two test files above. No dependency added.
- Changed existing tests: setup changes only (`seeded()` asks its question on the held mission; `◆ MIS-0003` lookup; strings gain counts). No assertion weakened.
- Full lane step 2 (new tests against the base): not run. The unit tests call `place`, `Facts` and `Snapshot::places`, absent at `34608c7`, so they cannot compile there; the cli expectations with `done`/`waiting` lines fail there by construction.
- Full lane steps 1, 5: no concurrency in this mission.

## Notebook candidates

```
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0068 review 1, note 1"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "fba1fda"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`place` takes `live_session` from any running or stale session of the mission, with no check that the session's role belongs to the mission's current phase. The objective asks for a live session of the current phase; the model has no phase-to-role map. A stale session of the wrong role on a ready mission puts it under RUNNING.

A later mission would add the phase-to-role map to the model and use it in `read`; small.
```

```
+++
id = "NB-NEW-2"
status = "open"
source = "MIS-0068 review 1, note 2"
file = "docs/getting-started.md"
commit = "fba1fda"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The `view --all` row says each line has "the running, waiting and queued counts", but the line now has a `done` count too (`alpha  ● 0 running  ◆ 0 waiting  0 queued  0 done`). Cheap fix: one phrase, in `touches` of a later mission.
```

## Notebook upkeep

- NB-0214: propose `fixed` once finding 1 is fixed and reviewed (fix commit to come).
- NB-0215: propose `fixed` by `e5e57b3` (`the_review_mark_is_in_the_warning_colour`).
