# MIS-0007 report

## What was built

Every step of the flow of DEC-0002 now has a command, and each command checks who runs it. A whole mission runs through the compiled binary in the end-to-end tests: created, validated, coded, refused, fixed, accepted, and carried by `sync` to a second clone. Each milestone has a tests commit followed by a code commit. On the final commit, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 153 model tests, 84 store tests, 72 CLI end-to-end tests, 9 CLI unit tests and 3 doc tests. The race and lock tests passed five runs in a row.

The commands are these. Each prints one line, or one JSON value with `--json`, and takes only identifiers the model parses.

| Command | Who | What it writes |
| --- | --- | --- |
| `decision propose --title --body` | anyone | allocates a `DEC`, creates it proposed |
| `decision accept`, `reject <DEC>` | human gate | one event on the decision |
| `decision supersede <DEC> --by <DEC>` | human gate | one event that names the replacing decision |
| `mission new --from <plan.toml>` | anyone | the milestones, then the mission, as a draft |
| `mission ready <MIS>` | human gate | the group of `Declaration::Validate` |
| `mission resolve <MIS> done\|abandoned` | human gate | the human's decision on a mission in problem |
| `milestone start`, `tests-written --files`, `implementation-done --files`, `done <MIL>` | coder | the group the board decides |
| `review valid`, `review not-valid --finding <MIS>` | reviewer | the verdict, and one `FIX` per finding when a round opens |
| `fix start`, `fix done <FIX>` | fixer | the group the board decides |

**Milestone 1, create and validate.** The model gains `Decision::superseded_by`, which refuses a decision superseding itself or being superseded by one that is not accepted, and `Mission::unsettled`, which lists the decided decisions that are missing or not accepted. `DecisionEvent::Superseded` now carries `by`. The fold refuses `by` equal to the decision itself, so a replay of a hand-written event refuses it too.

The store gains `Store::writer`. It takes the store-wide lock and holds it until it is dropped, and it writes through `allocate`, `append` and `write_group` without taking the lock a second time. `write_group` itself now takes the lock before it writes its commits, not only around the transaction.

`mission new` reads a TOML plan and checks it with the model's `plan_issues` before it allocates anything. The milestones are created before the mission, so a mission never lists a milestone that does not exist. `mission ready` reads the board, so a plan with issues is refused with every issue named. The model then decides the validation, which refuses a mission that is not a draft. Last, the decided decisions are checked.

**Milestone 2, the coder.** `Store::content_hash` hashes the files and directories given, never `.git`. Each file is named by its path from the working tree's root, so the hash depends neither on the current directory nor on how the path is written. The manifest lists, in path order, each path, a NUL and its git blob id, one per line, and the hash is the git blob id of that manifest. `git hash-object` computes the same value, and the tests check it that way. No dependency was added for it: gix already computes blob ids.

The milestone commands read the board of the milestone's mission and write the group the model decides. The first start also starts the mission, and the last done also requests the review, in the same transaction.

**Milestone 3, the reviewer and the fixer.** `review not-valid` turns each finding into a fix item: its first line is the title and the whole text is the body. The model gains `Board::next_round`, so the CLI knows whether the refusal opens a round before it allocates. After the third round no identifier is allocated, the mission goes to `problem`, and the line says the human decides.

The human's decision is `mission resolve <MIS> done|abandoned`, a new `MissionEvent::Resolved` that only a mission in problem takes. `abandoned` is a new `MissionState` that no event leaves.

NB-0023 is fixed in the store. `write_group` refuses a group that holds a review request, a verdict or a resolution while a fix ref that may hold one of the mission's items cannot be read. Such a ref is attributed by the latest snapshot of its own fix item found in its history. One whose history shows another mission does not block. One with no such snapshot, such as a ref at a counter, could belong to any mission, so it blocks. `Store::unreadable_items` lists these refs.

**Milestone 4, roles and gates.** `require_role` refuses a role-owned command to an agent of another role, naming the command, the role and the owner. The human gates call `require_human`, which MIS-0006 built. Both checks run before anything else, so a refused agent never hashes a file nor reads the board. The human, and any process whose `MINIFACTORY_ROLE` is not an agent role, may take any step.

**Milestone 5, conflicts, locks and the whole flow.** Every write command holds the store lock from its first read to its last write. A store conflict makes the command read and decide again, three attempts in all. After the third it fails on one line with the ref and its new head. NB-0028 is fixed in `sync`: a refused push names `minifactory log` only for the first diverged entity, and gives a diverged counter only its `git update-ref`.

## The git configuration

The store runs the `git` binary for `fetch`, `push` and `config`.

It **overrides** these user settings, each with a test that runs `sync` through the binary:

- `push.negotiate=false`. Negotiation runs a `git fetch --negotiate-only` of its own before the push. The test sets `push.negotiate=true` and checks that git's trace holds no `--negotiate-only`.
- `push.gpgSign=false`. A signed push fails on an authority that does not take one: `fatal: the receiving end does not support --signed push`. The test sets `push.gpgSign=true` and checks that the push goes through.
- `core.hooksPath=/dev/null`. A pre-push hook is written for the code, and may refuse refs it does not know. The test installs a hook that exits 1 and checks that the push goes through. This path assumes a Unix system, as the rest of the transport does.
- `maintenance.auto=false` and `gc.auto=0`, kept from MIS-0005. The test sets `gc.auto=1` and `maintenance.auto=true` and checks the trace for `gc --auto` and `maintenance run --auto`. I checked in a scratch copy that the test fails without the override.

It **keeps** the settings that say how to reach the authority: credential helpers and `url.<base>.insteadOf` rewrites. A test points the remote at `authority:`, which only a rewrite turns into the authority's path, and checks that the sync goes through. The credentials are not tested, since the tests have no authority that asks for any.

## Checklist, line by line

CLI end-to-end tests are in `crates/minifactory-cli/tests/cli/<file>.rs`. CLI unit tests are in `crates/minifactory-cli/src/<file>.rs`. Store tests are in `crates/minifactory-store/tests/store/<file>.rs`. Model tests are in `crates/minifactory-model/src/<module>/tests.rs`.

| Line | Tests |
| --- | --- |
| Every command exists, prints one line or one JSON value, takes only model identifiers | Every write in the CLI tests goes through `step` or `step_as` in `common.rs`, which assert exit 0 and one line of stdout, and parse it with `--json`. Malformed identifiers: `create.rs` `a_decision_step_the_model_refuses_writes_nothing_and_names_the_status`, `coder.rs` `a_step_out_of_order_...` (`MIS-0001` given to `milestone start`), `review.rs` `a_review_or_fix_step_...` |
| `mission new --from` creates milestones and mission; a gap or duplicate is refused naming it; no `milestone add` | `create.rs`: `mission_new_creates_the_milestones_then_the_mission_as_a_draft`, `mission_new_refuses_a_plan_with_a_gap_or_a_duplicate_naming_the_issue` (also an order issue, an unknown or malformed decision, no milestone, an empty title, an unknown field, a file that is not TOML, a missing file), `there_is_no_command_that_adds_a_milestone_to_a_mission`, `a_creation_that_stopped_half_way_is_listed_and_a_retry_finishes_it` |
| Every human gate refused to every agent role, every role-owned command refused to the other roles, with `MINIFACTORY_ROLE` set | `roles.rs`: `every_human_gate_is_refused_to_every_agent_role`, `the_coders_commands_are_refused_to_the_other_roles`, `the_reviewers_and_the_fixers_commands_are_refused_to_the_other_roles`, `the_human_can_take_every_step`, `anything_but_an_agent_role_marker_is_the_human`. `flow.rs`: `every_gate_is_refused_to_every_role_and_sync_carries_the_whole_history`. Unit: `actor.rs` `require_role_accepts_the_owner_and_the_human_and_refuses_the_others` |
| `mission ready` refuses a decision not accepted, and a plan with issues, naming them | `create.rs`: `mission_ready_refuses_a_decision_that_is_not_accepted_naming_it`, `mission_ready_refuses_a_plan_with_issues_naming_them` (a gap and a missing milestone, both named). Model: `entity` `a_mission_is_settled_once_every_decided_decision_is_accepted` |
| The hashes are computed from files, and changing a test file between two runs changes the recorded hash | Store `hash.rs`: four tests, including the value computed by `git hash-object`. `coder.rs`: `the_recorded_test_hash_is_read_from_the_files_and_changes_with_them`, `the_coder_runs_a_milestone_through_its_four_steps`. `flow.rs`: `a_whole_mission_reaches_done_through_the_binary` |
| A command the model refuses writes nothing (refs compared) and names the expected step | `coder.rs` `a_step_out_of_order_is_refused_naming_the_expected_step_and_writes_nothing`, `review.rs` `a_review_or_fix_step_the_model_refuses_names_the_expected_step_and_writes_nothing`, `create.rs` decision and plan refusals. Each compares every ref under `refs/minifactory/`, counters included, before and after |
| The last `done` and the move to review are one group in one atomic transaction | `coder.rs`: `the_last_done_requests_the_review_in_the_same_group` (the output lists both entities), `the_last_done_and_the_review_request_move_together_or_not_at_all` (with a lock left on the mission's ref, the milestone's ref does not move either). `review.rs` checks the same for the last `fix done` |
| The end-to-end flow reaches `done`, and three rounds reach `problem`, through the binary | `flow.rs`: `a_whole_mission_reaches_done_through_the_binary`, `three_refusals_end_in_problem_through_the_binary`. `review.rs`: `a_refusal_after_the_third_round_leaves_the_mission_in_problem` |
| A second clone fetches the whole history through `sync`, and its `board` equals the first's | `flow.rs` `every_gate_is_refused_to_every_role_and_sync_carries_the_whole_history`: same refs and targets, and the same text and JSON for `board`, `list`, `log` and `inbox` |
| Two writers racing on one entity: one takes the step, the other reports the refusal or the conflict, never a corrupted ref | `race.rs`: `two_writers_racing_on_one_step_never_both_take_it` (the ref is verified against its replay), `two_humans_racing_on_one_gate_never_both_pass_it`, `concurrent_proposals_each_get_their_own_identifier`, `a_sync_never_pushes_part_of_a_mission_creation`, `every_write_command_waits_for_the_store_lock`. Unit: `write.rs` retry tests |
| anyhow in the CLI, thiserror in the libraries, no unwrap, panic, unchecked index or `let _ =`, exhaustive matches, clippy | Clippy with the workspace lints. A grep of the non-test sources finds only the two `_ =>` arms MIS-0006 had, both on foreign enums (clap's `ErrorKind`, `serde_json::Value`). Every new `StoreError`, `MissionState`, `MissionEvent`, `Change`, `PlanIssue` and `Unsettled` match lists its variants |
| A new dependency has its reason and no copyleft licence | `toml` in the CLI's `Cargo.toml`, with its reason. It brings `indexmap`, `serde_spanned`, `toml_datetime`, `toml_parser`, `toml_writer` and `winnow`, all MIT or Apache-2.0. The hash needs no new dependency |

NB-0023: store `unreadable.rs` (four tests) and CLI `review.rs` `nothing_advances_a_mission_while_one_of_its_fix_items_cannot_be_read` and `a_valid_verdict_is_refused_while_a_fix_item_cannot_be_read`. NB-0028: `sync.rs` `a_diverged_counter_gets_only_the_update_ref_and_log_names_an_entity` and `a_counter_that_diverged_alone_gets_no_log_command`.

## Tests run against the code before the change

- **On `main` (`f7f6f50`)**, in a scratch worktree with its own target directory, with this branch's `sync.rs` tests. Five failed: the two NB-0028 tests, and `push.negotiate`, `push.gpgSign` and the pre-push hook. Two passed:
  - the gc and maintenance test, because `main` already had that override. Without the override it fails.
  - the URL rewrite test, which checks a setting that is kept.
- **On the milestone 3 tests commit (`326deb8`).** The NB-0023 tests need types this mission adds, so they cannot compile on `main`. They ran here instead, where the code before the fix compiles with them. Three of the four store tests failed. The fourth checks that a step short of the round's close is not blocked, so it passes on both sides.

## Decisions where the mission left room

- **Who may propose and plan.** `decision propose` and `mission new` are open to every role, since the mission lists neither among the gates nor among the role-owned commands. A draft waits for `mission ready` all the same.
- **The plan format** is TOML: `title`, `body`, `decided`, then one `[[milestones]]` table per milestone with `position`, `title` and `body`. The checklist asks for a refused gap or duplicate, so positions are written, not implied by the order. A plan whose entries are not in the order of their positions is refused too. The model checks the plan on one provisional identifier per entry, and the CLI tells each issue in terms of the plan's entries. A plan with no milestone, or an empty title, is refused, and so is a decided decision that does not exist. A decision that is still proposed is allowed until `ready`.
- **Finishing a half creation.** A retry reuses a mission identifier that was allocated and never created when every milestone created for it matches an entry of the plan, by position, title and body. It creates only the entries that are missing. `list milestones` reports such milestones as orphans, in text and under `orphans` in JSON. A plan that matches no orphan allocates a new mission and leaves the orphans alone.
- **`supersede --by`** is recorded in the event, which changes `DecisionEvent::Superseded`. The existing tests that build one gain `by: DEC-0009`, and none of their assertions changed. The snapshot does not record `by`; `log` shows it.
- **The human's decision after a problem.** No decision says what the human may decide, so I chose the smallest set: the work stands (`done`) or is given up (`abandoned`). Anything else, such as more rounds or a changed plan, is a new mission, as the mission says of plans. This adds a state and an event to the model. **A human should confirm it with a decision**, since it is model behaviour no accepted decision describes.
- **The lock and the retries.** A command holds the store lock from its first read to its last write. Two writers in one repository therefore never conflict: the second waits and then meets the model's refusal, as the race tests show. The retries remain for writers that do not take the lock, such as `git update-ref` or another tool, and are tested in unit tests. I found no way to provoke a conflict through the binary that would not be a race in the test itself.
- **NB-0023 blocks more than it must.** An unreadable fix ref that cannot be attributed to a mission stops every mission's review, verdict and resolution until it is repaired or removed. The error names the ref. I chose this over letting a board read as complete. A resolution is blocked too, since `done` moves a mission past its items. `review not-valid` checks for these refs before it allocates, so this refusal does not move a counter either.
- **Identifiers at the last refusal.** After the third round the findings open no round, so the CLI allocates nothing and the findings are not recorded. The line points the human to `mission resolve`.

## Not done, and why

- **Findings of the last refusal** are not kept anywhere. They have no round to be fix items of, and recording them would need a new field or event. The human sees the mission in `problem` in the inbox, and the reviewer's notes belong to its drive, which a later mission builds.
- **The actor is not in the log.** DEC-0010 says the log distinguishes `human` and `agent:<role>`, but the store still signs every commit as `minifactory`, as its comment says. The checklist does not ask for it, and recording it means a store change on every write path. It is worth a mission of its own.
- **Fetching before allocating (NB-0027).** The mission names NB-0023 and NB-0028, not this one. A command that allocates does not fetch first, so two clones that allocate between syncs still diverge on a counter. `sync` now names a runnable fix for that case.
- **`Role` still parses `human via mcp` (NB-0030).** Outside this mission.

## Commits that changed tests

- `DecisionEvent::Superseded` gained `by` (milestone 1 tests commit), so the four model tests (six places) and three store tests that build one now give `by`. No assertion changed.
- The store's `hash.rs` tests, in the milestone 2 code commit: `&[x.clone()]` became `slice::from_ref(&x)` for clippy, and fmt rewrapped those lines. No assertion changed.
- `there_is_no_command_that_adds_a_milestone_to_a_mission` (milestone 1) reads `minifactory milestone --help`. It failed after the milestone 1 code commit and passes from milestone 2 on, as that commit says.
- The tests commits add stubs that let the tests compile and fail: `superseded_by`, `unsettled`, `Store::writer` without the lock, `content_hash`, `next_round`, `require_role`, the refused resolution, and a single retry attempt. The code commits replace only the stubs.
