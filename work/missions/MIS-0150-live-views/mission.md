+++
id = "MIS-0150"
title = "View: the bare `minifactory` view and its project list read a server project from the cache and redraw on each delta, with pending actions shown as pending"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0105", "DEC-0030", "DEC-0082"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0105-one-protocol-crate-one-websocket-and-the-sync-engine.md",
  "work/decisions/DEC-0030-the-overview-of-several-projects.md",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/overview/model.rs",
  "crates/minifactory-cli/src/client/sync.rs",
  "crates/minifactory-cli/src/state.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-cli/src/client.rs",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/src/state.rs",
  "crates/minifactory-cli/src/events.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The view reads the store again after a pause to see changes. After this mission, on a server project, the view that `minifactory` alone opens and the project list it shows outside a project (DEC-0110; `view` and `overview` are not commands) read the cache of MIS-0164 (with MIS-0162 and MIS-0163) and redraw when a `delta` changes what the screen shows, with no polling, within 200 ms of the delta's arrival. An action taken in the view (DEC-0028) shows at once, marked pending until its `delta` confirms it, and returns to the previous state with the server's message if refused.

## Scope

**Out of scope.**
- A website: a later client of the protocol (DEC-0105).
- Showing machines and runners: MIS-0152.

**Accepted risks.**
- A view left open without a network shows the cache's last confirmed state with the time of the last delta in its status line. Bounded: it is read-only by nature until the connection returns, except for queued actions shown pending.

**Review focus.**
- A redraw on every delta, including those of groups the screen does not show, costing CPU on a busy project: milestone 1.
- A pending action left shown as pending after a refusal: milestone 2.
- A git-refs project's view changed in any way: milestone 2.

## Milestones

1. **The cache notifies, tests first.** The cache tells its subscribers which entities each applied delta changed; the view's model recomputes only the pages showing one of them.
2. **The view and the overview on the cache, end to end.** On a server project, the view reads the cache, redraws on notification, marks pending actions with a sign and a word the pages' legend explains, and shows the last delta's time in the status line when offline. The overview lists server projects with their state from each project's cache.

## Checklist

- [ ] With a view open on a mission, a milestone step written by another client appears within 200 ms of its delta and no read of the server happens between deltas, shown by a CLI test that counts requests.
- [ ] A delta that changes only entities no open page shows causes no redraw, shown by a unit test of the view's model.
- [ ] An action in the view on a server project shows at once as pending and becomes confirmed after its delta, shown by a view test with a held-back delta.
- [ ] An action the server refuses returns the screen to its previous state and shows the server's message, shown by a view test.
- [ ] With the connection cut, the status line shows the time of the last delta, and it disappears when the connection returns, shown by a view test.
- [ ] The overview lists every project added, each line read from its cache, shown by an overview test.
- [ ] `cargo fmt` and `cargo test -p minifactory-cli` pass; clippy and the workspace run are left to CI; the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0164 (merged, PR 153) first: `client::Sync` is opt-in per process and this view is its first long-lived user. `state.rs` (the store's reads route to the cache when a sync is attached) and `events.rs` (an accessor for the data directory) join the touches for that reason.
- Why `view.rs` and `overview/model.rs`: they hold the read loop that this mission replaces for server projects; the drawing code is reused unchanged.
- The factory prototype is the reference for any new sign (DEC-0082); the pending sign reuses an existing icon if `view/icons.rs` has one for "in progress", and says which in the report.
- Tests made false: none expected, since git-refs projects keep their read loop. Searches run: `git grep -n "fn poll\|refresh" crates/minifactory-cli/src/view*` to find the read loop; list the hits in the report.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
