# MIS-0020 review

Reviewed head: `ce20524` on `claude/mis-0020-session-entity` (pull request #39, base `claude/charming-keller-nq6s5p`). The standard is `mission.md` at that head, `touches` as widened at `04f6810`. Lane `full`.

Review started 2026-11-25 18:03 UTC, finished 18:10 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands. Its "Commands" table names `c9e6a49`; the only commit after it (`ce20524`) touches the mission folder alone, and the results below are at `ce20524`.

## Commands

At `ce20524`, in a worktree with its own build directory:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: model 211, store 0 unit and 140 integration, CLI 72 unit and 194 end-to-end, doc tests 0, 1 and 2; 0 failed |
| Store `sync:: sessions::` and CLI `sync:: race:: sessions::`, 5 runs in a row | 5 × (14 store, 26 CLI) passed; runs took 21, 12, 11, 12 and 12 s (store part 0.7 to 0.9 s, CLI part 10.6 to 11.0 s) |

My store filter counts 14 tests where the report counts 17; the report's filter is not given. Both pass.

## Checklist

M is `crates/minifactory-model/src/session/tests.rs`, S is `crates/minifactory-store/tests/store/sessions.rs`, E is `crates/minifactory-cli/tests/cli/sessions.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Model accepts started, heartbeat, ended, lost in order; refuses heartbeat or end after an end, an earlier heartbeat, a non-agent role; tests fail before | M `heartbeats_move_the_last_heartbeat`, `ended_is_accepted_each_way`, `lost_is_accepted`, `a_heartbeat_after_an_end_is_refused`, `an_end_after_an_end_is_refused`, `a_heartbeat_earlier_than_the_last_is_refused`, `an_end_before_the_last_heartbeat_is_refused`, `a_human_cannot_start_a_session`, `a_stored_session_that_no_start_makes_is_invalid`. Run by me at `6ff90b5`: 14 of 19 fail, as the report says | yes |
| State `running` at 3i−1, `stale` at 3i and after, `ended`/`lost` once ended | M `the_state_is_running_until_three_intervals_without_a_heartbeat` (asserts last, 3i−1, 3i, 3i+1, 300i), `the_state_follows_the_interval_of_the_session` (179/180 at 60), `an_ended_or_lost_session_keeps_its_state_whatever_the_time` | yes |
| Store creates, reads, replays, lists, syncs; snapshot = replay; refused event writes nothing | S `allocate_create_heartbeat_end`, `a_creation_is_a_start`, `a_refused_session_event_writes_nothing` (refs compared), `sessions_are_listed_with_their_strays`, `a_session_reaches_a_second_clone_through_sync`, `a_session_lives_at_its_ref_and_its_counter` | yes |
| `list sessions`, `--where state=…`, `show`, `log`, `board` with computed state, text and JSON, write nothing | E `list_shows_each_session_with_its_state`, `where_state_keeps_the_sessions_in_that_state`, `show_gives_each_session_its_state`, `log_gives_the_events_of_a_session`, `board_lists_the_sessions_of_its_mission`, `a_board_without_sessions_says_so`, `reading_sessions_writes_nothing`. Run by me at `e8f1b27`: 6 of 7 fail; `log_…` passes because milestone 2 gave `log` its arm | yes |
| Preserved behaviour: existing tests pass, assertions unchanged | full suite passes; the only existing test changed is `tests/store/group.rs`, which gains `EntityId::Session(_)` inside its `unreachable!()` arm (setup only, inside the widened touches); `tests/*/main.rs` gain `mod sessions;` | yes |
| fmt, clippy, tests, code rules; sync and race tests 5 times | commands above. The added non-test code has no `unwrap(`, `expect(`, `panic!`, `let _ =`, `_ =>` or `#[allow]`; every new match on `EntityKind`/`EntityId` names `Session` explicitly. No dependency added | yes |
| Report maps each line to its proof | `report.md`, "Checklist, line by line" and "Commands" | yes |

## What I tried to break

From a scratch crate outside the repository, depending on the crates by path, with real git repositories, threads and clones:

- **Orders the model must refuse, through the store.** An end at 999 after a start at 1000: refused (`SessionBackwards`), refs unchanged. After `Lost`: a heartbeat, an end and a second `Lost` all refused (`SessionOver`), refs unchanged. Held.
- **Hand-built creations (plausible misuse of the public API).** A `Session` built field by field with a human role, or with interval 0, appended as `Created`: both refused by `validate`, refs unchanged. A definition carrying `last_heartbeat` 5000 and an end: stored as started, `last_heartbeat` 1000 and no end. A creation with an unallocated id: refused. Held.
- **Concurrency.** Two threads, each with its own `Store`, append a heartbeat from the same head: one succeeds, one is refused, `verify` finds no mismatch. Four threads allocate at once: SES-0006 to SES-0009, distinct. Held.
- **Two clones.** Each allocates SES-0001 offline and syncs: the first pushes, the second's push is refused on the counter, as `two_clones_allocating_the_same_number_cannot_both_push_it` asserts for every kind. Same behaviour as the other kinds.
- **The stale boundary through the binary.** Interval 100: a session whose last heartbeat is exactly 300 s old lists `stale`, one 290 s old `running`; `--where state=stale` and `=running` split them. `--where state=Running` is refused with the expected states. Held.
- **Existing kinds with sessions present.** `list missions`, `log` (no argument) and `search` (no `--type`) run normally with three session refs in the store; `show SES-0042` (absent) fails with one line. All reads left `refs/minifactory` unchanged. Held.
- **A host with a newline** (`"evil\nSES-9999  running  forged"`, written through the store): `list sessions` and `show` print it raw, so the text output gains a forged line. No command of this mission writes a host; `run` will (MIS-0021). Note 1, not a block: crafted input today, no line of this mission covers it.

## Process checks

- Tests before code for each milestone: `6ff90b5` → `25e7233`, `da145e2` → `4de4484`, `e8f1b27` → `c9fc8ee`. Code commits touch no test file, except `c9e6a49`, which is the widened `group.rs` arm.
- Every touched file is inside `touches` (after `04f6810`) or in the mission folder.
- Tests commits compiling alone: `6ff90b5` compiles for the model only (the store and CLI lose exhaustiveness from it until `4de4484`, as the mission splits the arms into milestone 2); `da145e2` does not compile (3 × E0004 in the store library), so milestone 2's tests can only be shown red by not compiling; `e8f1b27` compiles and runs red. The workspace's `--all-targets` build also failed between `4de4484` and `c9e6a49` on `group.rs`. Note 2.
- No assertion weakened. No dependency added.

## Notebook candidates

```markdown
+++
id = "NB-0078"
status = "open"
source = "MIS-0020 review 1, note 1"
file = "crates/minifactory-cli/src/shown.rs"
commit = "ce20524"
kind = "risk"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

A session's `host` is free text printed raw by `session_detail` in `list sessions`, `show` and `board`. A host holding a newline adds a line of the writer's choosing to the text output: a session created through the store with host `"evil\nSES-9999  running  forged"` made `list sessions` print a `SES-9999  running` line that is no session. No command writes a host in MIS-0020; `run` will in MIS-0021, from its machine or configuration. Not blocking: crafted today, outside every line of this mission.

MIS-0021 should refuse control characters in `host` at `Session::start`, or the CLI should escape it; a few lines either way.
```

```markdown
+++
id = "NB-0079"
status = "open"
source = "MIS-0020 review 1, note 2"
file = "crates/minifactory-store/tests/store/sessions.rs"
commit = "da145e2"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A mission that adds an `EntityKind` variant in its model milestone and gives the arms to a later milestone leaves the store and the CLI without compiling between the two, so the later milestone's tests commit cannot be run red: `da145e2` fails with three E0004 in the store library. The same mission also missed one exhaustive match in an existing test (`tests/store/group.rs`), found by the coder and fixed by widening touches at `04f6810`.

The author of a mission adding a kind should put the variant and every arm in one milestone, and list the test files that match `EntityKind`/`EntityId` exhaustively in touches (today `tests/store/group.rs`). A line in the write-mission skill.
```

```markdown
+++
id = "NB-0080"
status = "open"
source = "MIS-0020 review 1, note 3"
file = "crates/minifactory-model/src/session.rs"
commit = "ce20524"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The model accepts `Lost` at any time, even while the session is `running` by the recorder's clock, and puts no upper bound on `interval_seconds` (with interval `u64::MAX`, a session is `running` at any time). Both are for `run` to set in MIS-0021: the coder's report raises the first; the second only matters if the interval comes from a configuration a person edits.

MIS-0021 decides whether `Lost` requires a stale session at its time, and whether the interval has a ceiling; each is a refusal and a test in `session.rs`.
```

## Notebook upkeep

The open notes on files this mission touched (`id.rs`, `flow.rs`, `progress.rs`, `stored.rs`, `read.rs`, `transport.rs`, `layout.rs`, the CLI's `read.rs`, `search.rs`, `shown.rs`, `cli.rs`) are NB-0004, NB-0006, NB-0007, NB-0014, NB-0019, NB-0021, NB-0033, NB-0012, NB-0015, NB-0016, NB-0023, NB-0024, NB-0026, NB-0027, NB-0040, NB-0042, NB-0030, NB-0031 and NB-0039. This mission only adds arms and a kind; it fixes none and makes none obsolete. NB-0046 (catch-all bindings on `StoreError`) is unchanged: the mission added no `StoreError` variant.
