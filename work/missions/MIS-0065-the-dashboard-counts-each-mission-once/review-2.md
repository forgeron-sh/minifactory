# Review of MIS-0065, after fix round 1

- **Reviewed head:** `9d74630` (branch `claude/mis-0065-coder`), one commit on top of `ba0bfa4`.
- **Verdict:** valid.
- **Blocking findings:** none. **Chores:** none.

Standard: `fix-brief-1.md` (item 1.1), plus the three supervisor additions (a), (b), (c) named in the request.

## Item 1.1: fixed

Replay at `9d74630`, same scratch store as review 1 (MIS-0001 review with a live session, MIS-0002 ready, MIS-0003 review without session, MIS-0004 running with two live sessions, MIS-0005 done with merge to do, MIS-0006 running orphan), pty at 80x24:

```
status          running 3 / queued 2
view            ● 3 running  ◆ 1 need you  ○ 2 queued  ✓ 0 done
                titles: NEEDS YOU · 1, RUNNING · 3, QUEUED · 2, DONE · 0
view --all      ● 3 running  ◆ 0 waiting
```

3 everywhere; rows are unchanged (a mission with two sessions has two rows). Tests: `view/tests.rs::a_mission_with_several_sessions_counts_once_whatever_their_state` (live + stale, then two live), `every_count_says_the_same_missions_at_work_and_queued` (the review-1 store, compared with `status --json`), `view/layout_tests.rs::the_header_and_the_titles_count_missions_where_a_mission_has_several_rows` (80x24 and 120x40). One function, `view::model::count`, feeds the top line and the titles; `running_count` feeds it for RUNNING.

## Supervisor additions

- **(a) `RUNNING · N` counts missions:** holds, replayed above.
- **(b) done with merge to do under QUEUED only:** holds. In the replay MIS-0005 is in QUEUED, DONE is 0. Test: `every_count_says_...`.
- **(c) release refusal:** holds. Replayed: MIS-0005 (done, merge to do) gives `fix: minifactory run MIS-0005`; ready and review give `run`. `held.rs::a_release_on_a_done_mission_points_to_run_until_its_merge_is_done` covers before and after the merge, via `Store::branch_merged`, the rule of the queue. This also settles N1 of review 1.

## Fixture changes (`seeded()`, `acting()`)

MIS-0004 (done) is now merged (empty commit and branch `minifactory/MIS-0004`) so that it stays under DONE; a ready MIS-0006 is the queued row; the ids after shift by one. I read the removed assertions: each is replaced by the same assertion on the shifted id (`MIS-0016` to `MIS-0017`, `MIS-0007` to the new problem mission) or by its ready stand-in. The one that is not carried over is "queued row MIS-0004 has state done": the done-in-QUEUED case is now asserted by `every_count_...` and by the held test, which builds the branch-less case. Not weakened. `a_done_mission_in_queued_is_held_...` removes the branch first, which is what makes a done mission queued.

## Commands at `9d74630`

| Command | Result |
| --- | --- |
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | 417 + 620 (1 ignored) + 297 + 0 + 286 + 0 + 1 + 2 passed, 0 failed |

Commits since the reviewed head: only `9d74630`. Files touched are inside `touches` (`view/**`, `mission.rs`, `tests/cli/**`, `docs/getting-started.md`, `overview/screen_tests.rs`); no dependency added. Tests and code are again in one commit (process note, as in round 0).

## Tried to break

- A done mission with a merge to do and a live session (scratch store, `done` + coder session): `status` says `running 1 / queued 0`; `view` shows the mission under RUNNING and also under DONE (`✓ 1 done`). Pre-existing at `ba0bfa4` (DONE listed every done mission), and `queued_ids` deliberately leaves it out of QUEUED. Normal use does not make it: a merge round moves the mission to `running` (DEC-0042). Note N6.

## Notebook candidates

- **N1 (closed by this round).** `show` vs `run` for a done mission: `run` for a merge to do, `show` once merged. Propose NB-0209 `fixed`.
- **N2.** A `running` mission with no session and no question is under NEEDS YOU and not counted; same for a `review` mission that waits on a question. Milestone 1's line read literally is false for it; the human decides (coder's candidate too).
- **N3.** The colour of the review mark `◎` is asserted nowhere. Cheap: assert it on the unattended row in `view/draw_tests.rs`.
- **N6.** A done mission that has a live session (a leftover or stale session, not a merge round) is under RUNNING and DONE and counted in both; `missions_and_finished` leaves a done mission out of DONE only when it is queued. Reproduced; normal use does not produce it.

(N4, a done mission in QUEUED and DONE, is fixed by this round; N5, the title counting rows, is fixed by (a).)

## Notebook upkeep

Propose `fixed` once the mission is merged: NB-0194, NB-0196, NB-0198, NB-0202, NB-0204, NB-0209, NB-0210. None obsolete.
