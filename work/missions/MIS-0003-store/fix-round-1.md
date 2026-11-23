# MIS-0003 fix round 1

Fixer, round 1 of at most 3, under DEC-0002. I worked on `claude/mis-0003-store` after merging `origin/claude/mis-0003-review`. The work items were the two in the review's section "What the fixer must change". I did not touch findings 3 to 12. Each item has a tests commit followed by a code commit: `58253fb` then `0957598` for item 1, and `5039e9f` then `a2860a2` for item 2.

## Item 1: the per-entity path is closed for flow events

I chose to refuse, as the review and the brief prefer. `append` now refuses every event of a mission, a milestone or a fix item, and the creation of a fix item. The error is `StoreError::NeedsGroup { reference }`, and its message on one line names `write_group`. Nothing is written: the refusal comes before the first blob. Creating missions, milestones, decisions and drives still goes through `append`, and so do decision events. There is now one path for anything a board decides, and it is the one where `Board::apply` runs.

Each stored type says which of its records `append` may write alone, through a new required method `Stored::written_alone`. Each implementation is an exhaustive match on `Record`. The rule then sits next to the type it concerns, and a new entity type cannot compile without stating it.

**Milestone 3's wording.** I do not think it forbids this. It asks that `append` apply the event with the model first, refuse what the model refuses, and move the ref by compare-and-swap. All three still hold, and `append` still takes events, for decisions. Its checklist line on two racing appends still holds for `append` itself, on a decision. The mission's notes already name the group write as one of the three writers. If a human reads milestone 3 as requiring `append` to write milestone events, then that is a decision for them. I did not keep the gap on that reading.

**Where the review left room.**

- *Order of the checks.* `append` first checks the record's shape against the head (`WrongRecord`). It then applies the model and validates (`Refused`, `Invalid`). Only after that does it refuse a flow record (`NeedsGroup`). With the model first, a record the model refuses gets the model's refusal, whatever path it would take. It also means the existing tests `an_event_the_model_refuses_is_not_written` and `a_record_that_does_not_fit_the_head_is_refused` keep their calls under test and their expected errors exactly. That covers the fix item of round 0 refused as `Invalid`, and `Done` right after `Started` refused as `OutOfOrder`. The cost: a caller who sends an invalid flow record learns about the path only once the record is valid.
- *A dedicated error variant* rather than a `WrongRecord` reason. The CLI will need to tell "use the group path" apart from a malformed record.
- *Coverage of the append race.* The racing tests on a milestone now race `write_group`, as the brief asks. To keep a race on `append` itself, I added `of_racing_appends_to_one_decision_exactly_one_wins`, with the same assertions as the milestone race.

**New tests** (`crates/minifactory-store/tests/store/append.rs`):

- `the_last_milestone_done_alone_is_refused_by_append`: the board one step before the end, then `append` of MIL-0002's `Done`.
- `a_fix_item_outside_its_verdicts_group_is_refused_by_append`: round 1 open with FIX-0001, then `append` of a new FIX-0002 of round 1, and of FIX-0001's `Started`.
- `a_review_request_then_a_verdict_with_milestones_planned_is_refused_by_append`: MIL-0001 started and MIL-0002 planned. `append` of the review request is refused. A review request is then written by plumbing, as by a foreign writer, and `append` of a valid verdict on top of it is refused too.
- `creations_and_decision_events_still_go_through_append`: a mission, a milestone, a drive and a decision created, then the decision accepted and superseded. Each is read back, and the board reads.
- `of_racing_appends_to_one_decision_exactly_one_wins`: see above.

Each refusal test checks the variant and the reference, that the message names `write_group` on one line, and that the refs under `refs/minifactory/` and `git count-objects -v` are unchanged. Where a board applies, it also checks that `read_board` returns the board read before. On the code before the fix, exactly these three refusal tests failed and every other test passed. I checked that with only the error variant added.

**Tests whose setup changed.** Line numbers are those of the files before `58253fb`. No assertion was removed or loosened.

- `append.rs:55-59`, `an_entity_is_created_then_appended_to`: MIL-0001 is now started by `write_group`, on a board of MIS-0001 created with `[MIL-0001]` and validated. The started head is the group's head for MIL-0001. The test keeps its name: the entity is still created, then appended to, by the store.
- `append.rs:91-98`, `the_latest_state_equals_the_replay_for_every_entity_type_written_by_append`: missions, milestones and fix items are now written by declarations on a board. Validate, the steps of MIL-0001 and MIL-0002, then a not-valid verdict with FIX-0001, then FIX-0001 started and done. Those groups write exactly `mission_history`, `milestone_history(1)`, `milestone_history(2)` and `fix_history(1)`. The mission is checked before the fix item's last step adds a second review request. Decisions and drives are still written by `append`. The four assertions moved unchanged into a `check_written` helper. The test name still says "by append", which is now true only for decisions and drives. I left the name alone so the diff stays a setup change.
- `append.rs:109`, `an_event_the_model_refuses_is_not_written`: MIL-0001 is created and started through its board. The refused `append` itself is unchanged.
- `append.rs:172-188`, `a_stale_head_is_a_conflict_carrying_the_new_head`, and `append.rs:273-280`, `of_racing_appends_to_one_entity_exactly_one_wins`: the start of MIL-0001, both the winning one and the stale or racing ones, is now `write_group` on a board where MIS-0001 already runs. The setup (`running_before_mil1`) plans MIL-0002 first and finishes it, and MIL-0001 second, only created. Starting MIL-0001 is then a group of one change, on its ref alone. So every assertion on that ref holds as written: the conflict names MIL-0001, it expects the creation and finds the winner, and the history is 2 long. With a plain `[MIL-0001, MIL-0002]` plan, the start would also move MIS-0001, and the conflict would name the mission.
- `group.rs:159-179`, `a_group_with_one_conflicting_ref_leaves_all_refs_as_they_were`: the other writer now writes the mission's review request, or MIL-0002's `Done`, with plumbing (`write_foreign` in `common.rs`), on the head the board was read at.
- `group.rs:281-282`, `a_fix_item_created_by_another_writer_meanwhile_is_a_conflict`: the other writer creates FIX-0001 with plumbing (`write_history`).
- `sync.rs:63-69`, `start`, used at `sync.rs:96`, `118`, `124`, `159`, `161`, `198` and `199`: MIL-0001's start is now written with plumbing in the clone given. Each clone stands for another machine, and transport is what these tests check. Through `write_group`, the start would also move MIS-0001 from ready to running, and `diverged == [MIL-0001]` in two tests would no longer hold. `start` now takes the clone's path, and it asserts in addition that the clone's ref is at the head given. `write_foreign` gives each commit its own message, so the two clones' starts in the same second stay different commits (`assert_ne!(a_head, b_head)`).

The board helpers of `group.rs` (`mission_in`, `declare`, `steps`, `before_the_last_done`, `last_done`) moved unchanged to `common.rs` so `append.rs` can use them. `common.rs` also gains `write_foreign` and `write_commit_at`, and `Repo::write_commit` now delegates to the latter. The tests commit `58253fb` does not compile on its own, because it names `StoreError::NeedsGroup`, which `0957598` adds.

## Item 2: a remote name is never read as an option

`fetch` and `push` now pass `--end-of-options` right before the remote. The remote is the only caller-supplied value either call gives to git. The refspec after it is built by the store and starts with `+refs/` or `refs/`. I chose `--end-of-options` over refusing a leading `-`. It also covers whatever else git might parse as an option, and it lets git report the name as an unknown repository, in the one-line `Rejected` error the transport already returns. It needs git 2.24 or later. This environment has 2.43.

The test `sync.rs`, `a_remote_named_like_an_option_runs_nothing`, calls `fetch`, `push` and `sync` with a remote named `--upload-pack=touch <file>`. It also tries `--receive-pack=` and `--exec=`, the options a push reads. It checks that each call returns `Rejected` and that no file appears. Before the fix, `fetch` with `--upload-pack` created the file and the test failed. After it, the test passes.

## Commands

- `cargo fmt --all -- --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: model 140 passed, store 46 passed (40 before this round, plus 5 for item 1 and 1 for item 2), nothing failed or ignored.
- `cargo test -p minifactory-store --test store`, 10 times in a row: 46 passed each time, between 2.4 s and 4.5 s.

## Not done

- The coder's `report.md` still describes `append` as accepting milestone events ("`append` is per entity"). The brief names this file as the report of the round, so I left that one as it is.
- A foreign writer can still write any flow event with plumbing, and `read_board` accepts what validates. That is findings 3 and 4, outside this round.
