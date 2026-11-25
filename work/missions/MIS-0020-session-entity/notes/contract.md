# MIS-0020 contract

Started 2026-11-25T17:31Z.

## Milestone 1: the session in the model

| Requirement | Variants | Test (crates/minifactory-model/src/...) |
| --- | --- | --- |
| `EntityKind` gains `Session`, prefix `SES`, name `session` | prefix, name, in `ALL`, `EntityId` parses `SES-` | `session/tests.rs::the_session_kind_has_its_prefix_and_name` |
| `SessionId` follows the numbered identifiers | canonical parse, refuses non-canonical, `next` | `session/tests.rs::session_ids_parse_like_the_others` |
| Snapshot fields id, mission, role, host, started_at, interval_seconds, last_heartbeat, end | JSON round trip | `session/tests.rs::a_session_round_trips_through_json` |
| end: none, exited with a code, timed out, interrupted, lost | each of the four ends, and none | `ended_is_accepted_each_way`, `lost_is_accepted` |
| started accepted | each agent role | `a_session_starts_running_for_each_agent_role` |
| an agent role required, `human` refused | human terminal, human via mcp; also a stored snapshot | `a_human_cannot_start_a_session`, `a_stored_session_of_a_human_is_invalid` |
| Heartbeat accepted | later, same second | `heartbeats_move_the_last_heartbeat` |
| heartbeat earlier than the last refused | earlier than last heartbeat | `a_heartbeat_earlier_than_the_last_is_refused` |
| heartbeat after an end refused | after ended, after lost | `a_heartbeat_after_an_end_is_refused` |
| an end after an end refused | ended/ended, ended/lost, lost/ended, lost/lost | `an_end_after_an_end_is_refused` |
| end before a start refused (review focus) | ended or lost earlier than the last heartbeat (so before start too) | `an_end_before_the_last_heartbeat_is_refused`; an event on a missing ref is the store's (milestone 2) |
| state pure function | running at 3i-1, stale at 3i, stale at 3i+1, ended, lost whatever the time; reader's clock behind the heartbeat | `the_state_*` tests |

Rulings:
- `started` is the creation (`Session::start`), not an event: the store's first record is the creation, as for every kind. Cost if wrong: an extra event variant later.
- A heartbeat at the same second as the last is accepted: only "earlier" is refused. Cost: none for `run`, which writes minutes apart.
- An end or loss earlier than the last heartbeat is refused, which covers "an end before a start". Not asked in so many words; it keeps time ordered like heartbeats.
- `interval_seconds` 0 is refused at start and in validation: three intervals of 0 would make every session stale at once.
- A reader clock behind the last heartbeat gives `running` (saturating difference): the skew is the mission's accepted risk.
- `Lost` is accepted whatever the time: `run` (MIS-0021) decides when a session is stale. Notebook candidate.

## Milestone 2: the store

| Requirement | Variants | Test (crates/minifactory-store/tests/store/sessions.rs) |
| --- | --- | --- |
| ref `refs/minifactory/sessions/SES-NNNN`, counter | ref name, counter name, `named` round trip | `a_session_lives_at_its_ref_and_its_counter` |
| allocate, create, heartbeat, end | each | `allocate_create_heartbeat_end` |
| list, read, history, log | each | `allocate_create_heartbeat_end`, `sessions_are_listed_with_their_strays` |
| strays | misnamed under sessions/, another entity in a session's place | `sessions_are_listed_with_their_strays` |
| snapshot equals replay | verify none | `allocate_create_heartbeat_end` |
| a refused event writes nothing | heartbeat after end, earlier heartbeat, human creation | `a_refused_session_event_writes_nothing` |
| sync carries session refs | ref and counter on a second clone | `a_session_reaches_a_second_clone_through_sync` |
| every exhaustive match on `EntityKind` gets a `Session` arm, no catch-all | compile + grep | build, `grep` in report |
| existing kinds unchanged | every existing test | `cargo test --workspace` |

## Milestone 3: the CLI

| Requirement | Variants | Test (crates/minifactory-cli/tests/cli/sessions.rs) |
| --- | --- | --- |
| `list sessions` with computed state | running, stale, ended, lost; text and JSON | `list_shows_each_session_with_its_state` |
| `--where state=<state>` computed at call time | running keeps only running; each other state | `where_state_keeps_the_sessions_in_that_state` |
| `show SES-…` | each of the four, text and JSON | `show_gives_each_session_its_state` |
| `log SES-…` | created, heartbeat, ended, lost; text and JSON | `log_gives_the_events_of_a_session` |
| `board <MIS-ID>` sessions section: role, host, state, times | text and JSON, other mission's session absent | `board_lists_the_sessions_of_its_mission` |
| writes nothing | refs before == after for every command | each test compares refs |

Rulings:
- A session's title in rows is `<role> on <mission>`; its detail is host, start, last heartbeat and end.
- `search` takes `--type sessions` through the shared type argument; a search without `--type` keeps its five kinds. A session has no title or body of its own.
- `now` is the system clock at the call; the CLI tests make heartbeats relative to it with margins of an hour.
