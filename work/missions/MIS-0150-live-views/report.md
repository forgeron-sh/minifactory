# MIS-0150 report

## What was built

The view that `minifactory` opens, and the project list outside a project, now follow a server project through the cache of MIS-0164 and redraw when a delta changes what they show. There is no timer left on that path.

`client::Sync` tells what each applied message changed (`Changes`: the entities named, or all after a bootstrap), the server's messages that refused a write, the entities with a write not yet answered, the time of the last applied message, and it can widen its groups (`set_groups`), kept for the next reconnection. A refusal reports the entity of the write it removed, so the screen returns to the confirmed state.

`state::Store::live(sync)` is the store of a long-lived view: `read`, `read_all`, `list`, `head` and `read_board` are answered by the cache, and `append` returns once the write is pending instead of waiting 30 seconds. `Store::synced(data, groups)` starts a sync thread of its own for a repository.

In the loop (`view.rs`), a world that is `live()` is polled in 50 ms slices for `changes()`; a reading happens only for a change `view::live::shows` says a page draws (notes, debts, defects, risks and traps are not drawn), or for a refusal or a key. Pending records get a `◍ pending` pill on their row and a note in the bottom line; with the connection gone the bottom line says `offline, last update <time>` until it returns. A failed reading of a live view keeps the screen and says why. Missions that appear later widen the groups (`live::widen`).

The overview opens each project on its own sync thread (`overview::model::open_live`, `read_with`), redraws when any of them has a change it shows, and opens a project on the store it already follows.

## Choices not in the mission

- Groups are the project and every mission, closed ones included: a mission's milestones are only in its own group, and a finished mission's list needs none, but telling them apart would need a state match for a saving that did not matter here.
- The pending sign reuses `Icon::Running` (no icon for "in progress" exists; `Icon::Draft`, `Ready` and `Held` mean other states). The legend is the bottom line's note.
- `state.rs` and `events.rs` (a one-line accessor of the data directory) joined the touches: the reads of the store had to route to the cache and the cache path needs the data directory.
- The history of an entity (`log`, used for "when was it done" and the queue's validation time), drives and the settings are not in the cache and are still asked of the server, on each reading, not between deltas. Moving them is a later slice.
- Page by page recomputation is not done: every page is drawn from one reading, so the test is by kind of entity for the whole reading.

## Checklist

All in `crates/minifactory-cli/src/view/live_tests.rs` and `crates/minifactory-cli/tests/sync/sync.rs`, against a real server with a TCP proxy that counts requests and holds the WebSocket.

- A step written elsewhere shows within 200 ms, no request between deltas: `a_step_written_by_another_client_shows_within_200_ms_and_nothing_is_requested_between_deltas` (the proxy counted 0 requests in 400 ms idle; the reading came with the delta, 0 ns after the write returned).
- A delta no page shows causes no redraw: `a_delta_that_changes_only_entities_no_page_shows_causes_no_redraw` and `the_loop_of_a_live_world_does_not_poll_and_reads_only_for_a_change_it_shows` (one reading in 10 s of nothing, one for a hidden delta, two for a shown one).
- Pending then confirmed, with the delta held back: `an_action_shows_at_once_as_pending_and_is_confirmed_by_its_delta`.
- Refused action: `an_action_the_server_refuses_is_dropped_and_the_servers_message_is_told` (store and sync) and `a_refused_action_shows_the_servers_message_and_the_pending_sign_goes` (frame).
- Offline status line: `with_the_connection_cut_the_status_line_gives_the_time_of_the_last_delta` and `a_cut_connection_is_a_link_that_remembers_the_last_delta_until_it_returns`.
- Overview from each cache: `the_overview_reads_every_project_from_its_cache`.
- Store reads without requests: `the_store_of_a_live_view_reads_the_cache_and_asks_the_server_for_nothing`.
- Sync notifications: five tests at the end of `tests/sync/sync.rs`.
- Local gates: `cargo fmt` and `cargo test -p minifactory-cli`. Clippy and the workspace run are left to CI.

Searches run: `git grep -n "fn poll\|refresh" crates/minifactory-cli/src/view*` found the read loop in `view.rs` (`event_loop_on`) and `App::refresh`; the first stays for a world that is not live (tests, a project without a data directory), the second is unchanged.

## Fix round

The review found that `set_groups` took the groups lock before the cache lock while a connection takes them the other way round, which could freeze the view when a new mission widens the groups during a reconnection. `set_groups` now takes the cache first. Not changed, on purpose: writes that name no entity (groups, drives) show no pending sign until confirmed, as the cache's replay already says; the redraw filter stays by kind of entity, as written above.
