# Review of MIS-0068, after fix round 1

- **Reviewed head:** `11b4715` (branch `claude/mis-0068-coder`, fast-forwarded onto `claude/mis-0068-review`), on top of review head `951b1db`.
- **Verdict:** valid.
- **Blocking findings:** none. **Chores:** none.

Standard: `fix-brief-1.md` (item 1.1), with the supervisor's ruling of this round: NEEDS YOU counts each mission once, plus one for each item that belongs to no mission (a decision); rows unchanged.

## Item 1.1: fixed

Replay at `11b4715`, pty at 80x24, same scratch store as review 1 (MIS-0001 review asking, MIS-0002 orphan, MIS-0003 held, MIS-0010 held with two questions: 4 missions, 6 rows, plus MIS-0004..0009 as before):

```
status          running 2 / queued 2 / waiting 4 / done 2
view            ◆ 4 need you  ○ 2 queued  ✓ 2 done; NEEDS YOU · 4, RUNNING · 2, QUEUED · 2, DONE · 2
view --all      running 2 waiting 4 queued 2 done 2 (plain); same counts on the screen form
```

After `decision propose` (one proposed decision, DEC-0001): `status waiting 5`, `view` `NEEDS YOU · 5` and `◆ 5 need you`, `view --all waiting 5`. The rows are unchanged (6 rows plus the decision row). Each mission is still in one section.

Tests, run at the new head: `place_tests::status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place` (the fixture now holds the held mission with two questions; expected counts are computed from the fixture, no hardcoded number) and `a_mission_counts_once_under_needs_you_however_many_questions_or_reasons_it_has` (two questions: 2 rows, count 1; a held mission with a question: 4 rows, count 2). The coder's commit `6457e9e` holds the tests alone, before the fix `36af2b6`.

One function, `view::model::waiting_missions`, feeds `count`, the `status` `waiting` line and human heading, the view header and titles, and `view --all` in its three forms.

## Commands (at `11b4715`)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 445 unit, 633 cli (1 ignored), 304, 294, 1, 2 passed; 0 failed.

## Commits since `fba1fda`

`951b1db` (my review), `6457e9e` tests, `36af2b6` fix, `7cdfeb2` assertion that the answered question's row is gone, `11b4715` fix-round-1.md. All inside `touches` (`status.rs`, `view/**`, `overview/**`, `docs/getting-started.md`); no dependency added; no test writes to the real stdout or stderr.

## Changed expected numbers, judged

Each follows the fixture, which has not changed except for the question moving to the held MIS-0003 in round 0 (`seeded()`: held mission with a question, and a draft, so two missions wait, not three rows):

- `layout_tests`, `screen_tests`, `act_tests`: `NEEDS YOU · 3` becomes `· 2`, `◆ 3 need you` becomes `◆ 2 need you`. Right: MIS-0003 (question and held) and the draft.
- `overview/model_tests`: `(2, 3, 1)` becomes `(2, 2, 1)`, same fixture, and the first assertion already compares with `count`.
- `overview/screen_tests`: `◆ 5 waiting` becomes `◆ 4 waiting`. Right: alpha is `acting()`, which adds a proposed decision and a mission in problem to `seeded()`: MIS-0003, the draft, the decision, the problem mission = 4 (5 rows).
- `act_tests::an_act_on_an_item_that_moved_...`: the count before the answer goes from 3 to 2; the count after the answer stays 2, which is true (MIS-0003 still waits as held). The coder added `!screen.contains("◆ QST-0001")` so that the question leaving is still asserted. No assertion weakened or removed.

## Process checks

- Tests committed before code: yes this round.
- Full lane, step 2: not re-run against `fba1fda`; the coder reports the two tests fail there with `waiting 6`, which matches my review-1 reproduction.
- Guide: `status` and `view --all` rows updated (the latter settles NB-NEW-2).

## Notebook candidates

```
+++
id = "NB-NEW-3"
status = "open"
source = "MIS-0068 review 2, note 1"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "11b4715"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`waiting_missions` decides that a waiting item "is a mission" by `item.row.id.starts_with("MIS-")`, and that it belongs to none otherwise. A new kind of waiting item whose identifier begins with `MIS-` but is not a mission, or a mission item built with another prefix, would be counted wrongly. Today every item is a question (with its mission), a decision (`DEC-`), a draft, held or problem mission (`MIS-`).

A later mission would carry the mission identifier on `Waiting` as a field instead of reading it from the row text; small, in `view/model.rs`.
```

NB-NEW-1 (phase check on live sessions) stays as filed in review 1. NB-NEW-2 is fixed by `36af2b6`.

## Notebook upkeep

- NB-0214: propose `fixed` (`e5e57b3` and `36af2b6`).
- NB-0215: propose `fixed` (`e5e57b3`).
- NB-NEW-2 (guide row of `view --all`): propose `fixed` (`36af2b6`).
