# MIS-0237 report

The DEC-0048 initiative is gone. `StrategicInitiative` is `Initiative` with the id `INI`, the old group of missions is the delivery (`DLV`) everywhere, and the drive, note, rule and question scope `initiative` is `delivery`. A project created before this keeps old `INI` records that now read as another kind; DEC-0109 accepts that, nothing is migrated.

## What changed

Model: `initiative.rs` and its tests of the old type are removed, `strategic_initiative.rs` is renamed to `initiative.rs` with `Initiative`, `InitiativeId`, `InitiativeStatus` and `InitiativeEvent`, and `EntityKind::StrategicInitiative` and its schema are `Initiative`. `Scope::Delivery`, `NoteScope::Delivery`, `ScopeKind::Delivery`, `BoundState::Delivery`, `Drive::for_delivery`, and the `delivery` field of a drive, a mission, a question and a session place replace the old names. The drive scope parser now says what it expects, so `initiative` is refused naming `delivery`.

Server and protocol: the `activate` command now moves a delivery (`DeliveryEvent::Activated`), so a draft delivery is refused: a delivery starts once planned.

CLI: the `initiative` command and its module are removed (MIS-0238 adds `delivery` and `initiative`). `list initiatives` is `list deliveries`. The view keeps its pages on deliveries and loses the acts that called the removed commands. A delivery no longer gathers notes (DEC-0063), so the Gathers tab is gone, and no delivery waits on the human, since no command moves one yet.

## Differences from the mission text

- The touches were widened to the crates, since the rename reaches every file that names a scope. Stated in `mission.md`.
- `InitiativeEvent` is the strategic initiative's event, so the checklist line about it could not hold as written; `activate_initiative` is the line that holds.
- `minifactory-cli/instructions/steward.md` no longer names `minifactory initiative new` and `initiative activate`, which do not exist; the steward's new command is MIS-0238's. Its text version was not bumped.

## Checklist

- No `StrategicInitiative`, `SIN` or `activate_initiative` left: `git grep -nE "StrategicInitiative|\bSIN\b|activate_initiative" crates` hits nothing.
- A drive of scope `delivery` round trips through the server: `deliveries::a_drive_of_scope_delivery_is_created_and_reads_back_with_its_delivery`; through `drive show`: `drive::` tests on `--scope delivery` (the renamed `drive_create_*` tests). The scope `initiative` is refused naming `delivery`: `drive::tests::the_scope_initiative_is_refused_naming_delivery` and `drive_create_refuses_the_scope_initiative_and_names_delivery`.
- A rule selecting notes of scope delivery: the moved test in `rule/tests.rs`.
- `cargo fmt` done. Tests: `cargo test -p minifactory-model` 885, `-p minifactory-cli --test cli` 537, `--bin minifactory` 636 (the `events` view test needs the `duckdb` binary, absent here), `--test client|cache|sync|report|debrief`, the server's non-warehouse tests, all pass. Clippy and the full suite are left to CI.

## Tests removed

The check reports renamed tests as removed. Renamed by the scope change: every test whose name held `initiative` for the old kind now says `delivery`. Removed with what they tested: all of `tests/cli/initiatives.rs` and `model/src/initiative/tests.rs` of the old type (the commands and the gathering of notes); the view tests of the activate, finish and abandon acts and of the draft initiative as a row of Needs you; the status tests of a draft initiative waiting; the Gathers tab tests; the test of an Inbox row of an unlisted kind (the draft initiative was the only one).

## Dependencies

None added.
