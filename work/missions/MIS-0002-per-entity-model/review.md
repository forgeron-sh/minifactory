# MIS-0002 review

Reviewer: fresh agent, branch `claude/mis-0002-review`, code of `claude/mis-0002-model` at `f8b02a1`. The diff is judged against the merge `8c2ff5d` of `origin/claude/mis-0001-model`, not against `main`.

## Verdict

**valid.** Every checklist line is true and covered by a test I read. The history follows tests first, then code, in all four milestones, and no code commit changes an assertion. None of the findings below blocks. Findings 1 to 4 are edge cases the store and CLI missions will hit and should be fixed before them. Findings 5 to 10 are smaller.

## Commands, run by me on `f8b02a1`

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no diff |
| `cargo clippy -p minifactory-model --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test -p minifactory-model` | exit 0: 112 passed, 0 failed, 0 ignored; doc tests 0 |

## Checklist

Test paths are relative to `crates/minifactory-model/src/`.

| Checklist line | Covering test | Holds |
| --- | --- | --- |
| Every global identifier round-trips through text, and `.`, `..`, empty and separator-bearing text are refused | `id/tests.rs`: `every_global_identifier_round_trips_through_text` (all five types, `EntityId`, `WorkItemId`), `identifiers_are_safe_folder_names` (empty, `.`, `..`, `P-..`, trailing dot `P-0001.`, `/`, `\`, NUL, newline, leading `../` and `/`, for every prefix and every parser), `identifiers_refuse_wrong_prefix_and_shapes`, `drive_id_is_numbered_and_refuses_free_text`. `progress/tests.rs`: `the_format_refuses_an_unsafe_identifier` (serde path) | yes |
| `next` never returns an identifier already seen, and a gap does not make it reuse one | `id/tests.rs`: `a_gap_does_not_make_next_reuse_a_number`, `next_never_returns_an_identifier_already_seen`, `next_follows_the_highest_identifier_seen`, `the_first_identifier_is_number_one`, `next_refuses_to_wrap_around` | yes, as worded; see finding 1 |
| A plan with a gap or a duplicate position is reported; a milestone started out of order is refused, naming the expected one | `entity/tests.rs`: `a_gap_in_positions_is_reported`, `a_plan_that_does_not_start_at_one_has_a_gap`, `a_duplicate_position_is_reported`. `flow/tests.rs`: `a_milestone_started_out_of_order_is_refused_naming_the_expected_one` (asserts `OutOfPlan { got, expected }` and that the text names both), `a_board_refuses_a_plan_with_issues` | yes; see finding 2 |
| Folding an entity's events gives the same snapshot as incremental application, and the test hash survives the close | `progress/tests.rs`: `folding_a_milestone_gives_the_snapshot_of_incremental_application` and `folding_a_fix_item_gives_the_snapshot_of_incremental_application` (compare after every prefix of the events), `the_test_hash_survives_the_close_of_its_milestone` (state `Done`, `tests == Some("aa")`, `tests_changed` both ways), `a_snapshot_read_from_its_format_continues_like_a_replay`. `flow/tests.rs`: `the_mission_state_is_a_fold_of_its_own_events`, `a_milestone_goes_through_its_four_steps` (hash at every state) | yes |
| The refusal for a second open milestone names both the open one and the rejected one | `flow/tests.rs`: `a_second_open_milestone_is_refused` (`MilestoneOpen { open: MIL-0001, expected: TestsWritten, rejected: MIL-0002 }`), `starting_the_next_milestone_before_the_close_is_refused`, `the_refusal_of_a_second_open_milestone_names_both` (text contains both and the step) | yes |
| A `valid` verdict ends in done, a `not valid` verdict opens a fix round, and the fourth round is refused with the mission in problem | `flow/tests.rs`: `a_valid_verdict_ends_in_done` (exact group, then `Done`, then a second verdict refused), `a_valid_verdict_after_a_round_ends_in_done`, `a_not_valid_verdict_opens_a_fix_round` (exact group: verdict plus two `NewFix`, then `Running`, round 1, items pending), `a_refusal_after_the_third_round_ends_in_problem`, `a_fourth_round_is_refused` (state `Problem`, `NewFix` of round 4 refused with `FixRoundsExhausted`, also from review in a raw group) | yes; see finding 6 |
| The group for "last milestone done, mission to review" contains both changes and nothing else | `flow/tests.rs`: `the_last_milestone_done_and_the_mission_to_review_are_one_group` asserts the whole `changes()` slice with `assert_eq!` (so nothing else) and `entities()`; `a_milestone_done_before_the_last_is_a_group_of_one` checks the negative | yes; see finding 3 |
| A drive whose writers cannot read it is reported by the validation function | `drive/tests.rs`: `a_drive_whose_writers_cannot_read_it_is_reported`, `drives_whose_writers_read_have_no_issue` | yes |
| The notebook is still an ordinary drive value and no library source names it | `drive/tests.rs`: `the_notebook_is_a_plain_drive_value`, `no_library_source_names_the_notebook`. My own `grep -rni notebook crates/minifactory-model/src` finds the word only in `drive/tests.rs` and one string in `id/tests.rs:171` | yes; see finding 5 |
| No I/O, no unwrap, panic or unchecked index outside tests, exhaustive matches without `_`, clippy passes | No test can prove it. Checked by reading every library source and by grep (point i below); clippy run above | yes |
| One dependency added, `serde` derive only, with its reason in `Cargo.toml`; no copyleft licence | Checked by reading `Cargo.toml`, `cargo tree` and the lockfile (point j below) | yes |

## Specific points

- **a. Notebook.** No library source names it. The scan in `drive/tests.rs:117-131` lists `lib.rs`, `id.rs`, `role.rs`, `entity.rs`, `drive.rs`, `progress.rs` and `flow.rs`. That is exactly the seven non-test `.rs` files in `src/` today, so the list is in sync. Nothing keeps it in sync, though: NB-0003 is still open (finding 5). The mission keeps finding 4 as a note, so this does not block.
- **b. Folder-safe identifiers.** `parse_numbered` (`id.rs:58-78`) needs the exact prefix, then `-`, then at least four ASCII digits and nothing else, in canonical padding. `.`, `..`, empty text, any separator and a trailing dot cannot get through. I also tried Arabic-Indic digits and a zero-width space in a scratch crate: both refused. `EntityId` and `WorkItemId` go through the same function, and serde reads through `TryFrom<String>`, so a snapshot cannot bring an unsafe identifier back in. `MIS-0000` parses, which is harmless (finding 9).
- **c. `next`.** It returns `max(seen) + 1`. Across a gap it never fills the gap (`next([4, 1]) == 5`). On duplicates it is still correct. **If the highest number is removed from the set it is given, it returns that number again**: in a scratch crate, `next([MIL-0001, MIL-0002])` after `MIL-0003` was handed out and removed gives `MIL-0003`. The function cannot know better, and its doc says the input is the counter holding the last number handed out. But the test `next_never_returns_an_identifier_already_seen` (`id/tests.rs:209-224`) only ever removes the *lowest* identifier (`seen.remove(0)`), and its comment "a number is never given again" claims more than the test shows (finding 1).
- **d. Fold and test hash.** `Snapshot::replay` is a `try_fold` of `apply` (`progress.rs:342-349`), so fold and incremental application cannot disagree. The tests compare them after every prefix anyway. The hash is a field of `MilestoneSnapshot` (`progress.rs:358`), set only at `TestsWritten` (`:404-407`) and left alone by `Done` (`:412`).
- **e. Verdicts.** `MissionSnapshot::apply` (`flow.rs:182-188`): `Valid` gives `Done`. `NotValid` gives `Running` with `round + 1` while `round < 3`, else `Problem`. `Board::declare` attaches the findings as `NewFix` only while `round < 3` (`:412-414`). `add_fix` refuses `round > 3` before anything else (`:632-636`), so a raw round-4 item is refused both in review and in problem. `EmptyRound` (`:438-447`) prevents a round without items.
- **f. Group.** `declare` builds `[Milestone(Done)]` and then appends `ReviewRequested` only because `awaits_review` holds after it (`flow.rs:418-423`). The test asserts the full slice. `Group::new` is public and `Board::apply` accepts a partial group (finding 3).
- **g. Drive.** `Drive::issues` (`drive.rs:141-150`) reports each writer for which `may_read` is false. It reports and does not refuse, which fits DEC-0004 being silent on the point.
- **h. Two names.** `Refusal::MilestoneOpen { open, expected, rejected }` (`progress.rs:202-207`). Its text is `"{rejected} cannot start: {open} is open, expected {expected} on it"`.
- **i. Code rules.** A grep of the seven library sources for `unwrap`, `expect(`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `let _ =`, `#[allow`, `std::fs|io|net|process|env`, `_ =>` and literal indexing finds nothing. Every `match` on `EntityKind`, `EntityId`, `WorkItemId`, `Step`, `MilestoneEvent`, `FixEvent`, `MilestoneState`, `FixState`, `MissionState`, `MissionEvent`, `MissionStep`, `Verdict`, `Change`, `Declaration`, `DecisionStatus`, `Role` and `Readers` lists every variant. The one `Err(_)` (`id.rs:333`) binds an `IdError` struct, not an enum variant. The `other =>` arm in `drive.rs:43` is on `&str`. The workspace lints deny `unwrap_used`, `panic`, `indexing_slicing` and `allow_attributes`. The crate does no I/O.
- **j. Dependencies.** `crates/minifactory-model/Cargo.toml` adds `serde.workspace = true` with a two-line reason. The workspace entry, already present on `main`, has `features = ["derive"]`. `serde_json` is under `[dev-dependencies]` only, with its own reason. `cargo tree -p minifactory-model -e normal` shows only `serde` (with `serde_core` and `serde_derive`) and `thiserror`. The new lockfile entries are `serde`, `serde_core`, `serde_derive`, `serde_json`, `itoa`, `memchr` and `zmij`. Their licences in the registry sources are MIT OR Apache-2.0, Unlicense OR MIT (`memchr`) and MIT (`zmij`). No copyleft.
- **k. Touches.** `git diff 8c2ff5d HEAD --name-only` lists `Cargo.lock`, `crates/minifactory-model/**` and this mission's `report.md`. All of these are inside the touches or are the required deliverable. No decision was edited.

## History

The order is right in every milestone: `b83039a` tests, then `68ca5b5` code; `640caf3`, then `0935f0b`; `0786856`, then `efa0dba`; `7305d50`, then `2ec881f`. `f8b02a1` adds the report.

**Code commits.** I compared every test file each code commit touches, before and after, with all whitespace and commas removed:

- `0935f0b` (`entity/tests.rs`, `progress/tests.rs`), `efa0dba` (`progress/tests.rs`) and `2ec881f` (`drive/tests.rs`, `flow/tests.rs`): identical. rustfmt only.
- `68ca5b5` (`progress/tests.rs`): identical once `i.id.clone()` is read as `i.id`. The one change is `progress.problems().map(|i| i.id.clone())` becoming `.map(|i| i.id)`, the clippy fix the message names (the identifier became `Copy`). No assertion changed.

No assertion was weakened or removed in a code commit.

**Tests commits.** Assertions that changed with a type are listed in each commit message, and I checked the ones that matter:

- `b83039a` replaces `drive_id_round_trips_and_refuses_bad_text` with `drive_id_is_numbered_and_refuses_free_text`. Drive ids became `DRV-NNNN`, and the free text is now asserted on `name` (`the_mission_drive_follows_dec_0004`, `the_notebook_is_a_plain_drive_value`).
- `640caf3` turns the second-open refusal from `OutOfOrder` into `MilestoneOpen`. The open item and the expected step are kept, and the rejected milestone is added.
- `0786856` splits `WorkState`. Every intermediate state keeps one assertion, and the hash is now asserted at each step (`a_milestone_goes_through_its_four_steps`, lines 182-207), which closes finding 2 and follows NB-0002. Counting milestones that left `Planned` is the same count as before, since `Progress` used to hold only begun milestones.
- `7305d50` removes `a_problem_item_after_the_third_round_is_representable` and `a_problem_must_name_an_item_of_the_last_round`, and renames `a_round_needs_a_finished_milestone_and_items`. Problem became a mission state, so a problem no longer names an item. Its replacement is `a_refusal_after_the_third_round_ends_in_problem`. One assertion became less informative, and the message says so: `a_round_cannot_open_while_a_milestone_is_open` used to expect `OutOfOrder { item: MIL-0001, expected: ImplementationDone }` and now expects `MissionOutOfOrder { state: Running }`, which no longer names the step expected on the open milestone (finding 8).

## MIS-0001 findings

| Finding | Status |
| --- | --- |
| 1. `..` accepted as an id | Fixed: one canonical parser for every id (point b). |
| 2. Hash not asserted in flight | Fixed: `a_milestone_goes_through_its_four_steps` asserts tests and tree hashes at every state. |
| 3. Untested `WrongItem` on a fix item | Fixed: `a_pending_item_cannot_be_done_while_another_is_in_progress`, with the state left `Pending`. |
| 4. Hand-listed source scan | Kept as a note, as the mission says. List in sync today (point a). |
| 5. Unreachable branch | Fixed: `MilestoneState::open_step` gives a step only for open states and `open_milestone_step` carries it out (`flow.rs:358-362`). No `NothingToReview` remains on that path. |
| 6. Writer that cannot read | Fixed: `Drive::issues`. |
| 7. Skipped milestones invisible | Fixed: `plan_issues` and `OutOfPlan`. A duplicate milestone record still escapes (finding 2). |
| 8. No verdict, no end | Fixed: `MissionEvent::Verdict`, `Done`, `Problem`. |
| 9. API nits | Fixed: `Timestamp` exported (`lib.rs:25`), `Round` removed, refusal names both milestones. |

## Findings

1. **Non blocking. `next` reuses the highest number if it is missing from its input, and the test hides it.** `id.rs:147-156`, `id/tests.rs:209-224`. `next` is correct only when `seen` includes the last number handed out, which is the counter ref's value. A caller that passes the identifiers of the refs that exist reuses a number as soon as the newest entity is deleted, which breaks DEC-0009 ("a number is never reused"). The test drops only `seen[0]`, so it can never catch this, and its comment states the property in general. Fix before the store mission: say in the doc of `next` that `seen` must contain the counter's last value, and add a test that removes the highest identifier and shows the result. A signature taking the counter's last value alone (`Option<I>`) would leave no room for the mistake.
2. **Non blocking. A plan with two records of the same milestone identifier is reported sound.** `entity.rs:114-187`. With `mission.milestones = [MIL-0001]` and two `Milestone` values with id `MIL-0001` at positions 1 and 2, `plan_issues` returns `[]`. I checked this in a scratch crate. `Board` then holds two snapshots with one id: `apply_milestone` always updates the first one, the second never leaves `Planned`, and `awaits_review` never holds, so the mission can never reach review. Refs cannot produce this, since one ref holds one id, but `Board::new` takes definitions from the caller. Add a `DuplicateMilestone` issue.
3. **Non blocking. `Board::apply` accepts half of a cross-entity transition.** `flow.rs:427-431`. `apply(Group::new([Milestone(Done) of the last milestone]))` without `ReviewRequested` is accepted. It leaves the mission `Running` with every milestone done, and no declaration can leave that state: `decide(Valid)` is refused, and nothing else appends the review request. DEC-0009 puts atomicity on the push, so a correct store never produces this. But `apply` is documented as the check for groups "read back from the refs", and it is the one place that could refuse a group after which `awaits_review()` holds and no review was requested. Do that, or record in the store mission that this check is the store's job.
4. **Non blocking. A fix item can join a round after the verdict that opened it.** `flow.rs:624-651`. `add_fix` accepts a `NewFix` for the current round in any later group while the mission is running, including after every other item of the round is done. The report says items are created in the verdict's group, but nothing enforces it. Refuse `NewFix` outside a group that starts with the verdict, or say that adding items mid-round is allowed.
5. **Non blocking. NB-0003 still applies.** `drive/tests.rs:118-126`. The scan is in sync today, with 7 of 7 library files, but a new module would escape it. The mission leaves this as a note, so it is only recorded here. It stays open in the notebook.
6. **Non blocking. After round 3, `declare` drops the findings without looking at them.** `flow.rs:407-416`. Findings of another mission or of any round are accepted and dropped, while before round 3 they are checked (`OtherMission`, `RoundOutOfSequence`). This is consistent with the report's choice, and the mission ends in problem as the checklist asks. A human reading the review will not see from the model that the findings were dropped.
7. **Non blocking. Snapshots read back are trusted as they are.** `flow.rs:315-331`, `progress.rs:352-361`, `flow.rs:139-145`. A `MissionSnapshot` with `round: 9` deserializes, and a `NotValid` on that board goes straight to `Problem`. A `MilestoneSnapshot` in `Done` with no test hash deserializes too. Both checked in a scratch crate. The report already says `from_snapshots` trusts fix snapshots. The store mission should decide which invariants a snapshot read from a ref must satisfy (round at most 3, hashes present from `TestsWritten` on, fix items of an opened round and of this mission) and check them in `from_snapshots`.
8. **Nit. The verdict refused during an open milestone no longer names the expected step.** `flow/tests.rs:641-651`. MIS-0001's refusal named `ImplementationDone` on `MIL-0001`. The new one says the mission is `running`. Correct under the new model, but the agent learns less from it.
9. **Nit. Number 0 parses.** `MIS-0000` is accepted by `parse_numbered` (`id.rs:58-78`) though `next` starts at 1. It is folder-safe. Refuse it if 0 should never exist.
10. **Nit. Long doc line and free-text drive name.** `progress.rs:6` is a 130-character doc line that rustfmt does not wrap. `Drive::name` (`drive.rs:84`) is now unchecked free text. The CLI must name drive folders and refs by `DriveId`, never by `name`, or finding 1 of MIS-0001 comes back through it.

**Not a code finding, but needs a human.** DEC-0009's front matter still says `status = "proposed"`, while this mission lists it under `decided`. CLAUDE.md makes the front matter the authority. The coder raised this in the report, and I raise it again: a human should set DEC-0009 to `accepted` or reconsider the mission. I did not edit it.

## Notebook candidates

- A pure allocator that takes "the identifiers seen" is safe only if its input includes the last number handed out. Test it with the *highest* identifier removed, not only a low one. (`crates/minifactory-model/src/id.rs`, `f8b02a1`)
- A consistency check over a list of records must also report two records with the same identifier, not only two records claiming the same slot. (`crates/minifactory-model/src/entity.rs`, `f8b02a1`)
- When a transition spans several entities, the function that applies groups read back from storage should refuse a group that leaves the model in a state only the missing half could exit. Otherwise a non-atomic write leaves the flow stuck. (`crates/minifactory-model/src/flow.rs`, `f8b02a1`)
- Snapshots read from storage carry invariants that the event fold guarantees and deserialization does not: decide which ones a reader checks. (`crates/minifactory-model/src/flow.rs`, `f8b02a1`)
