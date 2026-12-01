# Fix round 1 for MIS-0068

Reviewed head `fba1fda` (review at `951b1db`). Item 1.1 only.

## Item 1.1: NEEDS YOU counts missions, not rows

**What was wrong.** `status` (`waiting`), the `view` header and title, and `view --all` counted the rows of the waiting list. A held mission with two questions counted three.

**What changed.** One function, `waiting_missions` in `view/model.rs`, is the NEEDS YOU count: each mission once (the mission a question is asked on, the mission a held or draft row is, an orphan), plus one for each item that belongs to no mission (a proposed decision). `view::model::count` calls it, and so do the `status` `waiting` line, the `status` human heading, the view header and title, and the three forms of `view --all`. The rows are unchanged; navigation still uses the row count. Guide: the `status` row says a mission counts once under needs you and a decision counts as one; the `view --all` row lists the four counts (NB-NEW-2, which the supervisor allowed in this round).

**Ruling (the supervisor's).** Each mission counts once however many questions or reasons it has; an item with no mission counts as one.

**Tests, failing at `fba1fda`** (commit `6457e9e`, tests only; the two failed there):
- `status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place`: `everything()` now holds a held mission with two open questions; the expected counts are computed from the fixture (`counts_of` over the expected sections), not hardcoded. It failed with `waiting 6` in place of 4.
- `a_mission_counts_once_under_needs_you_however_many_questions_or_reasons_it_has`: two questions on one mission: two rows, count 1; a held mission with a question: four rows, count 2.
- A proposed decision counts as one: covered by the existing `forms::status_in_the_plain_form_is_keyword_lines` (one decision, `waiting 1`).

**Existing tests changed, and why.** `seeded()` has a question on the held MIS-0003, so its NEEDS YOU is two missions, not three rows. Expected values follow: `NEEDS YOU · 2` and `◆ 2 need you` (layout, screen, act tests), `◆ 4 waiting` (overview screen), `(2, 2, 1)` (overview model). In `an_act_on_an_item_that_moved_...`, the count after the answer is the same as before (the held mission still waits), so I kept that assertion and added one that the `◆ QST-0001` row is gone. No assertion was removed.

**Siblings and side effects checked.** The three screens plus `status` human heading share the one function. Row counts, selection and tab order use the row count and are unchanged (the view tests pass). `view --all` JSON is untouched.

## Commands

On the final code commit `7cdfeb2`: `cargo fmt --all` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace`: 445 unit and 633 cli (1 ignored as before), 304, 294, 1 and 2 passed; 0 failed.

## Commits since `fba1fda`

- `6457e9e` tests for the NEEDS YOU count of missions
- `36af2b6` the fix
- `7cdfeb2` the assertion that the answered question's row is gone (the first attempt in `36af2b6` did not match the text after `cargo fmt`; the full run caught it)

## Not done

NB-NEW-1 (phase check on live sessions) and the other notes stay out, as the brief says. The `view --all` guide row was edited, as the supervisor allowed.

## Notebook candidates

None.
