# Review of MIS-0065 (first review)

- **Reviewed head:** `ba0bfa4` (base `ad96eff`), one commit.
- **Verdict:** not valid. One blocking finding; fix brief in `fix-brief-1.md`.
- **Chores:** none.

## Blocking finding

**B1. `view` counts rows as running, `status` and `view --all` count missions.** Milestone 1: "counted as running in `status` and `view --all`... One function decides it, used by all three." The header of `view` (`view/draw.rs:77`, `count(Section::Running)`) is the number of RUNNING rows, not `Snapshot::running_count`.

Reproduction at `ba0bfa4`, scratch repository with six missions: MIS-0001 review with a live session, MIS-0002 ready, MIS-0003 review with no session, MIS-0004 running with two live sessions (`a`, `b`), MIS-0005 done, MIS-0006 running with no session and no question.

```
$ minifactory status                  -> running 3 / queued 2
$ minifactory view --all (pty, 80x24) -> "scratch  ● 3 running  ◆ 0 waiting  2 queued"
$ minifactory view (pty, 80x24)       -> "● 4 running  ◆ 1 need you  ○ 2 queued  ✓ 1 done"
```

Actor: anyone running `view` on a store where one mission has two sessions at once (a concurrent `run`, or a stale session left by a crash next to its relaunch; a stale session still counts as live). Same store, two numbers.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | 414 + 619 (1 ignored) + 297 + 0 + 286 + 0 + 1 + 2 passed, 0 failed |

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| M1 one rule, `1 running · 0 queued` | `tests/cli/status.rs::one_running_mission_is_one_running_and_no_queued`; `view/tests.rs::a_mission_is_in_one_section_and_counted_once` | holds for status and rows; not for the `view` header with two sessions (B1) |
| M2 opens on a row | `view/tests.rs::the_view_opens_on_the_first_row_of_the_first_section_that_has_one`, `a_selection_whose_row_left_its_section_moves_to_a_row_that_exists` | holds (pty: first row selected, MIS-0006 in NEEDS YOU) |
| M3 plain rows | `drive.rs`, `sessions.rs::a_plain_session_row_has_its_fields_in_order_and_its_title_last`, `a_host_name_with_a_space_is_one_plain_field_and_an_empty_one_is_a_dash`, `questions.rs` | holds; replayed: `session SES-0001 running MIS-0001 reviewer host_with_space <start> <hb> 300 - - reviewer on MIS-0001`. Host assertion restored in `list_shows_each_session_with_its_state` |
| M4 dumb terminal | `live.rs::dumb_terminal_tests` (pure `redraws`) | holds for the decision; no end-to-end run of `run` (not replayed here either) |
| M5 release refusal | `held.rs` | holds in the three forms (human, plain, JSON), replayed |
| M6 guide | diff of `docs/getting-started.md` | holds; fields per type listed |
| No large output on real stdout/stderr | no `print!` family in the diff | holds |
| fmt, clippy, tests | above | holds |
| report cites each NB | `report.md` | holds |

## Points from the coder

1. **`show` for a done mission.** The mission text says `run` for an open mission, `show` otherwise, so the coder followed the text. But `queue::carried` treats `done` as carried "for its merge, which may still be to do", and NB-0209 itself proposes `run` for a done mission. For a done mission whose merge is pending `run` is the step; for a merged one it says "already merged". Not a block (the line is ambiguous, not false): note N1.
2. **Review without session under RUNNING, running orphan under NEEDS YOU.** Matches the human's ruling for review. A `running` mission with no session and no question is read literally by milestone 1 ("in `running` ... under RUNNING ... counted as running") as false: it is under NEEDS YOU and not counted. It is the NB-0185 behaviour, disclosed by the coder: note N2.
3. **Changed assertions.** Fixture-driven changes (MIS-0002 to MIS-0004, 2 queued to 1, `>60` to `>=60`) are consequences of the rule. The `reviewer ◎` colour assertion was dropped, so nothing now asserts the colour of the review mark: weakened, a note (N3), cheap to restore on the unattended row.
4. **`view` rows vs `status` missions.** Reproduced: B1 above.

## What I tried to break

- Two live sessions on one mission: the header disagrees (B1).
- Review mission with no session: under RUNNING, counted once by status and `view --all`, QUEUED excludes it.
- Running mission with no session: NEEDS YOU, not counted (N2).
- Done mission with the merge pending: in QUEUED and in DONE at once, counted in `queued 2` (N4).
- `mission release` on done and ready: both refusals read correctly.

## Process checks

- Touched files all inside `touches`; no dependency added.
- Tests and code are in one commit, not tests first (disclosed in the report): not checkable here, a chore for the method, not a block.

## Notebook candidates

- **N1.** wording/question, `mission.rs` `not_held`: next step for `done` is `show`; `run` carries a done mission whose merge is pending (NB-0209 proposes `run`). Evidence: `queue::carried`. Cheap. Human decides.
- **N2.** `view/model.rs` `orphans_of` / `running_count`: a mission in `running` with no session and no question, or in `review` waiting on a question, is not under RUNNING or counted; read literally milestone 1's line is false for that input. Disposition for the human.
- **N3.** test: the colour of the review mark `◎` is asserted nowhere since this commit. Cheap: assert it on the unattended row.
- **N4.** `view`: a done mission whose merge is pending is in QUEUED and in DONE (and counted in `queued`). Reproduced in the scratch repository. Pre-existing; the ruling of 2026-12-01 only covers running.
- **N5.** report's own candidate: a mission's rows in RUNNING are sessions; covered by B1 for the header, the section title `RUNNING · N` still counts rows.

## Notebook upkeep

Proposed: NB-0194, NB-0196, NB-0198, NB-0204, NB-0210 `fixed` at the fixing commit once this mission is valid; NB-0202 after B1 (a mission with two sessions is still two rows); NB-0209 `fixed` after the human rules on N1.
