+++
id = "MIS-0237"
title = "Deliveries: the DEC-0048 initiative is removed from the CLI and the model, the strategic initiative takes the name `Initiative` and the id `INI`, and the drive and note scope `initiative` becomes `delivery`"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0063", "DEC-0109", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0063-initiative-is-strategic-and-delivery-groups-missions.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/missions/MIS-0177-deliveries-and-initiatives-in-the-model/report.md",
  "crates/minifactory-model/src/initiative.rs",
]
touches = [
  "crates/minifactory-model/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/**",
  "crates/minifactory-events/src/cli_source.rs",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0177 added `Delivery` (`DLV`) and `StrategicInitiative` (`SIN`) beside the DEC-0048 `Initiative` (`INI`), because MIS-0147 was rewriting the CLI that used the old type. After this mission, once MIS-0147 is merged in full, the old `Initiative` and its CLI use are gone, `StrategicInitiative` is `Initiative` with the id `INI`, and the `initiative` scope of drives and notes is `delivery` (DEC-0063). One name and one prefix remain for each concept.

## Scope

**Out of scope.**
- The `minifactory delivery` and `minifactory initiative` commands and the steward's draft deliveries: MIS-0238.
- Any data migration: DEC-0109 removes it, so ids of the old kind are not rewritten.

**Accepted risks.**
- A project created before this mission and holding old `INI` records refuses to open with the schema message of DEC-0109. Accepted: no project is kept before release 1.

**Review focus.**
- A `SIN` or old `INI` id surviving in a schema, a test fixture or a view string: milestone 1.
- The scope rename missing in one of the places that match on it (drives, notes, rules): milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The rename.** Remove the old `Initiative` type, its life cycle and its CLI paths; rename `StrategicInitiative` to `Initiative`, `SIN` to `INI`, in the model, the protocol, the server's tables and events, the schemas and every test; the server refuses to open a project of the older schema version.
2. **The scope.** The drive and note scope `initiative` becomes `delivery` everywhere it is matched, including rules, the search and the view.

## Checklist

- [ ] `git grep -n "SIN\b\|StrategicInitiative" crates/` hits nothing, shown in the report.
- [ ] No code names the DEC-0048 initiative: `git grep -n "activate_initiative"` hits nothing, and `InitiativeEvent` is now the strategic initiative's event only, shown in the report.
- [ ] A drive created with scope `delivery` round-trips through the server and `drive show`, and the scope `initiative` is refused naming `delivery`, shown by a model test and a CLI test; the server test shows the drive of scope `delivery` created and read back.
- [ ] A rule that selected notes of scope `initiative` selects those of scope `delivery` with the same action, shown by the moved rule test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0177 first: it names what was left provisional.
- Needs MIS-0147 merged in full (all its pull requests): it removes the CLI commands that use the old type.
- Stop if a test asserts behaviour of the old `Initiative` that DEC-0063 does not carry to deliveries; name it in the report.
