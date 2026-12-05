+++
id = "MIS-0249"
title = "Self-hosting: the factory's Settings events travel in the export manifest and are checked by the import's final comparison"
status = "ready"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0104", "DEC-0109", "DEC-0074"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/missions/MIS-0159-export-and-import/report.md",
  "work/missions/MIS-0180-factory-settings-record-and-command/report.md",
  "crates/minifactory-server/src/project.rs",
]
touches = [
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/project.rs",
  "crates/minifactory-cli/src/project/**",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0159 exports a project and imports that export into an empty project, but the factory's Settings (the `settings_events` table that MIS-0180 added while MIS-0159 was in review) are left out, so a project's models, gate policies and budget do not travel. After this mission the export carries every Settings event in order, with its actor and time, the manifest lists their count, and the import writes them into the new project and compares the folded Settings record with the exported one in its final check, before the project opens.

## Scope

**Out of scope.**
- Any new Settings key or gate: MIS-0180 and later.
- The `minifactory settings` command: MIS-0239.

**Accepted risks.**
- Settings events keep their original actors, as the other imported events do, and are accepted only with the owner token while the project is `importing` (MIS-0159).

**Review focus.**
- An import whose Settings record differs from the export's and still opens: milestone 1.
- An export of a project with no Settings event that fails or invents one: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Settings in the export and the import.** The export stream gains the Settings events after the entity events, and the manifest their count; the import writes them through the same imported-event path with their sequence, actor and time, and its final comparison folds both sides with `fold_settings` and refuses to open the project when they differ. An export written before this mission, with no Settings count, is accepted as a project with no Settings.

## Checklist

- [ ] A project with three Settings changes (a role model, a gate policy, the budget) exports and imports into an empty project of another server, and `settings` on both returns the same record and the same events, shown by a server test.
- [ ] A project with no Settings event exports a manifest with a count of 0 and imports with the default record, shown by a server test.
- [ ] An export with its Settings events altered after writing (one value changed) is refused by the import's final comparison, the project stays `importing`, and nothing opens, shown by a server test.
- [ ] An export written by MIS-0159, with no Settings count, still imports, shown by a test on a recorded export.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the reports of MIS-0159 (the "Not covered" line is this slice) and MIS-0180 first.
- Existing code to reuse: `export_state`, `export_events` and the `import` table of MIS-0159; `fold_settings` and `settings_events` of MIS-0180. Add no new table.
- Needs MIS-0159 and MIS-0180 merged. The schema version moves only if the table changes; it does not here.
