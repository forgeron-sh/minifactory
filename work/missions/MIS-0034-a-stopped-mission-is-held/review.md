# Review of MIS-0034

**Reviewed head:** `97aa614` (branch `claude/mis-0034-held`). Lane: full. First review.

**Verdict: valid.** No blocking finding. No chores.

## Commands at `97aa614`

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 144, cli end to end 334 (1 ignored), model 247, store 193 + 1 + 2; 0 failed. Same counts as the report.
- `cargo test -p minifactory-cli --test cli held::` five times in a row: 10 passed each time, 0.66 to 0.78 s per run.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Hold from ready, running, review, done; release gives back state and round | model `a_hold_is_accepted_from_ready_running_review_and_done_and_a_release_gives_them_back`, `the_fix_round_survives_a_hold_and_its_release` | covered; fails at `dc2e091` |
| Hold refused from the four other states; release when not held; other events while held | model `a_hold_is_refused_from_draft_problem_abandoned_and_held`, `a_release_is_refused_when_the_mission_is_not_held`, `every_other_event_is_refused_while_held`, `every_declaration_but_the_release_is_refused_while_held` | covered |
| Old snapshot reads back with no hold | model `a_snapshot_written_before_holds_existed_reads_back_with_no_hold` | covered |
| Every exhaustive match has its arm, no `_` | tree builds; `flow.rs`, `drive.rs`, `group.rs`, `inbox.rs`, `run.rs`, `orchestrate.rs` read at the head; `git diff 2e08140..HEAD` adds no `_ =>` and no `_ \|` | covered |
| Hold and release for the human, refused to each agent role | e2e `hold_and_release_are_refused_to_every_agent_role_with_nothing_recorded` | covered |
| Inbox shows reason and next, text and JSON | e2e `a_held_review_mission_is_in_the_inbox_...`, `hold_release_and_the_inbox_item_have_their_json` | covered |
| `run` refused for every role, accepted after release | e2e `a_held_review_mission_is_in_the_inbox_...`, `a_fix_round_is_not_lost_by_a_hold`; unit `a_held_mission_is_refused_to_every_role_...` | covered |
| `orchestrate` stops before any session | e2e `orchestrate_on_a_held_mission_stops_before_any_session`; unit `a_held_mission_stops_with_its_reason_and_the_release` | covered |
| More than one line refused, nothing recorded | e2e `a_reason_or_a_next_command_of_more_than_one_line_is_refused_with_nothing_recorded` | covered |
| Preserved behaviour | existing suites pass; the diff of existing tests only adds `held: None`, `Held` in state lists and arms | covered, no assertion weakened |
| fmt, clippy, tests, `held` five times | commands above | covered |
| Report maps every line | `report.md` table | covered |

## Exhaustive matches

A search of `crates/` for `MissionState::`, `MissionEvent::`, `MissionStep::` and `Turn::` outside tests finds `store/src/group.rs`, `cli/src/{merge,orchestrate,inbox,run}.rs`, `model/src/{drive,flow}.rs`. All but `merge.rs` were changed; `merge.rs` only compares `state != Done`, so it has no match to extend. `shown.rs` does not match the state. Every changed file is inside `touches`. In `Snapshot::apply` the match stays exhaustive with explicit rows for `Held` and `Released`, with no wildcard.

## Release restores state and fix round

`Hold { from, round, reason, next }` is written by the hold and read by the release (`flow.rs`, `(Held, Released)` arm), which returns `(hold.from, hold.round, None)`.

## What I tried to break

- **Hold then release across every state and round 0 to 4**, from a scratch crate outside the repository depending on `minifactory-model` by path, including a JSON round trip of the held snapshot: the four holdable states give back a snapshot equal to the original (state, round, no hold), the other four refuse the hold. No failure.
- **Plausible misuse of a hand-edited ref**: a held snapshot with no hold refuses the release (as the report says). A hold with `from = Held` releases to `Held` with no hold, and cannot be released again. Not blocking: the input is hand-edited, and `validate` for it is outside `touches` (note below).
- **A held mission reaching `run`, `orchestrate` or `merge`**: refused for the four roles, stops before a session, and `merge` requires `Done`. No failure.

## Process checks

- **New tests against the code before the change**, in worktrees with their own build directories. At `dc2e091`, 9 of the 10 new `flow::` tests fail, as the report says (`a_snapshot_written_before_holds...` among them; one release test passes against the stub, since it refuses every release, and guards it). At `5b5e9bf`, all 10 `held::` tests fail (the commands do not exist).
- **Each tests commit compiles alone**: `dc2e091` and `5b5e9bf` ran their tests; `90a6e11` passes `cargo check --workspace --all-targets`.
- **Tests before code**: `dc2e091` before `90a6e11`, `5b5e9bf` before `6d989fb`. `d50161b` moves an import only.
- **No dependency added**: no `Cargo.toml` or `Cargo.lock` in the diff.
- **Existing tests**: setup only (`held: None`, `Held` in state lists, one arm in the clean test's matches). No assertion weakened.
- **Bypass of the rules** (full lane step 4): `Board::declare`, the `Snapshot::apply` fold and the CLI all enforce the same refusals; `hold` and `release` call `require_human`.

## Notebook candidates

```markdown
+++
id = "NB-0126"
status = "open"
source = "MIS-0034 review 1, note 1"
file = "crates/minifactory-model/src/progress.rs"
commit = "97aa614"
kind = "defect"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`MissionSnapshot::validate` does not check that a snapshot is `held` exactly when it has a hold. A hand-edited ref with `held: None` in state `held` cannot be released, and one with `hold.from = Held` releases to `held` with no hold and is stuck. Scratch crate: `apply(Released)` returned `Ok((Held, false))`. Produced by editing a ref by hand; outside `touches` (`progress.rs`).

A later mission adds a `SnapshotIssue` for both cases and calls it from `validate`. Small.
```

```markdown
+++
id = "NB-0127"
status = "open"
source = "MIS-0034 review 1, note 2"
file = "crates/minifactory-model/src/lib.rs"
commit = "97aa614"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`flow::Hold` is not re-exported with the other flow types, so callers write `minifactory_model::flow::Hold`. `tests/cli/roles.rs` also does not list `mission hold` and `mission release` among the human gates (covered in `held.rs`). Both are the coder's candidates and are cheap.

A later mission adds the re-export and the two lines to the roles test.
```

## Notebook upkeep

Open notes on files this mission touched were scanned by path. None is fixed or made obsolete by this mission's commits. NB-0007 (snapshots read from storage carry invariants) stays open; NB-0126 is one more case of it.
