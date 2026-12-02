# MIS-0085 review 1

Reviewed head: aa01d6f (work 7927c13..aa01d6f; code final at 7870c15; 3e1f813 adds the MIS-0087 and MIS-0088 drafts and is not reviewed). Lane full, difficulty high.

**Verdict: valid.** No blocking finding. No chore.

**The coder's stop-condition question.** Six existing tests of `tests/cli/initiatives.rs` changed expectations. Five of them change because milestone 4 itself sets the new output: "Its plain output gains `drive <DRV-ID> <INI-ID>` after the initiative's line" and "`show <INI-ID>` lists `link drive <DRV-ID> …` … after its missions". Those are assertions the mission lists as changing, so they do not count toward the limit. One test, `a_plan_naming_nothing_creates_the_mission_as_before`, changed only because a drive number moved (`DRV-0001` became `DRV-0003`, since the two activations before it now create drives). The stop condition reads "if more than five do, stop". One test is not more than five, so the limit holds and this is not a finding. No assertion was weakened: each change adds the drive line or link, or shifts a number. One gap remains: read word for word, the checklist line "Preserved behaviour" lists only `--lifetime`, `Scope::Shared` and the created lines as exceptions. That inconsistency in the mission is note NB-0252, for the author.

## Checks at aa01d6f

- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: CLI unit 519, CLI end to end 842 (1 ignored, pre-existing), model 542, store 383, doc tests 1 and 2; 0 failed. Matches the report.
- `git diff --name-only 7927c13..aa01d6f`: every code, test and doc file is in `touches`. The other files are in this mission's folder or are the two drafts of 3e1f813. No `Cargo.toml` change. No commit after 7870c15 touches `crates/` or `docs/`.
- Order: each tests commit (18134e8, b579864, 3a0ac72, a6d9e46, 8dbddde) comes before its code commit (0dc0c2b, a4e70c2, b8738ab, b59d772, fa61ba1).
- Added non-test source lines hold no `unwrap`, `panic!`, `#[allow]` or `let _ =`. `may_clean`, `validate`, `bound_of`, `binding`, `may_save_as` and `save_refusal` match `Scope`, `InitiativeStatus` and `CleanRefusal` exhaustively. The `_` positions in the tuple patterns are binding slots, not wildcards on an enum.
- `grep -n "lifetime" docs/getting-started.md crates/minifactory-cli/src/notebook.rs`: no `--lifetime`. `notebook::CREATE` equals the command in the doc.

## Full-lane steps

**New tests against the old code.** Each tests commit was run in its own worktree in the scratchpad, with these results:
- 18134e8 (model): 12 new tests fail.
- b579864 (store `clean::`, `initiatives::`, `drives::`): 11 fail.
- 3a0ac72 (CLI `drive::`, `clean::`): 7 fail.
- a6d9e46 (CLI `initiatives::`): 6 fail.
- 8dbddde (CLI `worktree::`, `run_sessions::`): 4 fail.

The tests that pass on the old code are the guards the report names: the human's `may_save_from`, the mission drive cleaned as before, the three old-drive store tests, `drive_create_has_no_lifetime_option`, and the worktree "once" test. A first attempt shared one `CARGO_TARGET_DIR` across these worktrees and ran a stale test binary at a6d9e46 and 8dbddde. The results above are from separate build directories.

**Changed existing tests.**
- At 0dc0c2b (26 files), the changes are setup only: dropped `--lifetime`, `Drive::new` with four arguments, `Scope::Project`, and `BoundState::None`.
- The model test `a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned` lost its half on a cleanable `shared`/`mission` drive. Milestone 1 makes such a drive refused (`Project`), and `a_project_drive_is_never_cleaned` asserts that now. This is a changed behaviour, not a weakened assertion.
- `forms_commands.rs` now prints `project` and `reviewer`, which the checklist lists.
- The six tests in `initiatives.rs` are covered above.
- Three code commits also change new tests. All are setup changes, and the report names them:
  - b8738ab: the clean fixture puts the mission in `running`, and `restored_with_a_file` writes distinct contents.
  - fa61ba1: the `run_sessions` fixture puts MIS-0002 in the state whose turn each role has.

  The assertions do not change.

**Concurrency, five runs** of `cargo test -p minifactory-cli --test cli race::` (5 passed each time, 10.27 s, 10.24 s, 10.34 s, 10.23 s, 10.29 s) and of `cargo test -p minifactory-store --test store lock:: initiatives:: clean:: drives::` (82 passed each time, 42.4 s, 43.4 s, 43.5 s, 39.0 s, 38.5 s).

**Bypass read.**
- `Writer::append::<Drive>` can still create an initiative drive for a draft initiative. `Store::save_drive` judges by role only. Both are the accepted risk of the store's callers.
- The only CLI paths that create drives are `drive create` (guarded by `binding` under the lock), `initiative activate`, and the mission's own drive.
- `bound_to` reads `MINIFACTORY_SESSION` without checking that the session's role is the actor's. See NB-0253, read only, a crafted environment.

## What I tried to break

- **Drives stored before, byte for byte.** The binary built at 7927c13 created `shared`/`permanent`, `shared`/`mission` and `mission`/`mission` drives in clone `a` and synced them to a bare authority. Clone `b` then ran the new binary:
  - `sync`: the drive refs are identical to clone `a`'s (`for-each-ref` diff empty), nothing tampered.
  - `list drives` and `show DRV-0002 --json`: scope `project`, lifetime `mission`, unchanged.
  - `drive restore` of all three as `coder`: `read-only` for DRV-0001 (writer reviewer), `writable` for the other two.
  - `drive clean`: skipped `Permanent`, `Project` and `NoMission`. `drive clean DRV-0002` and `DRV-0003` exit 1.

  Every drive ref was byte for byte the same after all of these. `shared` becomes `project` on read only. Held.
- **Cleaning gate.** `drive clean DRV-0001` of an active initiative's drive exits 1 with "belongs to INI-0001, which is active … fix: minifactory show INI-0001". Run as `reviewer`, it exits 3. After `initiative done`, it cleans. The project refusal was shown above. The draft status and the missing initiative and session are covered by `tests/store/clean.rs`, read and run. Held.
- **`may_save_from` through the CLI** (initiative drive after `initiative activate`):
  - `reviewer` without `MINIFACTORY_SESSION`, and `reviewer` with `SES-0042` (unknown): exit 3 "a reviewer saves it from a session of a mission of INI-0001", nothing written.
  - `coder`: exit 3 "its writers are author, reviewer".
  - `author` without a session: saved.
  - `drive restore` as `reviewer`: `read-only`.

  Held.
- **Activation in one transaction, under contention.** In 15 fresh repositories, four commands ran at once on one draft initiative: two `initiative activate INI-0001` and two `drive create --scope initiative --initiative INI-0001`. Every time, exactly one drive names INI-0001 and the initiative is active. The losers were refused with "INI-0001 is active: it cannot become active" or "INI-0001 already has a drive, DRV-0001". Held.

## Checklist

| Line | Covered by |
|---|---|
| 1 parse, lifetime, writers | model `shared_reads_as_project_and_the_four_scopes_round_trip`, `each_scope_has_its_lifetime`, `each_scope_has_its_default_writers` |
| 2 validate | model `validate_refuses_a_binding_the_scope_does_not_match`, `the_constructors_follow_dec_0047_and_dec_0048` |
| 3 `may_save_from` | model `the_human_may_save_each_scope_from_anywhere`, `an_initiative_drive_is_saved_by_the_author_and_by_a_reviewer_of_its_initiative`, `a_session_drive_is_saved_from_its_session_only`, `a_project_or_mission_drive_is_saved_as_may_save_says` |
| 4 `may_clean` | model `a_project_drive_is_never_cleaned`, `an_initiative_drive_is_cleaned_once_its_initiative_is_over`, `a_session_drive_is_cleaned_once_its_missions_are_over`, `a_mission_drive_is_cleaned_as_before_whatever_binds_it` |
| 5 older drives | store `drives::drives_stored_before_the_four_scopes_read_back_under_their_new_names`, `drives::a_second_clone_syncs_drives_stored_before_the_four_scopes_without_flagging_them`, `clean::drives_stored_before_the_four_scopes_are_cleaned_as_before`; reproduced with the old binary (above) |
| 6 `clean_drive` by scope | store `clean::an_initiative_drive_is_cleaned_only_once_its_initiative_is_done_or_abandoned`, `clean::a_session_drive_is_cleaned_only_once_its_sessions_mission_is_done_or_abandoned`, and the five other new `clean::` tests |
| 7 `activate_initiative`, `initiative_drive` | store `initiatives::activation_with_a_drive_moves_both_refs`, `initiatives::a_drive_that_is_not_for_the_initiative_is_refused_and_nothing_moves`, `initiatives::initiative_drive_gives_none_the_one_and_the_lowest_of_two`, and four others |
| 8 `drive create` outputs | CLI `drive::drive_create_gives_each_scope_its_lifetime_and_its_default_writers`, `drive::drive_create_has_no_lifetime_option` |
| 9 `drive create` refusals | CLI `drive::drive_create_refuses_a_scope_its_binding_does_not_fit` |
| 10 save and restore | CLI `drive::an_initiative_drive_is_saved_by_the_human_the_author_and_a_reviewer_of_its_initiative`, `drive::a_session_drive_is_saved_from_its_session_only`, `drive::a_project_and_a_mission_drive_do_not_read_the_session_variable` |
| 11 `drive clean` | CLI `clean::clean_judges_project_initiative_and_session_drives`, `clean::cleaning_the_drive_of_an_active_initiative_names_its_initiative` |
| 12 `initiative activate`, `show` | CLI `initiatives::activate_creates_the_drive_of_the_initiative_and_says_so`, `initiatives::a_refused_activation_writes_nothing_and_moves_no_counter`, `initiatives::show_lists_each_drive_of_the_initiative_after_its_missions`, and three others |
| 13 active initiative with no drive | CLI `drive.rs` creation and refusal tests through `bare_initiative` |
| 14 worktree | CLI `worktree::the_initiatives_drive_is_restored_after_the_missions_own_and_declared_ones`, `worktree::a_cleaned_initiative_drive_is_skipped_with_one_warning_naming_it`, and two others |
| 15 run | CLI `run_sessions::a_reviewer_or_an_author_session_saves_the_initiatives_drive_under_its_role`, `run_sessions::a_coder_or_a_fixer_session_finds_the_initiatives_drive_read_only_and_saves_nothing` |
| 16 preserved behaviour | the full suite; the changed tests are listed in the report and above |
| 17 docs | the `grep` above |
| 18 fmt, clippy, tests | Checks above |
| 19 report mapping | `report.md`, "Checklist, line by line" |

## Notebook candidates

```markdown
+++
id = "NB-0252"
status = "open"
source = "MIS-0085 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/initiatives.rs"
commit = "b59d772"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Read word for word, the checklist line "Preserved behaviour" of MIS-0085 allows only three kinds of change to an existing test: dropped `--lifetime` arguments, `Scope::Shared` renamed, and the created lines. Milestone 4 requires new output for `initiative activate` and `show <INI-ID>`, so five existing tests in `initiatives.rs` had to change, and a sixth changed because a drive number moved. The review counted only the sixth toward the "more than five" stop condition. A mission whose milestone changes an output should list the tests that assert that output in its preserved-behaviour line.

Author guidance for `write-mission`: when a milestone changes an existing output, name it in the preserved-behaviour line. One sentence in the skill.
```

```markdown
+++
id = "NB-0253"
status = "open"
source = "MIS-0085 review 1, note 2"
file = "crates/minifactory-cli/src/drive.rs"
commit = "b8738ab"
kind = "question"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`bound_to` takes the session from `MINIFACTORY_SESSION` and the initiative from that session's mission. It does not check that the session's role is the actor's (`MINIFACTORY_ROLE`), or that the session is still live (the report states this second point as a choice). So a reviewer whose environment names a coder's session of a mission of the initiative may save the initiative drive. `run` sets both variables consistently, so only a hand-set environment does this, and the mission accepts that the CLI trusts the variable.

If wanted, a later mission makes `bound_to` require `session.role == role`; a few lines and one test.
```

The coder's two candidates in `report.md` (the hand-written `StoreError` lists in `read_failure`/`save_failure`, and the `-` state on a cleaned initiative drive's link) are sound. I support recording them as written.

## Notebook upkeep

Open notes on files this mission touched: NB-0025 (`lock.rs`); NB-0095, NB-0169, NB-0187, NB-0188, NB-0195, NB-0213, NB-0222 (`run.rs`); NB-0158 (`worktree.rs`); NB-0165, NB-0197, NB-0237 (`read.rs`); NB-0247, NB-0249 (`initiative.rs`, on `done`, which this mission left unchanged). This mission fixes none of them and makes none of them obsolete. All stay open.
