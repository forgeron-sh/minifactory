+++
id = "MIS-0085"
title = "Drives: four scopes with their lifetime, writers and cleaning, and an active initiative has its drive"
status = "draft"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0004", "DEC-0010", "DEC-0014", "DEC-0016", "DEC-0020", "DEC-0022", "DEC-0034", "DEC-0041", "DEC-0047", "DEC-0048"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0047-drives-have-four-scopes.md",
  "work/decisions/DEC-0004-drives.md",
  "work/decisions/DEC-0014-cleaning-mission-drives.md",
  "work/decisions/DEC-0020-run-saves-drives-when-writing-stops.md",
  "work/decisions/DEC-0048-an-initiative-groups-missions.md",
  "work/missions/MIS-0083-an-initiative-groups-missions-and-a-human-validates-it/report.md",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-store/src/drive.rs",
]
touches = [
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/tests.rs",
  "crates/minifactory-model/src/drive/content/tests.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/tests/store/caps.rs",
  "crates/minifactory-store/tests/store/clean.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/contents.rs",
  "crates/minifactory-store/tests/store/diffs.rs",
  "crates/minifactory-store/tests/store/drives.rs",
  "crates/minifactory-store/tests/store/initiatives.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/worktree.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/boundary.rs",
  "crates/minifactory-cli/tests/cli/caps.rs",
  "crates/minifactory-cli/tests/cli/clean.rs",
  "crates/minifactory-cli/tests/cli/diff.rs",
  "crates/minifactory-cli/tests/cli/drive.rs",
  "crates/minifactory-cli/tests/cli/forms_commands.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/note_import.rs",
  "crates/minifactory-cli/tests/cli/notebook.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/race.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/tests/cli/search.rs",
  "crates/minifactory-cli/tests/cli/status.rs",
  "crates/minifactory-cli/tests/cli/sync.rs",
  "crates/minifactory-cli/tests/cli/worktree.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

A drive's `scope` is `mission` or `shared` today and its `lifetime` is a free field given to `drive create` (DEC-0004). DEC-0047 replaces them: four scopes, `project`, `initiative`, `mission` and `session`, each with the lifetime and the default writers of its row, and a cleaning rule per scope through DEC-0014's human gate. DEC-0048 gives every active initiative a drive of scope `initiative`, created with it. After this mission `drive create` takes one of the four scopes and no `--lifetime`, a drive stored with scope `shared` reads back as `project`, `drive clean` judges initiative and session drives, `initiative activate` creates the initiative's drive, and `run` lets the author and the reviewer of a mission of that initiative write it. Images in drives are MIS-0086. This mission starts from MIS-0084 once it is valid.

## Scope

**Out of scope.**
- Images (PNG, JPEG, WebP) in a drive: MIS-0086. Here a drive still holds text only, unchanged.
- Who creates a session's drive. DEC-0047 defines the scope but no decision says that `run` creates one per session, or that an agent may create one without the human. Here only the human creates one, with `drive create --scope session`; `run` neither creates nor watches a session drive. The question goes to the human in the report.
- Rules on notes (DEC-0050), the coherence agent, and a drive bound to an agent, a role or an agent configuration (DEC-0047 leaves it undecided).
- Cleaning a drive automatically when its initiative is `done` or `abandoned`, or its mission ends: DEC-0014 keeps cleaning a human gate.
- Changing a drive's scope, its initiative or its session after creation, and rewriting stored refs whose state says `shared`: they read as `project` and are written with `project` only when an event is appended to them.
- A `--scope` filter on `list drives`, and drives in `status` or the view.
- The role instructions and skills naming the new scopes or the initiative's drive: a later mission.
- Notes at a drive's scope: a note links to a drive path (DEC-0046), unchanged.

**Accepted risks.**
- The checks that bind writing to a session (a session drive, and an initiative drive written by a role other than the author) run in the CLI, from `MINIFACTORY_SESSION` or from the session `run` records. A caller of the store's `save_drive` is checked by role only, as a caller of `Writer::append` passes no gate (MIS-0083 review, note 2).
- A stored drive whose `lifetime` disagrees with its scope (written before this mission, or by hand) keeps its stored lifetime: a stored `permanent` is never cleaned, whatever the scope. `validate` does not refuse it.
- "One drive per initiative" is checked under the store lock of one clone (DEC-0034). Two clones can each create one before a `sync`; then `show <INI-ID>` lists both and `worktree` and `run` use the one with the lowest identifier.
- An initiative drive may still be saved by its writers between the moment its initiative is `done` or `abandoned` and the human's clean.

**Review focus.**
- Drives stored before this mission: `shared` with `permanent` and with `mission`, and `mission` with `mission`, read, verify, sync and clean as the table of milestone 2 says (milestones 1 and 2).
- `may_clean` for each scope against each state of what binds it: mission states, initiative statuses, a missing initiative or session (milestones 1 and 2).
- Who may save an initiative drive and a session drive: the human, each agent role, with and without `MINIFACTORY_SESSION`, from a session of a mission of that initiative, of another, and of none (milestones 1 and 3).
- `initiative activate` and its drive in one ref transaction: a refused activation writes no drive and allocates no drive number (milestones 2 and 4).
- `worktree` and `run` for a mission of an initiative with a drive, without one, with a cleaned one, and for a mission of no initiative (milestone 5).

## Milestones

1. **The four scopes in the model, with every caller of `Drive::new`, tests first.** `Scope` becomes `project`, `initiative`, `mission`, `session`; parsing `shared` gives `project`, so a stored drive and `--scope shared` read as `project`, and it always prints `project`. `Lifetime` gains `initiative`; `Scope::lifetime()` gives `permanent`, `initiative`, `mission`, `mission`. `Drive::new(id, name, scope, layout)` loses its lifetime argument and sets `lifetime` from the scope; the stored field keeps its name and place, so stored bytes are unchanged. `Drive` gains `initiative: Option<InitiativeId>` and `session: Option<SessionId>`, serde default and skipped when none (the pattern of `cleaned`, exists). `validate` refuses a drive of scope `initiative` without an initiative, of scope `session` without a session, and any drive naming one its scope does not take, with new `SnapshotIssue` variants (in `progress.rs`). `Drive::for_initiative(id, initiative)`: named after the initiative's identifier, layout `free`, writers `author` and `reviewer`. `Drive::for_session(id, name, session, role)`: layout `free`, writers that role. `Scope::default_writers()`: `reviewer`; `author`, `reviewer`; none; none. `Drive::may_save_from(role, session, initiative)` (the initiative of the session's mission): true for the human; else false outside the writers; on a session drive, true only from its session; on an initiative drive, true for `author`, and for another writer only when `initiative` is the drive's; on a project or mission drive, as `may_save`. `may_clean` gains `bound: BoundState` (`None`, `Initiative(InitiativeStatus)`, `Session(MissionId, MissionState)`: what the store read of the initiative or session the drive names, `None` when it names none or it does not exist) and refuses, in order: a `permanent` lifetime (`Permanent`, unchanged), scope `project` (new `Project`), a cleaned drive (unchanged); then a mission drive as today; an initiative drive whose initiative is missing (new `NoInitiative`) or `draft` or `active` (new `InitiativeOpen`), or that a mission under way owns (`Unfinished`); a session drive whose session is missing (new `NoSession`) or whose session's mission, or a mission that owns it, is not `done` or `abandoned` (`Unfinished`). Unit tests first in `drive/tests.rs`. Every caller of `Drive::new` (13 files, tests included) drops the lifetime, `Scope::Shared` becomes `Scope::Project`; the store passes `BoundState::None` until milestone 2; the CLI's `refusal_text` and `refusal_fix` answer the new refusals; `drive create` loses `--lifetime` (an unknown argument, exit 2) and every test passing it drops it.

2. **The store cleans by scope, reads older drives, and activates an initiative with its drive, tests first.** `clean_locked` reads the `BoundState` of the drive (the initiative's status, or the session and its mission's state) under the lock it already holds, and passes it to `may_clean`; an initiative or session ref that cannot be read stops the clean as an unreadable mission does today. `Store::initiative_drive(InitiativeId) -> Result<Option<DriveId>, StoreError>` returns the drive of scope `initiative` naming it, the lowest identifier when several do, a cleaned one included. `Writer::activate_initiative(id, head, drive, actor)` appends `Activated` at `head` and, when `drive` is given, creates it, in one ref transaction on the pattern of `create_mission_with_drive_held` (exists, follow it): both refs move or neither does; a drive that is not `Drive::for_initiative(drive.id, id)` is refused with `WrongRecord`. Store tests first in `tests/store/clean.rs` (an initiative drive against each of the four statuses and a missing initiative; a session drive against each of the eight mission states and a missing session; a project drive refused, its content ref kept), `tests/store/drives.rs` (refs written with the bytes of before this mission, `shared`/`permanent`, `shared`/`mission` and `mission`/`mission`, read as `project`/`permanent`, `project`/`mission`, `mission`/`mission`; `verify` finds nothing; a second clone's `sync` reports none tampered; the first two are refused by `clean`, the third cleaned once its mission is done) and `tests/store/initiatives.rs` (activation with a drive moves both refs; with a stale head, neither; `initiative_drive` none, one, two).

3. **`drive create`, `save`, `restore` and `clean` know the four scopes, tests first.** `drive create --scope project|initiative|mission|session` (`shared` accepted as `project`) takes `--initiative <INI-ID>` with scope `initiative` and `--session <SES-ID>` with scope `session`, each refused (exit 1, nothing written, no counter moved) when missing for its scope or given for another. With no `--writer`, the writers are `Scope::default_writers()`; `--writer` replaces them, except on a session drive, where it is refused and the writer is the session's role. Scope `initiative` is refused when the initiative does not exist, is not `active`, or already has a drive (named); scope `session` when the session does not exist or has ended. The plain line keeps its shape, `drive <id> created <scope> <lifetime> <layout> <writers> <readers> <name>`; the JSON gains `initiative` and `session` (null when none). An agent's `drive save` and `drive restore` of an initiative or session drive read `MINIFACTORY_SESSION` (as `question::session_of_env`, exists, reads it) and judge with `may_save_from`: a refused save exits 3 on one line naming the drive and its rule, writing nothing; a restore is read-only when the save would be refused. Without the variable, or naming no session, the agent is judged with no session. A project or mission drive does not read the variable. `drive clean` prints the new refusals as `skipped <id> <reason>`, and for one drive exits 1 with the fix `minifactory show <INI-ID>` for `InitiativeOpen`. End-to-end tests first in `tests/cli/drive.rs` and `tests/cli/clean.rs`.

4. **`initiative activate` creates the initiative's drive, and `show` lists it, tests first.** In the attempt of `gate` (exists in `initiative.rs`), `activate` checks the event against the initiative before it allocates, then allocates a drive number and calls `Writer::activate_initiative` with `Drive::for_initiative`; when `initiative_drive` already finds one, it passes none and creates nothing. Its plain output gains `drive <DRV-ID> <INI-ID>` after the initiative's line, its JSON `drive` (the identifier), its human form one note line naming the drive. A refused activation (not `draft`, missing, an agent role) writes nothing and moves neither counter. `done` and `abandon` are unchanged and leave the drive as it is. `show <INI-ID>` lists `link drive <DRV-ID> …` (the `link` of `read.rs`, exists) for each drive of scope `initiative` naming it, after its missions. End-to-end tests first in `tests/cli/initiatives.rs`. Initiatives activated before this mission get a drive only through `drive create --scope initiative` (milestone 3).

5. **`worktree` restores and `run` watches the drive of the mission's initiative, tests first.** `worktree <MIS-ID>` adds `initiative_drive` of the mission's initiative after the mission's own and declared drives, once, through the existing `usable` (a cleaned one is skipped with its line, exists); a mission of no initiative, or of one without a drive, restores what it restores today. `Recorder::watch` in `run.rs` adds the same drive and judges it with `may_save_from(role, its session, the mission's initiative)`: the author and the reviewer get the folder writable, watched and saved as DEC-0020 says; the coder and the fixer get it read-only and unwatched. End-to-end tests first in `tests/cli/worktree.rs` and `tests/cli/run_sessions.rs` (the fake agents there, exist): a reviewer session's file in the initiative drive is saved with the reviewer as saver; a coder session cannot write the folder and nothing is saved.

## Checklist

- [ ] `"shared".parse::<Scope>()` gives `Project`, which prints `project`; `project`, `initiative`, `mission`, `session` round-trip; `Scope::lifetime()` and `Scope::default_writers()` give, for the four scopes, `permanent`/`reviewer`, `initiative`/`author, reviewer`, `mission`/none, `mission`/none. Shown by unit tests in `drive/tests.rs`.
- [ ] `validate` refuses an initiative drive without an initiative, a session drive without a session, and a project or mission drive naming either; `for_initiative` and `for_session` drives validate. Shown by unit tests.
- [ ] `may_save_from` gives true for the human on each of the four scopes; on an initiative drive, true for `author` with no session, for `reviewer` with the drive's initiative, false for `reviewer` with another initiative and with none, false for `coder` and `fixer`; on a session drive, true from its session, false from another session and with none; on a project and a mission drive, the same as `may_save` for each of the five roles. Shown by unit tests.
- [ ] `may_clean` refuses a project drive with each lifetime (`Permanent` for `permanent`, `Project` for `mission`); an initiative drive whose initiative is missing, `draft` or `active`, and accepts it `done` or `abandoned` with no owner under way; a session drive whose session is missing, or whose mission is in each of the six states under way, and accepts it with its mission `done` or `abandoned`; a mission drive exactly as before this mission. Shown by unit tests.
- [ ] A drive ref written with the bytes of before this mission (`shared`/`permanent`, `shared`/`mission`, `mission`/`mission`) reads back as `project`/`permanent`, `project`/`mission`, `mission`/`mission`; `verify` finds nothing; a second clone's `sync` reports none tampered; `clean_drive` refuses the first two and cleans the third once its mission is `done`. Shown by store tests.
- [ ] `clean_drive` on an initiative drive and a session drive gives the refusals of the `may_clean` line through the store, with the content ref kept and nothing appended; accepted, it records `Cleaned` and deletes the content ref. Shown by store tests in `tests/store/clean.rs`.
- [ ] `activate_initiative` with a drive moves the initiative's ref and creates the drive's ref; with a stale head, or a drive that is not `for_initiative`, neither ref moves. `initiative_drive` gives none, the one, and the lowest of two. Shown by store tests in `tests/store/initiatives.rs`.
- [ ] `drive create` by the human with `--scope project` and no `--writer` prints `drive DRV-0001 created project permanent free reviewer everyone <name>`; `--scope shared` prints the same scope; `--scope initiative --initiative <active INI>` gives writers `author,reviewer` and JSON `initiative`; `--scope session --session <running SES>` gives the session's role as writer and JSON `session`; `--lifetime permanent` exits 2. Shown by end-to-end tests in `tests/cli/drive.rs`.
- [ ] `drive create` exits 1, with `state_of` equal before and after, for: scope `initiative` without `--initiative`, naming `INI-0099`, a draft, a done and an abandoned initiative, and an initiative that has a drive (named on the line); scope `session` without `--session`, naming `SES-0099`, and an ended session; `--initiative` with scope `project`; `--session` with scope `mission`; `--writer coder` with scope `session`. Shown by end-to-end tests.
- [ ] `drive save` of an initiative drive exits 0 for the human, for `author` with no `MINIFACTORY_SESSION`, and for `reviewer` with a session of a mission naming that initiative; it exits 3 on one line naming the drive, with nothing written, for `reviewer` with a session of a mission of another initiative, of none, and with no variable, and for `coder`. `drive save` of a session drive exits 0 from its session and exits 3 from another session of the same role and with no variable. `drive restore` gives `read-only` exactly where the save exits 3. Shown by end-to-end tests.
- [ ] `drive clean` with no identifier skips a project drive, an initiative drive of an active initiative and a session drive of a running mission, each with its reason, and cleans an initiative drive of a done initiative and a session drive of a done mission; `drive clean <DRV>` of the active initiative's drive exits 1 naming `minifactory show <INI-ID>`; run by an agent role it exits 3, unchanged. Shown by end-to-end tests in `tests/cli/clean.rs`.
- [ ] `initiative activate` by the human prints the initiative's line, then `drive DRV-000n INI-0001`, and with `--json` holds `drive`; `show DRV-000n --json` holds scope `initiative`, lifetime `initiative`, layout `free`, writers `author` and `reviewer`, and `initiative` `INI-0001`; `show INI-0001` lists `link drive DRV-000n`. Activating an initiative refused by its status, a missing one, and the gate run by each agent role write nothing and move no counter. Shown by end-to-end tests in `tests/cli/initiatives.rs`.
- [ ] An active initiative with no drive (activated before this mission, written in the test by appending `Activated` through the store helpers) gets one from `drive create --scope initiative --initiative <INI-ID>`, and a second such `drive create` exits 1 naming the first drive. Shown by an end-to-end test.
- [ ] `worktree <MIS-ID>` of a mission of an initiative with a drive restores that drive after the mission's own, once; of a mission of an initiative whose drive was cleaned, prints that it was skipped; of a mission of no initiative, prints what it printed before this mission. Shown by end-to-end tests in `tests/cli/worktree.rs`.
- [ ] Under `run`, a reviewer session of a mission of an initiative writes a file in the initiative drive's folder and the drive's last save holds it, saved by `reviewer`; an author session the same; a coder session finds the folder read-only and the drive's head is unchanged after the session. Shown by end-to-end tests in `tests/cli/run_sessions.rs`.
- [ ] Preserved behaviour: a mission drive (`Drive::for_mission`) is created, saved, restored, watched and cleaned as before; every existing test passes with its assertions unchanged, apart from the dropped `--lifetime` arguments, `Scope::Shared` renamed, and the created lines that now print `project` for `shared` and the default writers; each change is named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `docs/getting-started.md` names the four scopes in the `drive create` row and the notebook's create command without `--lifetime`, and `notebook::CREATE` is that same command. Shown by `grep -n "lifetime" docs/getting-started.md crates/minifactory-cli/src/notebook.rs` printing no `--lifetime`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0047 is the rule, and amends DEC-0004 (scopes, lifetime, text only) and extends DEC-0014 (cleaning). DEC-0020 says `run` watches the drives the session may write; milestone 5 adds the initiative's drive to that set. DEC-0048 gives the active initiative its drive. MIS-0083's report is how the initiative and its gate were built, and its accepted risk left the initiative's drive to this mission. `model/src/drive.rs` holds the scope, the lifetime and `may_clean`; `store/src/drive.rs` holds `create_mission_with_drive_held`, the pattern of the activation transaction, and `owners_of` and `clean_locked`.

**Choices made by the author.**
- The stored `lifetime` field stays, set from the scope at creation: drives stored before read and write back unchanged, and `may_clean` still refuses a stored `permanent` first, so the notebook's refusal text is unchanged.
- `shared` is parsed as `project` by the one parser, so stored refs and the CLI agree; nothing rewrites stored refs.
- A drive names its initiative or session, rather than the initiative or session naming its drive: neither has an event that could carry it, and a drive is created once with its binding.
- Default writers apply in `drive create` and the `for_*` constructors, not in `Drive::new`, which keeps DEC-0004's "default none": the tests that build drives with `Drive::new` keep their writers.
- "The reviewers of its missions" is checked from the session's mission. The author is a writer by role alone: DEC-0047 does not qualify it, and an author may draft the first mission of an initiative.
- The human may save any drive, as `may_save` already says (DEC-0010); "that session only" binds the agent roles.
- A session drive is created only by the human here: no decision says `run` makes one or that an agent may. The report asks the human which.
- `initiative activate` creates the drive in the same ref transaction as the event, so an active initiative without its drive cannot be left by a crash.
- Lane `full`: the store, a human gate, a transaction. Difficulty `high` for the coupling across model, store, CLI, `worktree` and `run`; the oracle is clear. Model from the mapping in `work/FLOW.md`.

**Existing code to reuse.** `create_mission_with_drive_held`, `owners_of`, `clean_locked`, `transact` in the store; `Drive::for_mission`, `DriveCaps::for_name`; `gate`, `read`, `is_under_way` in the CLI's `initiative.rs`; `session_of_env` and `live_session` in `question.rs` for reading `MINIFACTORY_SESSION`; `refusal_text`, `refusal_fix`, `restore_folder`, `save_folder` in the CLI's `drive.rs`; `drives_of` and `usable` in `worktree.rs`; `Recorder::watch` and `fit_folder` in `run.rs`; `link` in `read.rs`; `state_of`, `run_as`, `Repo` and the session helpers of the CLI tests.

**Stop conditions.** If a stored drive of before this mission does not read back, verify or sync unchanged with the serde defaults and the `shared` parse alone, stop and say why. If a test whose assertions this mission does not list as changing needs a new expectation (for example a test that relied on a project drive having no writer), name it in the report with the reason; if more than five do, stop and say so. If a change is needed outside `touches`, stop and say so. If a decision listed above looks wrong, stop and say so; do not edit it.

**For the human, in the report.** Whether `run` creates a drive of scope `session` for every session it launches, or an agent may create its own, is not decided; say which you recommend from what you built.
