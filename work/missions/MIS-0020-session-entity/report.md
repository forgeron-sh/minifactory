Blocked: "cargo test --workspace passes" cannot hold without editing `crates/minifactory-store/tests/store/group.rs`, outside the mission's touches; question: may the coder add `| EntityId::Session(_)` to the `unreachable!()` arm of the exhaustive match at `crates/minifactory-store/tests/store/group.rs:125`?

Started 2026-11-25T17:31Z, finished 2026-11-25T17:46Z (UTC).

## Status

Every milestone is built and committed. The one thing missing is a single arm in an existing store test. Adding `EntityKind::Session` and `EntityId::Session` breaks every exhaustive match on them, as the mission intends. One of those matches is in the store's test `a_group_with_one_conflicting_ref_leaves_all_refs_as_they_were` (`tests/store/group.rs:109-126`). The touches cover the three crates' `src/**` and only `tests/store/sessions.rs` and `tests/store/main.rs` on the store's test side. So at the final commit, the store's test binary does not compile. Every other target builds, passes clippy and passes its tests.

With the one-line change below applied locally and **not committed**, the whole workspace passes (numbers in "Commands"). That change adds one arm and touches no assertion:

```diff
-            EntityId::Fix(_) | EntityId::Decision(_) | EntityId::Drive(_) => unreachable!(),
+            EntityId::Fix(_)
+            | EntityId::Decision(_)
+            | EntityId::Drive(_)
+            | EntityId::Session(_) => unreachable!(),
```

## What was built

**Milestone 1, model.** `EntityKind::Session` (prefix `SES`, name `session`), `SessionId`, `EntityId::Session`. The new module `minifactory_model::session` has:
- `Session`, with `id`, `mission`, `role`, `host`, `started_at`, `interval_seconds`, `last_heartbeat` and `end`;
- `SessionEnd`: `Ended { at, how }` or `Lost { at }`;
- `Ending`: `Exited { code }`, `TimedOut` or `Interrupted`;
- `SessionEvent`: `Heartbeat`, `Ended` or `Lost`;
- `SessionState`.

`Session::start` is the "started" step. It refuses a human role and a zero interval. `Snapshot::apply` refuses anything after an end (`Refusal::SessionOver`) and any time earlier than the last heartbeat (`Refusal::SessionBackwards`). `Session::state(now)` is the pure state function. `state_names(Session)` gives `running|stale|ended|lost`.

**Milestone 2, store.** Sessions are stored at `refs/minifactory/sessions/SES-NNNN` with the counter `counters/sessions`. `Stored for Session` creates a session as it starts, whatever its definition says of heartbeats or an end. Session arms were added to:
- the snapshot identity of `read`;
- sync's tamper check and its counter check;
- `mission_of`, which returns `None`: a session is no part of a board.

All the CLI's exhaustive matches also got their arm.

**Milestone 3, CLI.** `list sessions` (`cli::Kind::Sessions`) supports `--where state=…`; the state is computed with the system clock at the call (`Shown for Session`). `show SES-…` adds a `session:` line, and `list` adds a detail with host, start, last heartbeat and end (`shown::session_detail`). `log SES-…` names `created`, `heartbeat`, `ended` and `lost`. `board <MIS-ID>` ends with a `sessions` section, or `sessions: none`, and its JSON has a `sessions` array.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Model accepts started, heartbeat, ended, lost in order; refuses heartbeat or end after an end, earlier heartbeat, non-agent role | `minifactory-model/src/session/tests.rs`: `a_session_starts_running_for_each_agent_role`, `heartbeats_move_the_last_heartbeat`, `ended_is_accepted_each_way`, `lost_is_accepted`, `a_heartbeat_after_an_end_is_refused`, `an_end_after_an_end_is_refused`, `a_heartbeat_earlier_than_the_last_is_refused`, `an_end_before_the_last_heartbeat_is_refused`, `a_human_cannot_start_a_session`, `a_session_needs_an_interval`, `a_stored_session_that_no_start_makes_is_invalid` | 4 agent roles; exited 0/3/-1, timed out, interrupted; heartbeat after ended and after lost; ended/lost × ended/lost; earlier heartbeat, also before the start; end or loss before the last heartbeat or the start; human terminal and via mcp, at start and in a stored snapshot | All failed on 6ff90b5 except the start for agent roles (the stub already started them); 211/211 pass on c9fc8ee |
| State `running` at 3i−1, `stale` at 3i and after, `ended`/`lost` once ended | `the_state_is_running_until_three_intervals_without_a_heartbeat`, `the_state_follows_the_interval_of_the_session`, `an_ended_or_lost_session_keeps_its_state_whatever_the_time`, `a_reader_clock_behind_the_last_heartbeat_sees_a_running_session` | 3i−1, 3i, 3i+1, 300i at interval 300; 179/180 s at interval 60; ended and lost at 5 times across the boundary; clock behind | Failed on 6ff90b5 (except the clock-behind case, whose stub answer was already right); pass on c9fc8ee |
| Store creates, reads, replays, lists and syncs sessions; snapshot = replay; refused event writes nothing | `minifactory-store/tests/store/sessions.rs`: `a_session_lives_at_its_ref_and_its_counter`, `allocate_create_heartbeat_end`, `a_creation_is_a_start`, `sessions_are_listed_with_their_strays`, `a_refused_session_event_writes_nothing`, `a_session_reaches_a_second_clone_through_sync` | ref and counter names, `named` both ways and across folders; allocate, create, heartbeat, end, read, replay, verify, history, log, list; strays misnamed and other entity (and a session in a drive's place); refused: earlier heartbeat, heartbeat/end/lost after an end, an event with no creation, a human creation; sync of ref and counter | Did not build on da145e2. On 4de4484 + the local arm: 6/6 pass, 5 runs |
| `list sessions`, `--where state=…`, `show`, `log`, `board` show sessions with computed state, text and JSON, write nothing | `minifactory-cli/tests/cli/sessions.rs`: `list_shows_each_session_with_its_state`, `where_state_keeps_the_sessions_in_that_state`, `show_gives_each_session_its_state`, `log_gives_the_events_of_a_session`, `board_lists_the_sessions_of_its_mission`, `a_board_without_sessions_says_so`, `reading_sessions_writes_nothing` | running, stale, ended, lost on one mission plus one session on another mission; each state as a filter, plus an unknown state refused; text and JSON for each command; the board excludes the other mission's session; nine commands compared with `state_of` | 6/7 failed on e8f1b27 (log passed: see notes); 7/7 pass on c9fc8ee |
| Existing tests of the five other kinds pass, assertions unchanged | the whole suite | — | No existing test changed in a commit. One existing test (`group.rs`) does not compile without the arm above: **blocked** |
| fmt, clippy, tests pass; code rules; sync and race tests 5 times | commands below | — | fmt passes. Clippy and tests fail only on the store test binary at c9fc8ee. With the local arm, all pass, and sync/race passed 5 runs in a row |
| Report maps each line to evidence | this table | — | — |

## Commands on the final commit (c9fc8ee)

| Command | As committed | With the local arm in `group.rs` |
| --- | --- | --- |
| `cargo fmt --all --check` | ok | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | error E0004 at `tests/store/group.rs:109` only | ok, no warning |
| `cargo test --workspace` | store test binary does not compile (E0004) | model 211, store 140 + 1 doctest unit + 2 doctests, CLI 194 + 72 unit: all pass |
| store `sync` + `sessions`, CLI `sync` + `race`, five times in a row | — | 12 + 6 + 24 passed on each of the 5 runs |

## Tests run against the code before the change

Each milestone's tests commit is the old-code run:

- **Milestone 1.** On 6ff90b5, 14 of 19 tests fail. The 5 that pass check things the tests commit itself declares: the kind's prefix and name, identifier parsing, state names, starting with an agent role, and a reader whose clock is behind.
- **Milestone 2.** On da145e2, the tests do not compile: the store has no `Session` arms and no `Stored for Session`.
- **Milestone 3.** On e8f1b27, 6 of 7 tests fail. `log_gives_the_events_of_a_session` already passes because milestone 2 gave `log` its arm, and milestone 3 changes nothing in `log`.

At the milestone 1 commits, only `minifactory-model` builds. The mission gives the store's and the CLI's arms to milestone 2.

## Commits that changed tests

No existing test was changed. The only change an existing test needs is the uncommitted `group.rs` arm above. It is setup only, an arm inside `unreachable!()`, and no assertion is touched.

## Decisions where the mission left room

| Ruling | Why | Cost if wrong |
| --- | --- | --- |
| "Started" is the creation (`Session::start`), not an event. A stored creation is normalised: last heartbeat = start, no end | Every kind's first record is its creation. `Decision` normalises the same way | A `Started` event variant later |
| A heartbeat at the same second as the last is accepted | Only "earlier" is refused | None for `run` |
| An end or a loss earlier than the last heartbeat is refused | Covers "an end before a start" and keeps time ordered | A `run` with a clock behind its own last heartbeat cannot record its end |
| Interval 0 is refused | Three intervals of 0 would make every session stale at once | None expected |
| A reader clock behind the heartbeat gives `running` | The mission accepts clock skew | None |
| `Lost` is accepted at any time, not only once stale | MIS-0021 decides when `run` records a loss | The model would not catch a wrong `Lost` |
| A session's title is `<role> on <mission>`. `Shown::title` returns `Cow<str>` | Sessions have no title field. `list`, `show` and `search` need one | A small trait change in `shown.rs` |
| `search` without `--type` keeps its five kinds. `--type sessions` works through the shared type argument | A session has no title or body of its own to search | Sessions are not found by a bare search |
| `board` skips a session it cannot read | `list sessions` reports unreadable ones | A broken session does not show on the board |
| JSON times are Unix seconds, text times are UTC | Same as snapshots and `log` | None |

## Assumptions that turned out false

The touches assume the arms needed for a new `EntityKind` variant are all in `src/**`. One existing test, `crates/minifactory-store/tests/store/group.rs:109-126`, also matches `EntityId` exhaustively.

## Not done, and why

The `Session` arm in `tests/store/group.rs`: the file is outside the touches (the question at the top). Because of it, `cargo test --workspace` and `cargo clippy --workspace --all-targets` fail at the final commit.

## Notebook candidates

- A mission that adds an `EntityKind` variant should list the existing test files with exhaustive matches on `EntityKind` or `EntityId` in its touches. Today that is `crates/minifactory-store/tests/store/group.rs`. Seen at 4de4484.
- `Lost` is accepted whatever the time. MIS-0021 may want the model to refuse a `Lost` on a session that is still `running` at that time (`crates/minifactory-model/src/session.rs`, c9fc8ee).
