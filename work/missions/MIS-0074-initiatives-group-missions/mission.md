+++
id = "MIS-0074"
title = "Initiatives: the INI record, its commands, and list and show"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0047", "DEC-0009", "DEC-0034", "DEC-0035", "DEC-0041"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0047-initiatives-group-missions.md",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-store/tests/store/questions.rs",
]
touches = [
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/initiative/**",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/**",
  "crates/minifactory-store/src/layout.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/main.rs",
  "crates/minifactory-store/tests/store/initiatives.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

DEC-0047 adds initiatives: a record that groups missions under one aim, so the human sees how far an aim has come. Today no record groups missions, and the record kinds are MIS, MIL, FIX, DEC, DRV, SES and QST (`minifactory-model/src/id.rs`). After this mission:
- `minifactory initiative new`, `initiative add` and `initiative remove` write initiatives;
- `minifactory list initiatives` and `minifactory show INI-0001` read them, with a state and a progress derived from their missions, in the three forms of DEC-0041.

The view's Initiatives page is a later mission.

## Scope

**Out of scope.**
- The view: MIS-0075 adds the Initiatives page.
- A plan key naming an initiative in `mission new --from`: DEC-0047 leaves it out.
- Deleting or renaming an initiative, and editing its body: DEC-0047 leaves them out.
- Search over initiatives' bodies: `search` gains only the arm its exhaustive match needs; searching their text is not asked.

**Accepted risks.**
- Membership is checked against the initiatives that exist when the command runs, under the store lock (DEC-0034). Two clones adding the same mission to two initiatives, then syncing, can leave it in two initiatives. Accepted: `show` and `list` then list it in both. Sync has no cross-record check for any kind today.

**Review focus.**
- A mission already in another initiative, or added twice: milestone 2.
- The derived state at its edges: no mission, all `Abandoned`, one `Done` and one `Draft`. Milestone 1.
- An agent role other than `author` refused before anything is written: milestone 2.

## Milestones

1. **The record and its state, in the model, tests first.**
   - A new kind `Initiative` with prefix `INI`, its id type, and its record: title, markdown body and creation moment.
   - Its events: created, mission added, mission removed. Applying them gives the set of missions.
   - A pure function gives the derived state (`planned`, `active`, `done`) and the progress `done/total` from the missions' `MissionState`s, as DEC-0047's table says.
   - Every exhaustive match on the kind enum in the model gains its arm.
   - Unit tests:
     - the state for: no mission; only `Draft` and `Ready`; one `Running`; one `Done` and one `Draft`; all `Done`; all `Abandoned`; `Done` and `Abandoned`;
     - the progress counting `Abandoned` in the total;
     - the events in order.
2. **Stored, and the three commands.**
   - The store keeps an initiative as one ref under `refs/minifactory/initiatives/` with its counter. Every exhaustive match on the kind in the store and the CLI gains its arm. Transport syncs the new refs as it does the other kinds.
   - `minifactory initiative new --title T --body B`, `initiative add INI-ID MIS-ID...` and `initiative remove INI-ID MIS-ID` write under the store lock. The ownership check that `decision propose` uses (`actor::owned_by`, exists, reuse) gives them to the `author`, or the human.
   - Refusals, each one line with its cause and nothing written:
     - an unknown INI id;
     - an unknown mission;
     - a mission already in another initiative, naming it;
     - a mission already in this initiative;
     - a mission not in the initiative for `remove`.
   - With several missions given to `add` and one refused, none is added.
   - Store tests: round trip, and refs present after a sync between two clones. CLI tests: each command, each refusal, and the refusal of the `coder`, `reviewer` and `fixer` markers.
3. **list and show.**
   - `minifactory list initiatives` prints one row per initiative: id, state, progress `done/total`, title.
   - `minifactory show INI-ID` prints the title, the state, the progress, the body, and its missions with their states.
   - Both print in the human, plain and JSON forms (DEC-0041), through the output layer as `list` and `show` do for the other kinds. CLI tests on each form.
4. **Guide.** A short paragraph in `docs/getting-started.md`: what an initiative is, the three commands, `list initiatives`.

## Checklist

- [ ] The derived state is `planned` for an initiative with no mission and for one with only `Draft` and `Ready` missions. It is `done` for all `Done`, for all `Abandoned`, and for `Done` and `Abandoned` mixed. It is `active` for one `Done` and one `Draft`, and for one `Running`. Shown by model unit tests.
- [ ] The progress of an initiative with two `Done`, one `Abandoned` and one `Draft` mission is `2/4`, shown by a model unit test.
- [ ] `initiative new` allocates `INI-0001`, then `INI-0002`, each one ref under `refs/minifactory/initiatives/`, shown by a CLI test reading the refs.
- [ ] `initiative add INI-0001 MIS-0001 MIS-0002` adds both. `show INI-0001` lists them with their states, shown by a CLI test.
- [ ] `initiative add INI-0002 MIS-0001` refuses with a line naming INI-0001 when MIS-0001 is in INI-0001, and INI-0002 is unchanged, shown by a CLI test.
- [ ] `initiative add INI-0001 MIS-0003 MIS-0099`, with MIS-0099 unknown, adds neither mission, shown by a CLI test.
- [ ] `initiative add` of a mission already in the same initiative, and `initiative remove` of a mission not in it, each refuse with one line and write nothing, shown by CLI tests.
- [ ] `initiative remove INI-0001 MIS-0002` removes it, and MIS-0002 can then be added to INI-0002, shown by a CLI test.
- [ ] With `MINIFACTORY_ROLE` set to `coder`, `reviewer` and `fixer`, each of the three writing commands is refused before any write. With `author` and with no role, they succeed. Shown by a CLI test over the three markers and the three commands.
- [ ] An initiative created in one clone appears in another after `sync` on both, shown by a store or CLI test with two clones.
- [ ] `list initiatives` and `show INI-ID` print the human, plain and JSON forms. The plain rows start with a stable keyword as DEC-0041 requires. Shown by CLI tests on each form.
- [ ] Existing commands over the other seven kinds print unchanged: their existing tests pass unmodified.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **Context.**
  - `question.rs`, in the model and the CLI, is the newest record kind with events and a CLI command: follow its pattern.
  - `actor.rs` holds `owned_by` (exists, reuse).
  - `tests/store/questions.rs` shows the store tests' shape.
- **Author's choices.**
  - The state is derived and never stored, as DEC-0047 says, so it is computed wherever it is shown, from the missions' snapshots that `show` already reads.
  - The command names and flags follow `decision propose` (`--title`, `--body`).
- **The new enum variant.** Before writing it, search the workspace for every `match` on the kind enum (`EntityKind`), tests included, and add each arm in milestone 1 or 2. The files found when this mission was written are in `touches`. If one is missing, stop and say so in the report rather than editing outside them.
- **Stop condition.** If transport cannot carry a new ref folder without a change to its protocol, stop and say so.
