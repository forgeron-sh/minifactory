# MIS-0006 report

## What was built

The `minifactory` binary now opens the repository that holds the current directory, records its authority, syncs with it, and shows what the refs hold: `init`, `list`, `show`, `log`, `board`, `inbox` and `sync`. Each prints short text by default and one JSON value with `--json`. A failure prints one line on stderr, `what failed: why; fix: command`, and exits with code 1. With `--json` the same failure is also printed on stdout as one value. Each milestone has a tests commit followed by a code commit. On the final commit, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 146 model tests, 74 store tests, 29 CLI end-to-end tests and 5 CLI unit tests.

**Milestone 1, text on entities.** `Mission`, `Milestone`, `FixItem` and `Decision` gain a `body` field and a `with_body` builder. The field is part of the definition, so it is in the creation record and in every snapshot, and no event touches it. It is a required field of the format: a definition without it does not parse. While writing the store test I found that the store created a decision from `Decision::new(id, title)`, which would have dropped the body. It now keeps the body and still forces `proposed`.

**Milestone 2, the binary and `init`.** The CLI is a thin layer over the store. The store gained `discover` (finds the repository from a directory, as git does), `common_dir`, `remotes`, `authority` and `set_authority`. `set_authority` accepts only a configured remote's name, writes the config only when the value changes, and writes it with `git config --local --end-of-options`. `init` uses `origin` only when that remote exists, and prints one line: where the CLI writes, and which authority it syncs with or that it has none. A name that is not a remote, including a URL, a path or `-x`, is refused. The error lists the remotes that exist, explains that the store names its tracking refs after the remote (NB-0016), and names `git remote add` as the fix. Usage errors from clap are reduced to their first line and exit with 1, while `--help` and `--version` exit with 0.

**Milestone 3, read commands.** The model gains `state_names(kind)`, `parse_state(kind, input)`, `MissionState::ALL`, and `name()` on `MilestoneState` and `FixState`. These are the names the snapshot format writes, and a test checks them against serde. `list` parses `--where state=` through them.

The store gains three functions:
- `log`, which returns each commit of an entity's ref with its record and its commit time;
- `written_at`;
- `fixes_of`, the selection of a mission's fix items that `read_board` already did, which `read_board` now calls.

`list` reports refs the store skips, and entities whose snapshot cannot be read, as strays. It does not fail on them.

`show` prints the title, the state, the body and the links:
- a mission links to its milestones, its fix items, its decided decisions and its drives;
- a milestone or a fix item links to its mission.

A link to an entity that is missing or unreadable is shown as such, and does not stop the show. The JSON also holds the snapshot exactly as the store reads it.

`log <ID>` prints the entity's records oldest first, each with its time, head and event name. `log` with no identifier merges every entity's records by time, with a stable sort, so each entity keeps its own order.

`board` prints the mission, its milestones by position and its fix items grouped by round.

Identifiers are parsed by the model, and `board` parses a `MissionId`, so `board MIL-0001` is refused by the parser.

**Milestone 4, `inbox` and `sync`.** `inbox` lists proposed decisions, draft missions and missions in problem, sorted by the commit time of their latest commit. For these three states that time is when the entity began to wait, since only the human moves them on.

`sync` reads the authority from the config and refuses on one line in two cases:
- no authority is configured;
- the configured authority is not a remote name, because someone edited the config by hand (NB-0016).

It lists local junk refs before syncing (NB-0026), then calls the store's new `exchange`. `exchange` is `sync` that keeps the fetch report when the authority refuses the push. The store's `sync` now calls `exchange` and returns the same error as before when the push is refused, so the existing store tests pass unchanged.

The report says what was fetched, what diverged, what was not fetched, what looks tampered with, which boards do not read back, which junk refs a push would carry, and whether the push went through. When a ref diverged, the command still prints its report and then fails on one line. That line names the ref and gives the fix: look at `minifactory log <ID>`, or take the authority's head with `git update-ref` (NB-0027). A board that does not read back is described as a state to sync again on, not as tampering, since a creation still being written by another clone reads the same way (NB-0024). A stale `minifactory.lock` fails the sync with the path of the file to remove (NB-0025).

**Milestone 5, the actor.** `Actor` is `Human` or `Agent(Role)`. `Actor::from_marker` gives `Agent` only for a value of `MINIFACTORY_ROLE` that the model's `Role` parses to a non-human role: `author`, `coder`, `reviewer` or `fixer`. Anything else, unset included, is the human. `require_human(actor, command)` returns a `Failure` for an agent. The failure is on one line, names the command and `agent:<role>`, cites DEC-0010, and gives the fix. No command calls it, so it is behind `#[expect(dead_code)]` outside tests, with a reason.

## Checklist, line by line

CLI end-to-end tests are in `crates/minifactory-cli/tests/cli/<file>.rs`. CLI unit tests are in `crates/minifactory-cli/src/actor.rs`. Store tests are in `crates/minifactory-store/tests/store/<file>.rs`. Model tests are in `crates/minifactory-model/src/<module>/tests.rs`.

| Line | Tests |
| --- | --- |
| A body reads back through `read`, `replay`, `history` and `read_board`, and the snapshot equals the replay | Store `bodies.rs`: `a_body_reads_back_through_read_replay_and_history` (mission, milestones and fix item, `verify` finds no mismatch), `a_decisions_body_survives_its_creation_as_proposed`, `a_body_survives_a_read_through_read_board`. Model `entity`: `a_body_written_at_creation_is_kept_by_every_event`, `bodies_round_trip_through_their_format`, `a_definition_without_its_body_does_not_parse` |
| `init` records the authority, is idempotent, prints where it writes; refuses a missing remote naming those that exist; refuses a URL or a path and says why | `init.rs`: `init_records_origin_when_it_exists_and_says_where_it_writes`, `init_is_idempotent` (config bytes unchanged, one value), `init_without_origin_records_no_authority_and_says_so`, `init_records_another_remote_by_name`, `init_refuses_a_remote_that_does_not_exist_and_names_those_that_do`, `init_refuses_a_url_or_a_path_and_says_it_needs_a_remote_name`, `init_prints_one_json_value_with_json`. `sync.rs`: `sync_refuses_an_authority_that_is_not_a_remote_name` |
| Each read command prints the same data as text and as one `--json` value, which parses | `read.rs`: `list_prints_every_type_as_text_and_as_json`, `show_prints_the_snapshot_the_body_and_the_links`, `log_prints_the_events_of_one_entity_oldest_first`, `log_without_an_identifier_prints_every_event_oldest_first`, `board_prints_the_mission_its_milestones_and_its_fix_items_by_round` (each checks that every row of the JSON appears on one line of the text). `inbox.rs`: `inbox_lists_exactly_what_waits_on_a_human_oldest_first` |
| `list`, `show`, `log` and `board` refuse an unknown or malformed identifier on one line, never a panic | `read.rs`: `an_unknown_or_malformed_identifier_is_refused_on_one_line` (malformed, number zero, empty, unknown, wrong type for `board`, and the JSON form), `list_filters_by_state` (unknown type, bad filter). `init.rs`: `outside_a_repository_every_command_fails_on_one_line`, `a_usage_error_is_one_line_and_exit_code_1` |
| `inbox` lists exactly the proposed decisions, draft missions and missions in problem, oldest first | `inbox.rs`: `inbox_lists_exactly_what_waits_on_a_human_oldest_first`. The fixture interleaves types and creation order, and adds an accepted and a rejected decision, missions that are ready, in review and done, and a drive. `an_empty_inbox_says_so` |
| `sync` moves refs between a clone and a bare authority, through the binary, and reports a diverged ref instead of rewriting it | `sync.rs`: `sync_moves_refs_between_a_clone_and_the_authority` (A to the authority to B, then back), `sync_reports_a_diverged_ref_instead_of_rewriting_it` (B's ref and the authority unchanged, text and JSON), `sync_without_an_authority_says_so_and_does_nothing`, `sync_reports_junk_refs_it_would_carry`, `a_mission_whose_creation_is_in_progress_is_not_called_tampered`, `a_stale_lock_is_named_with_the_file_to_remove` |
| `require_human` refuses every agent role and accepts the human | `actor.rs`: `require_human_refuses_every_agent_role_and_names_the_command_and_the_role`, `require_human_accepts_the_human`, `an_agent_role_marker_makes_an_agent_actor`, `anything_else_is_the_human` |
| No read command writes a ref, an object or the working tree | `read.rs`: `no_read_command_writes_anything` (every read command in text and JSON, failures included). `inbox.rs`: `inbox_writes_nothing`. `sync.rs`: `sync_without_an_authority_says_so_and_does_nothing`. The comparison covers every ref and its target, every file under `.git` with its size (the index excepted), the config's content, and `git status` |
| anyhow in the CLI, thiserror in the libraries; no unwrap, panic, unchecked index or `let _ =`; exhaustive matches; clippy passes | Workspace lints and clippy. A grep of the three crates' library and binary sources for `unwrap(`, `expect("`, `panic!`, `unreachable!`, `let _ =`, `#[allow` finds nothing. It finds two `_ =>` arms, both on foreign enums, each with a comment: clap's `ErrorKind`, which is `non_exhaustive`, and `serde_json::Value`. Every `StoreError`, `MissionState`, `DecisionStatus`, `EntityKind`, `EntityId`, `StrayReason` and `Pushed` match lists its variants |
| New dependencies are clap, anyhow and assert_cmd, each with its reason; no copyleft | `crates/minifactory-cli/Cargo.toml`, see below |

## Decisions where the mission left room

- **The configuration goes through the store.** The CLI does not touch git itself. Discovering the repository, listing remotes and reading or writing `minifactory.authority` are store functions, so the CLI depends on neither gix nor the `git` binary. The config is written with the `git` binary, as transport already is.
- **`init` does not add a refspec.** DEC-0006 says a new clone has nothing until `init` sets the refspec. The store's `fetch` passes its own refspec, so nothing needs to be in the config for `sync` to work. A plain `git fetch` still does not bring the refs, which is the store's design since MIS-0003.
- **Exit code of `sync` without an authority.** It is 1. The mission says it "says so and does nothing". I counted that as a refusal, so that a script or an agent never takes it for a sync that ran.
- **A refused push still prints its report.** `sync` prints what moved, then fails on one line. With `--json`, the report holds `pushed: false` and an `error` object. This is the one command whose failure carries data: the fetch did move refs, and naming the diverged ref is the point.
- **The fix for a diverged ref** is `git update-ref <ref> refs/remotes/<authority>/minifactory/...`, after a look at `minifactory log`. It drops the local events. Redoing them on the authority's head is a write, which belongs to MIS-0007.
- **Age in `inbox`** is the commit time of the entity's latest commit. It is when the entity began to wait, because nothing but the human moves a proposed decision, a draft mission or a mission in problem. The store sets that time, to the second. The inbox test waits a second between the entities whose order it checks.
- **Serialization in the CLI.** serde and serde_json were already workspace dependencies and in the lockfile. The CLI uses them for `--json`, and the reasons are in its `Cargo.toml`. tempfile is a dev-dependency of the CLI tests, as in the store.
- **`log` without an identifier** prints every entity's events, sorted by time, with each entity keeping its own order.
- **State names** are those of the snapshot format (`tests_written`, `review_requested`), so `--where` and `--json` use the same words.
- **`Actor` lives in the CLI**, as the mission says the CLI derives it. It uses the model's `Role` parser rather than a list of its own. `Role` still has `human via mcp`, which DEC-0010 removed. That is the model's cleanup to make, not this mission's. The marker parses to a human role, so the actor is the human, as DEC-0010 says.

## Not done, and why

- **Releasing the lock on Ctrl-C (NB-0025, "ideally").** gix-tempfile can remove its lock files on a signal, but only with its `signals` feature, which pulls in `signal-hook`. The mission allows clap, anyhow and assert_cmd as the only new dependencies. The CLI therefore names the file to remove instead.
- **Refusing to push local junk (NB-0026).** `sync` reports every junk ref it would carry, with `git update-ref -d` as the fix, but still pushes. Leaving it out of the push would need a narrower refspec in the store's `push`, and would change what MIS-0003's push promises. The mission asks for a report.
- **"Fetches before it allocates" (NB-0027).** No command of this mission allocates. `sync` names the diverged counter or entity ref. The rule applies to MIS-0007's write commands.
- **`show` of a decision** lists no links. A decision's own fields link to nothing, and finding the missions that list it in `decided` would mean reading every mission.
- NB-0023 is for MIS-0007, as the mission says.

## Commits that changed tests

- The tests commits of milestones 1, 3 and 5 also add stubs: the `body` field with a `with_body` that does not set it, state names that are empty, and an `Actor` that is always the human. They let the tests compile and fail. The code commits replace only the stubs.
- `outside_a_repository_every_command_fails_on_one_line` (milestone 2 tests) also runs `inbox` and `list`. It failed after the milestone 2 code commit and passes from milestone 4 on, as the milestone 2 commit message says.
- No assertion changed after its tests commit.
