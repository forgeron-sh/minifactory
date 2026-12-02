# MIS-0083 review 1

Reviewed head: 94c4f88 (work aa0a30c..94c4f88, no merge). Lane full, difficulty high.

**Verdict: valid.** No blocking finding. No chore.

## Checks at 94c4f88

- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 522, store 363 (+1 doc test), CLI unit 519, CLI end to end 806 (1 ignored, pre-existing), 2 doc tests; 0 failed. Matches the report.
- `git diff --stat aa0a30c..94c4f88`: 46 files, all in `touches` or this mission's folder. No `Cargo.toml` change, no dependency.
- Order: each tests commit (baf1a06, fe2dcca, a3b9add, 86aae4d) precedes its code commit (256550c, b1b5cd5, 6843544, b13119b).

## Full-lane steps

**Test commits run alone** (a worktree in the scratchpad, its own `CARGO_TARGET_DIR`). Each compiles. Failing there:
- baf1a06: 6 model tests (`initiative::tests::*`: the pairs, other initiative, replay, title, goal, `validate`) and 6 store tests (`initiatives::*`: draft creation, events, refused event, content rule, sync, abandoned draft). The identifier, layout, strays and tampering tests pass on the stub, as the report says.
- fe2dcca: 16 CLI tests, the 13 of `initiatives.rs` plus `help::the_help_lists_work_then_read_in_their_order`, `marker::every_command_that_writes_…`, `race::every_write_command_waits_for_the_store_lock`.
- a3b9add: 5 model tests (the 2 new ones and 3 older byte tests, from the stub writing `null`) and 15 CLI tests, among them the six `done_is_refused_by_a_*_mission`, `done_is_refused_naming_a_mission_ref_that_cannot_be_read`, the plan tests and the links.
- 86aae4d: the 4 new `status::*` tests and the 2 view unit tests.

**Changed existing tests.** `id/tests.rs` (`ALL.len()` 13 to 14, three times), `debt/tests.rs` and `defect/tests.rs` (`refused.len()` +1), `tests/cli/help.rs` (Work list), `marker.rs` (`WRITING` 43 to 47), `race.rs` (four rows and one setup line), `tests/store/group.rs` (one arm added to an `unreachable!` match), `tests/store/objects.rs` (rows added), `tests/cli/common.rs` (`mission` delegates to the new `mission_of` with none). No assertion removed or loosened.

**Concurrency, five runs** of `cargo test -p minifactory-cli --test cli -- race:: initiatives::`: 35 passed each time, 11.35 s, 11.61 s, 11.74 s, 11.89 s, 11.60 s.

**Bypass read.** The three gates live only in `initiative.rs` of the CLI (`require_human` before `shown::parse` and `init::open`); `execute` refuses a malformed marker first for every writing subcommand. A caller of `Writer::append::<Initiative>` can append an event without the gate, as for `Decision`: the store does not know actors (crafted caller, note 2). A mission written through the store helpers can name any initiative: accepted risk of the mission.

## Checklist

| Line | Covered by |
| --- | --- |
| 1 `apply` pairs | `initiative/tests.rs` `each_event_is_accepted_or_refused_on_each_status`, `an_event_of_another_initiative_is_refused_on_every_status` |
| 2 content rules | `the_title_is_one_line_of_at_most_120_characters`, `the_goal_is_a_non_blank_text_of_at_most_2048_bytes`, `a_stored_initiative_is_checked_by_the_same_rules` |
| 3 `INI-0001` | `id/tests.rs` `an_initiative_identifier_is_an_entity_kind_of_its_own`, `flow/tests.rs` state names, `tests/store/objects.rs` ref names and `named` |
| 4 store | `tests/store/initiatives.rs` (11 tests) |
| 5 `initiative new` | `the_human_creates_a_draft_initiative_…`, `each_agent_role_creates_…`, `a_title_or_a_goal_the_model_refuses_…` |
| 6 gates to agents | `the_three_gates_are_refused_to_every_agent_role_before_the_store_is_opened` (3 × 4 × 2 ids × inside/outside; the outside directory stays empty) |
| 7 human moves | `the_human_activates_then_finishes_and_abandons`, `with_an_authority_a_gate_ends_with_the_unsent_lines`, `a_move_the_life_cycle_does_not_allow_…`, `an_identifier_that_names_nothing_or_another_kind_…` |
| 8 reads | `show_and_initiative_show_…`, `list_initiatives_and_initiative_list_…`, `log_prints_the_creation_…`, `search_finds_an_initiative_…` |
| 9 generic arms | `the_generic_reads_and_note_moves_know_the_initiative_kind` |
| 10 marker, lock, help | `marker.rs`, `race.rs` (4 rows each), `tests/cli/help.rs`, unit test in `src/help.rs` |
| 11 older missions | `entity/tests.rs` `a_mission_names_an_initiative_and_an_older_one_reads_back_with_none_unchanged`, `a_mission_snapshot_with_or_without_an_initiative_survives_its_events` |
| 12 `mission new` | `a_plan_naming_a_draft_or_an_active_initiative_…`, `a_plan_naming_nothing_…`, `a_plan_naming_an_initiative_that_does_not_exist_or_is_closed_…`, `a_malformed_initiative_in_a_plan_…` |
| 13 links | `show_of_an_initiative_lists_the_missions_naming_it_in_identifier_order`, `show_of_a_mission_ends_its_links_with_its_initiative` |
| 14 `done` vs missions | `done_is_refused_by_a_{draft,ready,running,mission_in_review,mission_in_problem,held}_mission`, `done_names_every_mission_under_way_…`, `done_is_refused_naming_a_mission_ref_that_cannot_be_read`, `done_is_accepted_with_only_done_and_abandoned_missions_…`, `abandon_checks_no_mission_…` |
| 15 `status` | `tests/cli/status.rs`: the 4 tests from line 622 |
| 16 view | `view/tests.rs` `a_draft_initiative_is_a_needs_you_row_counted_once`, `view/act_tests.rs` `a_draft_initiative_offers_no_key_and_v_runs_nothing_while_a_draft_mission_keeps_v` |
| 17 preserved | the changed tests above; diff stat inside `touches` |
| 18 checks | above |
| 19 report | the report maps each line |

## What I tried to break

Run with the binary at 94c4f88 in scratch repositories.

- **`mission new` naming INI-0001 against `initiative done INI-0001`, started together, 25 fresh repositories.** No run ended with a `done` initiative and a mission naming it. 6 times the mission won (`cannot finish INI-0001: a mission of it is under way: MIS-0001 draft`), 19 times `done` won (`cannot create the mission: it names INI-0001, which is done`). Both orders occur, and the store lock serializes them.
- **Gates by an agent.** `MINIFACTORY_ROLE=coder minifactory initiative done INI-0001`: exit 3, `initiative done is a human gate … (DEC-0010)`.
- **Older mission bytes.** A mission created from a plan without the key: its `state.json` holds no `initiative` text (grep count 0).
- **A stray ref in the missions folder** (`refs/minifactory/missions/junk`, pointing at a code commit): `done` refuses naming it, exit 1. After it is removed, `done` passes (the coder's ruling, note 1).
- **`done` on a draft initiative that has a draft mission:** exit 1, but the line names the mission under way, not the status `draft` (note 3).
- **`show` of an abandoned mission naming an initiative:** `show MIS-0002` ends with `link initiative INI-0001 active T`.

## Process

Tests before code in each milestone; test commits compile alone; no file outside `touches`; no dependency; no `unwrap`, `panic` or `#[allow]` in non-test code added; matches on `EntityKind`, `EntityId`, `MissionState` and `InitiativeStatus` are exhaustive. The coder's rulings are acceptable: a stray mission ref blocking `done` is the safe answer the mission asks for when the check cannot be made; `show <INI-ID>` leaving out an unreadable mission follows `list`; `kind_word` reading `INI` in milestone 2 is needed by `list initiatives`.

## Notebook candidates

```markdown
+++
id = "NB-0247"
status = "open"
source = "MIS-0083 review 1, note 1"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "94c4f88"
kind = "design"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`initiative done` refuses on any stray `list` reports in the missions folder, not only on a mission ref that fails to read: a misnamed ref (`refs/minifactory/missions/junk`) or a ref of another kind blocks every initiative's `done` until it is removed. Reproduced: exit 1, `refs/minifactory/missions/junk cannot be read, and may be a mission of INI-0001 that is under way`. The coder chose it as the safe answer; it is not a block, since the mission asks for refusal when the check cannot be made.

A later mission could refuse only on strays whose name parses as a mission identifier; a few lines in `under_way`.
```

```markdown
+++
id = "NB-0248"
status = "open"
source = "MIS-0083 review 1, note 2"
file = "crates/minifactory-store/src/stored.rs"
commit = "94c4f88"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

The three human gates of an initiative are enforced only by the CLI (`require_human` in `crates/minifactory-cli/src/initiative.rs`); a caller of `Writer::append::<Initiative>` appends `Activated`, `Done` or `Abandoned` with any role, and `initiative done`'s check of missions under way is likewise CLI-only. Same shape as `Decision`, and DEC-0010 places the check in the CLI. Not a block: only a caller written to bypass its own gate takes this path.

None needed unless a decision moves gates into the store.
```

```markdown
+++
id = "NB-0249"
status = "open"
source = "MIS-0083 review 1, note 3"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "94c4f88"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`initiative done` on a draft initiative that has a draft mission names the mission under way (`a mission of it is under way: MIS-0002 draft`), not the status `draft`, because the `make` closure checks missions before `apply` checks the life cycle. Exit 1 and nothing written, so only the message is off; the checklist line "`done` on a draft one … exit 1 naming its status" is tested without missions and holds there. Read literally over a draft initiative with missions, it is false.

Apply the event to a copy before checking missions in `done` (swap two lines in `gate`'s closure or check `initiative.status` first); cheap.
```

## Notebook upkeep

Open notes on files this mission touched (NB-0165, NB-0197, NB-0237 on `read.rs`; NB-0152, NB-0153, NB-0207 on `transport.rs`; NB-0236 on `note.rs`): none is fixed or made obsolete by this mission. No change proposed.
