# MIS-0006 review

Reviewed head: `d858806a3f77e6edf6bcd09c8e8fc0c52b27de69` on `claude/mis-0006-cli-read` (base `d64f7f3`).

## Verdict: valid

No blocking finding. One non-blocking finding: when a counter diverges, the fix that `sync` prints names a command that fails (below).

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | passes |
| `cargo clippy --workspace --all-targets -- -D warnings` | passes |
| `cargo test --workspace` | passes: 146 model, 74 store, 29 CLI end-to-end, 5 CLI unit, plus 3 doc tests; 0 failed |

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| A body reads back through `read`, `replay`, `history` and `read_board`, and the snapshot equals the replay | store `bodies.rs`: `a_body_reads_back_through_read_replay_and_history`, `a_decisions_body_survives_its_creation_as_proposed`, `a_body_survives_a_read_through_read_board`; model `entity/tests.rs`: `a_body_written_at_creation_is_kept_by_every_event`, `bodies_round_trip_through_their_format` | yes |
| `init` records the authority, idempotent, prints where it writes, refuses a missing remote naming those that exist, explains a URL is not a remote name | `init.rs`: `init_records_origin_when_it_exists_and_says_where_it_writes`, `init_is_idempotent`, `init_refuses_a_remote_that_does_not_exist_and_names_those_that_do`, `init_refuses_a_url_or_a_path_and_says_it_needs_a_remote_name`; `sync.rs`: `sync_refuses_an_authority_that_is_not_a_remote_name` | yes |
| Each read command prints the same data as text and as one parsing `--json` value | `read.rs`: `same_data` helper used by `list_prints_every_type_as_text_and_as_json`, `show_prints_the_snapshot_the_body_and_the_links`, `log_prints_the_events_of_one_entity_oldest_first`, `log_without_an_identifier_prints_every_event_oldest_first`, `board_prints_the_mission_its_milestones_and_its_fix_items_by_round`; `inbox.rs`: `inbox_lists_exactly_what_waits_on_a_human_oldest_first` | yes |
| `list`, `show`, `log`, `board` refuse an unknown or malformed identifier on one line, never a panic | `read.rs`: `an_unknown_or_malformed_identifier_is_refused_on_one_line`, `list_filters_by_state`; `assert_one_line_error` checks exit 1, one stderr line and no `panicked` | yes |
| `inbox` lists exactly proposed decisions, draft missions, missions in problem, oldest first | `inbox.rs`: `inbox_lists_exactly_what_waits_on_a_human_oldest_first` (fixture includes accepted and rejected decisions, ready, review and done missions, a drive), `an_empty_inbox_says_so` | yes |
| `sync` moves refs through the compiled binary, and reports a diverged ref instead of rewriting it | `sync.rs`: `sync_moves_refs_between_a_clone_and_the_authority`, `sync_reports_a_diverged_ref_instead_of_rewriting_it` | yes |
| `require_human` refuses every agent role and accepts the human | `actor.rs`: `require_human_refuses_every_agent_role_and_names_the_command_and_the_role`, `require_human_accepts_the_human` | yes |
| No read command writes a ref, an object or the working tree | `read.rs`: `no_read_command_writes_anything`; `inbox.rs`: `inbox_writes_nothing` (`state_of` compares refs, every file under `.git` but the index with its size, the config, `git status`) | yes |
| anyhow in the CLI, thiserror in the libraries, no unwrap/panic/unchecked index/`let _ =`, exhaustive matches, clippy | clippy run above; a grep of the added non-test sources finds none. The two `_ =>` arms are on clap's `ErrorKind` (non-exhaustive) and `serde_json::Value`, both foreign | yes |
| New dependencies clap, anyhow, assert_cmd, each with a reason; no copyleft | `crates/minifactory-cli/Cargo.toml`: each has a reason comment. serde, serde_json and tempfile were already workspace dependencies | yes |

## What I tried to break

Both attempts used a program built outside the repository against `minifactory-store` and `minifactory-model`, and the compiled `minifactory` binary.

1. **No read command writes.** I set up a repository whose entity refs were partly packed (`git pack-refs --all`) and partly loose, then ran every read command from a linked worktree in text and in `--json`, failures included (`show MIS-0099`, `board DEC-0001`). I fingerprinted every file of the main repository, the worktree and the bare authority (path, size and mtime, index excepted) plus every ref. Result: no difference at all. The invariant holds.
2. **Diverged refs are reported, not rewritten.** Two clones each created a mission between syncs, so both `refs/minifactory/counters/missions` and `refs/minifactory/missions/MIS-0001` diverged. `sync` on the second clone listed both as diverged, printed `nothing pushed`, exited 1, and its `--json` held both refs and `pushed: false`. Its `refs/minifactory/` refs and the authority's refs were byte-identical before and after; only the tracking refs under `refs/remotes/origin/minifactory/` moved, as a fetch should. The invariant holds. The fix line is wrong, see the finding.

## Findings

**1. A diverged counter gets a fix that does not run.** `crates/minifactory-cli/src/sync.rs:175`, in `refused`. The fix names `minifactory log <id_of(first)>`, where `id_of` takes the last segment of the first diverged ref. When the first ref is a counter (it sorts before the entity folders), that gives `minifactory log missions`, which the CLI refuses with `invalid entity identifier "missions"`. The `git update-ref` part is correct for the counter, but the remaining diverged entity ref is only named on the next sync. This is exactly the case NB-0027 names: counters diverge when two clones allocate between syncs. `sync_reports_a_diverged_ref_instead_of_rewriting_it` only diverges a decision, so it cannot catch it. **Not blocking**: the checklist line asks for the diverged ref to be reported and left alone, and that holds. Suggested fix: pick the first diverged entity ref for `log`, and for a counter give only the `update-ref`.

## Process

- Each milestone has a tests commit before its code commit. The milestone 2 code commit changes test files, but only through rustfmt line wrapping. No assertion changed after its tests commit, and no existing store or model assertion was weakened: the store's `sync` now delegates to `exchange` and keeps its error, and the existing tests pass unchanged.
- Every touched file is inside the mission's touches (`crates/minifactory-cli/**`, `crates/minifactory-model/**`, `crates/minifactory-store/**`, `Cargo.lock`) plus the report.
- No dependency added without a reason.

## Notebook candidates

- The milestone 2 tests commit was not run through `cargo fmt`; the code commit then reformats test files. Running fmt on the tests commit keeps the code commit free of test changes.
- `Store::authority` reads the merged config, global included, and `set_authority` skips the write when that merged value already matches. A user with `minifactory.authority` set globally gets no local entry from `init`. It still syncs, but the repository does not record its own authority.
- `inbox` ages are to the second. Two entities written in the same second come out in listing order, which is stable but not by age.
- `show` of a decision lists no links back to the missions that decided it (the report says why). A reverse index may be worth a mission once write commands exist.
- `Role` still parses `human via mcp`, which DEC-0010 removed (the coder flags it too).
