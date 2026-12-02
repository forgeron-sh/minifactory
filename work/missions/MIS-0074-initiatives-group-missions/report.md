Blocked: adding the `Initiative` kind needs changes in four files outside the mission's touches. Question: may MIS-0074 add these files to its touches, or should a mission split them off?

No code was written. Adding the `EntityKind::Initiative` variant, with `EntityId::Initiative`, would break the workspace build as soon as it lands, so a partial change would leave the repository red. The mission says to stop and report when an exhaustive match sits outside the touches (Notes for the coder, "The new enum variant"). The search covered the whole workspace, tests included.

Files outside the touches that need a change:

- `crates/minifactory-model/src/progress.rs`: `Refusal` and `SnapshotIssue` hold one set of variants for each record kind (see the `Question*` variants). The `Snapshot` impl of an initiative needs its own refusals (a mission added twice, a mission removed that is not in the set) and its own snapshot issue. Without them the events cannot be refused as DEC-0047 requires.
- `crates/minifactory-store/src/stored.rs`: every stored kind has an `impl Sealed` and an `impl Stored`. The store cannot keep an initiative as a ref without them.
- `crates/minifactory-store/src/read.rs` (line 148 and the line after it): a chain of `read::<Kind>(state, EntityId::Kind)` looks an id up across kinds. `show INI-0001` and `log INI-0001` go through it.
- `crates/minifactory-cli/src/sync.rs` (line 140) and `crates/minifactory-cli/src/logs.rs` (line 238): exhaustive matches on `EntityId` that need an arm.

Exhaustive matches that are inside the touches and are ready to take an arm: `model/src/id.rs`, `model/src/flow.rs` (`state_names`), `store/src/layout.rs`, `store/src/transport.rs` (lines 572 to 579 and 615), `cli/src/cli.rs` (`Kind`), `cli/src/read.rs`, `cli/src/search.rs`, `cli/src/shown.rs`.

Other places mention question ids (`ui.rs`, the view, `orchestrate`, `run`) but none matches on the record kind. I found no arm needed there.

Not done: all four milestones. Nothing depends on a decision of the mission; only the file list is short.

Suggested fix: add the five files above to the touches of MIS-0074, then rerun the coder. No decision looks wrong, and DEC-0047 already says that every exhaustive match on the kind gains an arm.

Not run: the unprivileged test run (`setpriv`), since no test was added.
