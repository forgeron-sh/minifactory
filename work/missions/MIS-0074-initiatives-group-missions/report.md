Done, with two test files outside the touches changed (below). The first run of this mission stopped on five files outside the touches; the supervisor added them (commit 729720c), and this report covers the whole mission.

## What was built

- Model: `EntityKind::Initiative` (prefix `INI`), `InitiativeId`, `Initiative` (title, body, creation moment, and the set of missions the events give), `InitiativeEvent` (`mission_added`, `mission_removed`; the creation is the first commit), and `Initiative::derive`, the pure function of DEC-0047's table. The state is `InitiativeState` (`planned`, `active`, `done`) and the progress `InitiativeProgress` (`done/total`).
- Store: one ref per initiative under `refs/minifactory/initiatives/`, its counter, `Stored` for `Initiative`, and the arms in `layout`, `transport` (tamper check, mission lookup) and `read` (the id lookup). `sync` needed no change: the refs travel as the other kinds' do.
- CLI: `initiative new|add|remove`, `list initiatives` (with `--state` on the derived state), `show INI-ID`, `log INI-ID`, `search`, `--help` (the Work circle, next to `mission`), and a paragraph in `docs/getting-started.md`.

## Files outside the touches

- `crates/minifactory-store/tests/store/group.rs`: an exhaustive match on `EntityId` in a test; one arm added to the `unreachable!()` list.
- `crates/minifactory-cli/tests/cli/help.rs`: the test of the Work circle compares an exact list; `initiative` added after `mission`. It is a changed expectation, not a weakened one. The checklist line "their existing tests pass unmodified" holds for every other test.
- `crates/minifactory-cli/src/sync.rs` needed no arm (its match falls through on `Named::Entity(_)`), so the touches list was one file longer than needed.

## Rulings

- The state of an initiative cannot be read from its snapshot, so `Shown for Initiative` has no state and the CLI builds the row from the missions (`initiative.rs`). A mission that cannot be read counts in the total, is shown `missing` or `unreadable`, and keeps the initiative `active`: it is neither unstarted nor finished. Cost if wrong: an initiative with a lost mission shows `active` instead of `planned` or `done`.
- Plain `member` line: `member <MIS-ID> <state> <title>`, then ` also in INI-NNNN` once for each other initiative that holds it. DEC-0047 fixes no place for the mark; after the title keeps the line greppable. JSON has `also_in`, a list.
- `show` JSON: the row fields (`id`, `title`, `state`, `done`, `total`, `missions`), plus `kind`, `body`, `members` and `snapshot`.
- Log names the events `created`, `mission_added`, `mission_removed`, as the model's variants are named.
- `add` also refuses the same mission twice in one request, with no write.
- `ui.rs` is outside the touches and names an initiative `entity` in the plain form; `Row::plain_line` in `shown.rs` now names it `initiative`.

## Tests that passed when written

- The store tests of initiatives (5) and the `log` and `--help` CLI tests pass on code added with the kind (milestone 1) or milestone 2. They guard those; none was seen failing. The model tests of the kind and of the event names, and the empty and `Draft`-only `planned` cases, passed against the stubs of the tests commit, which returned `planned`.
- Everything else was seen failing first for the reason the line gives (the stubs, then `unrecognized subcommand 'initiative'`, then the missing views).

## Checklist

All lines: `cargo test -p minifactory-cli --test cli initiatives` (33 tests), `-p minifactory-model initiative` (14), `-p minifactory-store initiatives` (5).

- State of each case: model `an_initiative_with_no_mission_is_planned`, `..._draft_and_ready_missions_only_is_planned`, `one_running_mission_makes_the_initiative_active`, `one_done_and_one_draft_is_active`, `done_and_abandoned_missions_only_make_it_done`, `every_other_state_of_a_mission_keeps_the_initiative_active`.
- `2/4` progress: `the_progress_counts_abandoned_missions_in_the_total`.
- `INI-0001`, then `INI-0002`, each one ref: CLI `new_allocates_ini_0001_then_ini_0002_each_one_ref`.
- `add INI-0001 MIS-0001 MIS-0002` and `show`: `add_adds_every_mission_given_and_prints_one_line_each`, `show_prints_the_row_then_a_member_line_for_each_mission_then_the_body`.
- Refusal naming INI-0001, INI-0002 unchanged: `add_refuses_a_mission_in_another_initiative_naming_it_and_writes_nothing`.
- `MIS-0099` unknown adds neither: `add_with_one_unknown_mission_adds_none_of_them` (and `add_with_one_mission_in_another_initiative_adds_none_of_them`).
- Same initiative, and `remove` of a mission not in it: `add_refuses_a_mission_already_in_the_same_initiative_and_writes_nothing`, `remove_refuses_a_mission_not_in_the_initiative_and_writes_nothing`.
- `remove`, then added elsewhere: `remove_takes_a_mission_out_and_it_can_then_join_another_initiative`.
- Four agent roles and no role succeed; `koder` (and four other malformed values) refused before any write, byte for byte as `decision accept`: `every_agent_role_and_the_human_run_the_three_commands`, `a_malformed_marker_is_refused_by_each_command_before_any_write`.
- Sync between two clones: store `an_initiative_reaches_a_second_clone_through_sync`, CLI `an_initiative_created_in_one_clone_appears_in_the_other_after_sync`.
- List line and the three forms: `list_prints_one_plain_row_...` (prints exactly `initiative INI-0001 active 1/2 Greetings`), `list_in_the_json_form_...`, `list_in_the_human_form_...`, `show_in_the_json_form_...`, `show_in_the_human_form_...`.
- `also in` and its repair: `two_clones_that_add_one_mission_to_two_initiatives_see_it_marked_until_one_removes_it`.
- `log` and `search`: `log_lists_created_added_and_removed_in_order`, `search_finds_an_initiative_by_its_title_and_by_its_body`.
- `--help`: `help_lists_initiative_with_the_humans_commands`.
- Other kinds unchanged: the whole suite below, with the one `help.rs` expectation above.

## Final checks, on commit 2d0a407 plus this report

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 320, store 312 (+1 +2 doc tests), CLI binary 476, CLI integration 688 passed and 1 ignored (as before), 0 failed.
- The CLI test binary run as uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups`, from `/tmp`, with `/home`, `/home/user` and the repository made traversable): 688 passed, 1 ignored, exit 0.
- The tests write nothing large to the runner's stdout or stderr.

## Notebook candidates

- `ui::kind_word` names an unknown prefix `entity`; a new kind has to be added there as well as in `shown.rs`.
- The plain `sync` prints one line per ref, so a test cannot `step` it.
