# MIS-0065 fix round 1

Reviewed head `ba0bfa4`. Brief: item 1.1 (the `view` header counted rows), plus three additions from the supervisor, all part of milestone 1's "each mission once": (a) the `RUNNING · N` title counts missions; (b) a done mission whose merge is to do is under QUEUED only; (c) the release refusal on such a mission points to `run`.

## Item 1.1 and addition (a): missions, not rows

Before: `view/draw.rs` counted RUNNING rows (one per session) in the top line and in the section title, while `status` and `view --all` counted missions. With one mission on two sessions the header said 4 where `status` said 3.

Now `view::model::count(snapshot, section)` is what the top line and every section title show. For RUNNING it is `Snapshot::running_count()`, the number `status` and `view --all` print; the other sections still show their rows. Rows and selection (`length`) are unchanged: a mission with two sessions still has two rows to move over.

Tests (all fail on the old counting, checked by putting the row count back in `count`; they could not run at `ba0bfa4` itself because they use the new helper `each_once` and `count`):
- `view/tests.rs::a_mission_with_several_sessions_counts_once_whatever_their_state`: one live and one stale session, then two live ones: 2 rows, 1 mission.
- `view/tests.rs::every_count_says_the_same_missions_at_work_and_queued`: the reviewer's store (review with session, ready, review without session, running with two sessions, done with merge to do, running orphan): 4 rows, 3 missions, queued 2, `status --json` says `running` 3 and `queued` 2.
- `view/layout_tests.rs::the_header_and_the_titles_count_missions_where_a_mission_has_several_rows`: at 80x24 and 120x40 the top line ends `● 3 running  ◆ 1 need you  ○ 2 queued  ✓ 0 done` and the titles say `RUNNING · 3`, `QUEUED · 2`, `DONE · 0`.

## Addition (b): a done mission with its merge to do is queued only

`missions_and_finished` leaves out of DONE the done missions the queue holds, before it keeps the last ten, unless a live session takes them out of the queue. The done count follows. Test: `every_count_says_...` above (DONE empty, MIS-0005 under QUEUED only).

Fixture consequence: in `seeded()` MIS-0004 (done) is now merged (an empty commit and a branch `minifactory/MIS-0004`), so it stays under DONE, and a ready mission MIS-0006 is added as the queued row. The three ids after it shift by one in the act, draw and layout tests (problem mission MIS-0007, queued mission MIS-0008). The extra done missions of `recently_done_...` are merged too. `a_done_mission_in_queued_is_held_from_the_view_and_released_back_to_done` removes the branch first, since a done mission is queued only while its merge is to do. No assertion was loosened; the queued stand-in for MIS-0002 of round 0 is now MIS-0006 (ready).

## Addition (c): release refusal on a done mission

`not_held` takes whether the merge is done (`Store::branch_merged`, the rule the queue uses): `run` for a done mission whose merge is to do, `show` for a merged one, a problem, abandoned, draft or held mission. Test: `held.rs::a_release_on_a_done_mission_points_to_run_until_its_merge_is_done` (before and after the branch is merged).

## Side effects checked

- `view --all` counts: `running_count` unchanged; `queued` now excludes nothing new.
- Selection, tab and wrap use `length`, untouched; the whole `view` suite passes.
- Guide: the status and `view` rows state the rule.

## Commands

`cargo fmt --check` clean; `cargo clippy -p minifactory-cli --all-targets -- -D warnings` clean; `cargo test --workspace`: 417 + 620 (1 ignored) + 297 + 286 + 1 + 2 passed, 0 failed.

## Notebook candidates

- A `running` mission with no session and no question (N2) is still under NEEDS YOU and not counted.
- The colour of the review mark `◎` is asserted nowhere (N3): the unattended row could carry it.
