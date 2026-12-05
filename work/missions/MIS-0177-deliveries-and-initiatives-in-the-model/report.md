# MIS-0177 report

The model, the protocol and the server now hold two new kinds beside the old initiative: `Delivery` (`DLV`) and `StrategicInitiative`. Its id is provisionally `SIN`, because `INI` still names the DEC-0048 initiative that the CLI uses. MIS-0147 PR 2 rewrites the CLI, so renaming the old type now would conflict with it. The renaming is a follow-up slice, listed in `work/plan.md`.

A delivery has `origin` (human or steward), an optional strategic initiative, the plan decision that authorized `draft → planned`, and the life cycle `draft → planned → active → review → done`, with `abandoned` from any state before the end. A strategic initiative has why, a measure line, a whole-number target, a period, a history of readings whose last is `current`, and the life cycle `draft → planned → active → review → achieved`, with `dropped` from any state before the end. `Measured` records a reading, only while the initiative is active, and it is the one event an agent role may write. Every other move is the human's (DEC-0010), held in `Stored::refused_for` so every writer passes it, the server's judge included.

A steward creates a draft delivery but no strategic initiative (DEC-0063). `origin` is a proposed field the writer gives, and the commands of MIS-0178 set it to `steward` for the steward. Readings are not checked to be in time order.

Dropped by DEC-0109: the migration with its alias, `activate_initiative` and the role checks of DEC-0051 for these kinds. Out of scope here: the commands and steward (MIS-0178), the pages (MIS-0179), the drive and note scope rename.

Outside the touches, kept to the strict minimum so everything compiles: one-line match arms in `minifactory-store` (`layout.rs`, `transport.rs`), in `minifactory-cli` (`Shown` for the two types and arms in `read.rs`, `search.rs`, `shown.rs`, `note.rs`, `logs.rs`, `review.rs`, `view/ticket.rs`), in `minifactory-events/src/cli_source.rs`, and two event schemas in `minifactory-model/schemas/`. They go with the git store and the old CLI.

## Checklist

- Each move refused to each agent role, for both entities: `delivery::tests::each_move_is_refused_to_each_agent_role`, `strategic_initiative::tests::each_move_is_refused_to_each_agent_role_but_a_reading_is_not`, and on the server one test per role, `the_author_is_refused_every_move` to `the_steward_is_refused_every_move`, each trying the five moves of both kinds and checking the gate's reason. All pass.
- The old `Initiative` is untouched. The follow-up renames `StrategicInitiative` to `Initiative` and `SIN` to `INI`.
- Tests run locally: `minifactory-model` (785), `minifactory-store` (441), the server's `deliveries` and `judge` tests. `minifactory-events` tests fail here only because the `duckdb` binary is missing, with or without this change. Clippy and the CLI tests are left to CI.
