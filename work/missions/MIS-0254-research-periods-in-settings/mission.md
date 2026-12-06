+++
id = "MIS-0254"
title = "Settings: the staleness period of each research kind is a key of the Settings record"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0071", "DEC-0074"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0071-research-is-an-entity.md",
  "work/decisions/DEC-0074-factory-settings-gate-policies-and-preferences.md",
  "work/missions/MIS-0206-research-entries-staleness-and-recheck/report.md",
  "work/missions/MIS-0180-factory-settings-record-and-command/report.md",
  "crates/minifactory-model/src/research.rs",
]
touches = [
  "crates/minifactory-model/src/settings.rs",
  "crates/minifactory-model/src/settings/**",
  "crates/minifactory-model/src/research.rs",
  "crates/minifactory-model/src/research/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/src/view/factory.rs",
]
drives = []
+++

## Objective

Research staleness uses `Periods::default()`, a watch being the shortest at 30 days (MIS-0206). After this mission each kind has its own key in the Settings record (`research.period.benchmark`, `survey`, `study`, `watch`, in days, at least 1), the defaults being today's values, and the server and the CLI read staleness with the project's periods. A change takes effect on the next read: staleness is never stored.

## Scope

**Out of scope.**
- The commands to change them: `minifactory settings set` already does (MIS-0239).
- Reading what changed in the code: MIS-0255.

**Accepted risks.**
- A period lowered below an entry's age makes it stale at once, which is the intent.

**Review focus.**
- A period of 0 or a key for an unknown kind accepted: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The keys, tests first.** The four keys with their defaults and bounds in the Settings record, a `Periods` built from the record, and the server's staleness reads (list, show, the sweep or the page) taking the project's periods.

## Checklist

- [ ] With no Settings record the four periods are the defaults of `Periods::default()`, shown by a model test.
- [ ] `settings set research.period.watch 7` makes a watch checked 10 days ago stale and one checked 5 days ago current, shown by a server test with a controlled clock.
- [ ] A period of 0 and a key `research.period.poem` are refused naming the allowed keys and the bound, shown by model tests.
- [ ] `settings set research.period.watch 7` by an agent role is refused, shown by a server test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0206 and MIS-0180 merged. Read the reports of both first.
