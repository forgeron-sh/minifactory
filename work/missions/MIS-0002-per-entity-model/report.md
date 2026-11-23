# MIS-0002 report

## What was built

`minifactory-model` now follows DEC-0009. Every entity has a global identifier, milestones and fix items are entities whose links are fields, each entity folds its own events into a snapshot, and the flow of a mission up to the reviewer's verdict is a pure function of those events. The crate still does no I/O. Each milestone has a tests commit followed by a code commit, and every commit message lists the assertions it changed and why. `cargo fmt --all -- --check`, `cargo clippy -p minifactory-model --all-targets -- -D warnings` and `cargo test -p minifactory-model` (112 tests) pass on the final commit.

- **Global identifiers** (`id.rs`). `MissionId`, `MilestoneId`, `FixId`, `DecisionId` and `DriveId` print `PREFIX-NNNN` and share one parser whose alphabet is uppercase letters, digits and `-`, so `.`, `..`, separators and empty text are refused and any identifier is one safe folder name (finding 1). `EntityId` reads any of them by prefix and `WorkItemId` a milestone or a fix item. `next` takes the identifiers seen and returns the one after the highest, or `IdsExhausted` instead of wrapping. `ItemId` is gone.
- **Entities and links** (`entity.rs`). `Milestone` carries `mission` and `position`, `FixItem` carries `mission` and `round`, and `Mission` holds the ordered list of its milestone identifiers. `Mission::plan_issues` reports milestones of another mission, duplicate positions, gaps, and a list that repeats, misses or misorders a milestone.
- **Per-entity events and snapshots** (`progress.rs`). `MilestoneEvent` and `FixEvent` name the entity they concern. `MilestoneSnapshot` and `FixSnapshot` start from the entity's definition and implement the `Snapshot` trait, whose `replay` is a `try_fold` of `apply`, so a fold and incremental application cannot disagree. The test hash and the tree hash are fields of the milestone snapshot and survive its close. Snapshots serialize with serde; identifiers and hashes are written as their text and read back through their own parser.
- **Mission flow** (`flow.rs`). `MissionSnapshot` folds the mission's own events (validated, started, review requested, verdict) through draft, ready, running, review, done and problem. `Board` holds the snapshots of one mission, its milestones and its fix items and applies every rule that spans entities. `Board::declare` turns a `Declaration` into a `Group` of `Change`s, one per entity touched, with the board after them; `Board::apply` checks any group, including one read back from refs, and changes nothing on refusal.
- **Drives** (`drive.rs`). `DriveId` is now `DRV-NNNN` and the free text (`notebook`, `MIS-0001`) is the drive's `name`. `Drive::issues` reports a writer that cannot read the drive (finding 6).

## Checklist, line by line

| Line | Tests |
| --- | --- |
| Identifiers round-trip; `.`, `..`, empty and separators refused | `id/tests.rs`: `every_global_identifier_round_trips_through_text`, `identifiers_are_safe_folder_names`, `identifiers_refuse_wrong_prefix_and_shapes`, `drive_id_is_numbered_and_refuses_free_text`. `progress/tests.rs`: `the_format_refuses_an_unsafe_identifier` |
| `next` never reuses, even across a gap | `id/tests.rs`: `a_gap_does_not_make_next_reuse_a_number`, `next_never_returns_an_identifier_already_seen`, `next_follows_the_highest_identifier_seen`, `the_first_identifier_is_number_one`, `next_refuses_to_wrap_around` |
| Gap or duplicate reported; start out of order refused naming the expected one | `entity/tests.rs`: `a_gap_in_positions_is_reported`, `a_plan_that_does_not_start_at_one_has_a_gap`, `a_duplicate_position_is_reported`. `flow/tests.rs`: `a_milestone_started_out_of_order_is_refused_naming_the_expected_one`, `a_board_refuses_a_plan_with_issues` |
| Fold equals incremental application; test hash survives the close | `progress/tests.rs`: `folding_a_milestone_gives_the_snapshot_of_incremental_application`, `folding_a_fix_item_gives_the_snapshot_of_incremental_application`, `the_test_hash_survives_the_close_of_its_milestone`, `a_snapshot_read_from_its_format_continues_like_a_replay`. `flow/tests.rs`: `the_mission_state_is_a_fold_of_its_own_events`, `a_milestone_goes_through_its_four_steps` (hash at every state, finding 2) |
| Second open milestone names both | `flow/tests.rs`: `a_second_open_milestone_is_refused`, `the_refusal_of_a_second_open_milestone_names_both` |
| `valid` ends in done, `not valid` opens a round, fourth round refused with the mission in problem | `flow/tests.rs`: `a_valid_verdict_ends_in_done`, `a_valid_verdict_after_a_round_ends_in_done`, `a_not_valid_verdict_opens_a_fix_round`, `a_refusal_after_the_third_round_ends_in_problem`, `a_fourth_round_is_refused` |
| "Last milestone done, mission to review" contains both and nothing else | `flow/tests.rs`: `the_last_milestone_done_and_the_mission_to_review_are_one_group` (asserts the exact list of changes and of entities) |
| A drive whose writers cannot read it is reported | `drive/tests.rs`: `a_drive_whose_writers_cannot_read_it_is_reported`, `drives_whose_writers_read_have_no_issue` |
| Notebook is a plain drive value, no library source names it | `drive/tests.rs`: `the_notebook_is_a_plain_drive_value`, `no_library_source_names_the_notebook` (its list now includes `flow.rs`) |
| No I/O, unwrap, panic, unchecked index; exhaustive matches without `_`; clippy | Workspace lints deny `unwrap_used`, `panic`, `indexing_slicing` and `allow_attributes`, and clippy passes. A grep of the library sources for `unwrap(`, `expect(`, `panic!`, `let _ =`, `#[allow`, `std::fs`/`io`/`net`/`process`/`env` and `_ =>` finds nothing. |
| One new dependency, serde with derive, with its reason; no copyleft | `Cargo.toml` adds `serde` with a comment; `serde_json` is a dev-dependency. `cargo tree -p minifactory-model -e normal` shows only `serde` and `thiserror`. New lockfile entries are MIT, Apache-2.0 or Unlicense. |

The other findings of the review: finding 3 is `a_pending_item_cannot_be_done_while_another_is_in_progress`; finding 5's unreachable branch is gone because `MilestoneState::open_step` gives a step only for open states, so the search for the open milestone carries its step out; finding 7 is the plan line above; finding 9 is the two-name refusal and `Timestamp` exported at the root (`the_clock_type_is_exported_with_the_events`). `Round` no longer exists: a round is a number on the mission snapshot.

## Decisions where the mission left room

- **Snapshots start from a definition.** A milestone's snapshot is `MilestoneSnapshot::new(milestone)` followed by its events. The definition (mission, position, title) is what the author writes and the first commit of the ref would hold; the events are only state steps. A "created" event would have forced every snapshot to have an empty state before it.
- **Positions are `NonZeroU32`.** Position 1 is the first milestone, and there is no position 0 to report. Gaps are checked over `1..=n` where `n` is the number of milestones, so a milestone claiming position four billion costs nothing to check.
- **The plan's list order is checked only when nothing else is wrong**, since a gap or a missing milestone would make every later entry look misplaced.
- **Rounds belong to the mission.** A `not valid` verdict opens the next round and its fix items are created in the same group (`Change::NewFix`); the last fix item done sends the mission back to review in the same group, as the last milestone done does. So DEC-0003's "round closed with an untreated item" is a review request refused with `UntreatedItem`. A group that opens a round without items is refused (`EmptyRound`).
- **After the third round**, a `not valid` verdict moves the mission to problem and its findings open no round. They are dropped from the group, not refused, because the reviewer has findings either way and the human who decides reads the review. A fix item of round 4 is refused with `FixRoundsExhausted`, whether it comes from `decide` or from a raw group.
- **The fix item problem state is gone.** In MIS-0001 a problem was declared on one item. Now it is the mission's state, which is what DEC-0002 says.
- **The first milestone started also starts the mission** (ready to running), in the same group. A mission must be validated (draft to ready) before any milestone starts.
- **A milestone step on a mission that is not running is checked after the milestone's own order**, so "tests written" on a ready mission says "expected milestone started" as it did in MIS-0001, instead of naming the mission state. A test caught my first ordering.
- **Mission steps have their own `MissionStep`**, and refusals on the mission (`MissionOutOfOrder`) name the step and the state. `Step` keeps only the six work item steps.
- **`Drive::issues` reports and does not refuse.** DEC-0004 is silent on a writer that cannot read, and finding 6 asks for something a human can reject.
- **`Board::from_snapshots` checks the plan but trusts the fix snapshots** as read. Checking that each fix item belongs to the mission and to an opened round is easy to add when the store mission knows what it reads.

## Assertions changed in tests commits

Each is listed in the commit message of the tests commit where it happened, with the state it still asserts. In short: drive ids became `DRV-NNNN` (milestone 1); the second-open refusal became `MilestoneOpen` with the same open item and expected step, plus the rejected one (milestone 2); `WorkState` split into `MilestoneState` and `FixState`, and counts of milestones became counts of milestones that left `Planned` (milestone 3); round and problem refusals moved to verdicts and review requests (milestone 4). Three MIS-0001 refusals now name the mission state instead of the work item (a round opened while a milestone is open, while another round is open, or before any milestone): the verdict is refused because the mission is not in review. "A problem must name an item of the last round" was dropped because a problem no longer names an item. Code commits changed test files only by rustfmt, and once by a clippy fix (a `clone` on a `Copy` identifier), each said in its message.

## Not done

- No role is checked on any declaration: who may validate, declare a step or give a verdict is a rule of the CLI (DEC-0009, last consequence), and the model has no actor in its events.
- Done and problem have no exit. What the human decides after a problem is not modelled.
- Comment events on an entity's ref (its thread) are not modelled; the mission did not ask for them.
- Finding 4 (the notebook scan lists its sources by hand) is untouched, as the mission says. I added `flow.rs` to the list by hand.

## Findings worth keeping

- **DEC-0009 is `proposed` in its front matter**, while this mission lists it under `decided` and `docs/direction.fr.md` lists it as settled. CLAUDE.md says the front matter is the authority. I built on it because the human validated this mission with DEC-0009 as decided, but its status should be set to `accepted` (or the mission reconsidered) by a human.
- Moving rounds from fix items to the mission changed more test assertions than any other step, because rounds used to be events of their own. NB-0002 held: listing each changed assertion in the commit message, with the state it still asserts, made the change reviewable.
- `serde(try_from = "String", into = "String")` lets the snapshot format reuse the identifier parser, so the folder-name safety of finding 1 also holds for snapshots read from a ref.
- rustfmt reflows test lines in every code commit. Running `cargo fmt` before each tests commit would keep code commits free of test diffs.
