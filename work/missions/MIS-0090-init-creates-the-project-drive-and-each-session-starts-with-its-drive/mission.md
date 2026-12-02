+++
id = "MIS-0090"
title = "Drives: `init` creates the project drive, and each session `run` launches starts with its own drive"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0006", "DEC-0009", "DEC-0014", "DEC-0016", "DEC-0020", "DEC-0022", "DEC-0034", "DEC-0047", "DEC-0052"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0052-drives-are-created-with-what-they-serve.md",
  "work/decisions/DEC-0047-drives-have-four-scopes.md",
  "work/missions/MIS-0085-drives-have-four-scopes-and-an-active-initiative-has-its-drive/mission.md",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/worktree.rs",
]
touches = [
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/sessions.rs",
  "crates/minifactory-store/tests/store/drives.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/sync.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/worktree.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/tests/cli/*.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Today a project drive and a session drive exist only when the human runs `drive create`; a mission drive is created with its mission and an initiative drive with its activation (MIS-0085). DEC-0052 makes the two others automatic. After this mission `minifactory init` creates one drive of scope `project` named `project` unless the repository already has a drive of that scope, and says which in its plain, human and JSON outputs; every session that `run` records, whether `run` launches it directly or `orchestrate` launches it through `run --launch`, is created in the same ref transaction as a drive of scope `session` bound to it, whose folder appears in the worktree, writable and watched for that session only. `drive create --scope session`, mission drives, initiative drives and the cleaning rules of DEC-0047 and DEC-0014 are unchanged. This mission starts from commit `9b43b62`.

## Scope

**Out of scope.**
- The steward session of DEC-0051 and its drive: another mission. Here every session has a mission, as `Session` requires today.
- Restoring the project drive in mission worktrees, or watching it in sessions: DEC-0052 creates it and says nothing more; `drive restore` reaches it as today.
- Telling the agent its drive by an environment variable, or naming the session drive in the role instructions and skills: a later mission. The agent finds it with `show $MINIFACTORY_SESSION` (milestone 4) and in its worktree.
- Sending the session's drive ref in the session's own pushes (`push_session` is unchanged): see Accepted risks.
- Refusing, in the store, a session created without a drive through `Writer::append::<Session>`: store tests and sessions recorded before this mission have none.
- Creating a `project` drive in a repository that already has a project-scope drive of another name, such as `notebook`: DEC-0052 says "unless the repository already has a drive of that scope".
- Changing `drive create`, `drive save`, `drive restore`, `drive clean`, `Drive::for_session`, `may_save_from` or `may_clean`: they exist and serve as they are.
- The one-line summary of `init` in `minifactory --help`: unchanged.
- The notebook notes NB-0182, NB-0253 and NB-0259, which touch `init` tests and session drives: MIS-0094 groups them.

**Accepted risks.**
- Two clones that run `init` before either has pushed its project drive, or at the same moment, each create one under the same number; the second push is refused, the output says so, and that clone's next `sync` reports the drive and the drive counter as diverged (DEC-0006). A clone initialised without an authority, which later gets one whose repository already has a project drive, is in the same case.
- Sessions launched on two clones before a `sync` now allocate drive numbers as well as session numbers, so they can collide on both, as they collide on session numbers today. Refs written in two clones are not checked together (DEC-0006).
- A session's drive ref reaches the authority with the next full push (a drive save during the session, DEC-0020, or `sync`), not with the session's first push: until then another clone can read the session without its drive.
- A session or drive number allocated for a transaction that then fails is not reused, as with every allocation (DEC-0009).
- `init` learns whether the repository has a project drive from the authority's refs only when it can fetch them; when it cannot, it creates nothing and says so, and the next `init` creates it.

**Review focus.**
- One ref transaction: a drive that is not the session's, an identifier never allocated, and a session ref that already exists each leave both refs absent (milestone 1).
- `init` creating at most one project drive: run again, with a drive stored as `shared`, with a `notebook` project drive, on a second clone after the first one's `init`, and two `init` at once on one clone (milestone 2).
- `init` when the fetch fails and when its push is refused: exit 0, the outputs say what happened, nothing half-written (milestone 2).
- Every session `run` records has exactly one drive, a refused launch allocates none, and a fresh launch after a failed resume gives two sessions with one drive each (milestone 3).
- Access by session: the session's own drive writable, watched and saved; an earlier session's drive of the same mission read-only, unwatched and unchanged (milestone 3).

## Milestones

1. **The store creates a session with its drive in one ref transaction, finds the project drive and a mission's session drives, and pushes one drive, tests first.** `Writer::create_session_with_drive(session: &Session, drive: &Drive, actor: Role) -> Result<(Head, Head), StoreError>` in `lock.rs`, held version in `drive.rs` on the pattern of `create_mission_with_drive_held` (exists, follow it): both ids checked allocated (`check_allocated`, exists), both snapshots validated, both refs created by one `transact`, so both exist or neither does. A drive that is not `Drive::for_session(drive.id, session.id.to_string(), session.id, session.role)` is refused with `WrongRecord` naming the drive's ref. `Store::project_drive() -> Result<Option<DriveId>, StoreError>`: the drive of scope `project` (a stored `shared` reads as `project`) with the lowest identifier, on the pattern of `initiative_drive` (exists); a drive ref that cannot be read is an error. `Store::session_drives(mission: MissionId) -> Result<Vec<DriveId>, StoreError>`: the drives of scope `session` whose session's mission is `mission`, in identifier order, cleaned ones included; a drive whose session is missing or cannot be read is left out. `Store::push_drive(remote, id)` in `transport.rs`: the drive's ref and the drive counter ref, nothing else, in one atomic push, on the pattern of `push_session` (exists). Store tests first in `tests/store/sessions.rs`, `tests/store/drives.rs` and `tests/store/sync.rs`, each failing before the code. Leaves every CLI change to milestones 2 to 4.

2. **`minifactory init` creates the project drive once, or keeps the one there, and says which, tests first.** After its current work, `init` does this. With an authority, it first fetches from it (`Store::fetch`, exists); a failed fetch creates nothing and adds `note project drive not created: cannot fetch from <remote>: <cause>`. Then, under one store writer (`crate::write::writer`, exists), it looks up `project_drive()`; when there is one it prints `drive <DRV-ID> kept project <name>`; otherwise it allocates a number and creates `Drive::new(id, "project", Scope::Project, Layout::Free)` with the writers `Scope::Project.default_writers()`, authored by the command's actor, and prints the line `drive create` prints for that drive (`drive <DRV-ID> created project permanent free reviewer everyone project`). A drive ref that cannot be read creates nothing and adds `note project drive not created: <cause>`. With an authority and a created drive, `push_drive` sends it; a failure adds `note <DRV-ID> not sent to <remote>: <cause>; minifactory sync sends it`. The drive lines come right after the `init` line. JSON gains `drive`: `{ "id", "state": "created"|"kept", "sent": true|false|null }` (`null` without authority or when kept), or null; and `drive_error`: the cause, or null; both keys always present. Human form: `✓ project drive <DRV-ID> created` or a note `project drive <DRV-ID> kept`, then the notes. Exit 0 in each case above. A bare repository gets its drive too. End-to-end tests first in `tests/cli/init.rs`, the concurrent case in `tests/cli/race.rs`; existing tests updated as Notes say. `docs/getting-started.md`'s `init` paragraph and row say it.

3. **Each session `run` records is created with its drive, which is restored and watched for that session, tests first.** In `Recorder::start` (exists in `run.rs`), after the launch check and the lost-session records (unchanged), the session number and then a drive number are allocated under the same writer, and `create_session_with_drive` writes the session and `Drive::for_session(drive_id, session_id.to_string(), session_id, role)`, authored by the human role as the session is today. A failure fails the launch as a failed session creation does today. Then the drive's folder is restored, empty and writable for the session's role (`crate::drive::restore_folder`, exists); a failed restore warns on one line naming the drive and the session, and the session goes on. `Recorder::watch` adds, after the initiative's drive, `session_drives` of the mission, through its existing loop: `may_save_from(role, Some(self.id), initiative)` makes the session's own drive writable and watched, and an earlier session's drive read-only and unwatched. A refused launch (a session of that role running) allocates nothing. `run --dry-run` writes nothing. End-to-end tests first in `tests/cli/run_sessions.rs`, `tests/cli/run_resume.rs`, `tests/cli/orchestrate.rs` and `tests/cli/clean.rs`, with the fake agents there (exist).

4. **`worktree` restores a mission's session drives and checks them before removal, and `show <SES-ID>` names its drive, tests first.** `worktree <MIS-ID>` adds `session_drives` of the mission after the initiative's drive, each once, through the existing `usable` (a cleaned one is skipped with its line, exists); `worktree --remove` checks their folders for unsaved changes as it checks the others (`unsaved_drive`, exists). A failure of `session_drives` fails as a failure of `initiative_drive` does there today. `show <SES-ID>` lists `link drive <DRV-ID> …` (the `Link` and `Row::of` that `links_of_initiative` in `read.rs` uses, exist) for each drive of scope `session` naming it, after its mission link; a session recorded before this mission lists none. End-to-end tests first in `tests/cli/worktree.rs` and `tests/cli/read.rs`. `docs/getting-started.md` says, where it describes `run`, that each session gets a drive named after it, writable for that session only, cleaned with its mission by `drive clean`.

## Checklist

- [ ] `create_session_with_drive` with the session's own `for_session` drive creates both refs, and reading them back gives the session and a drive of scope `session`, lifetime `mission`, layout `free`, writers the session's role, `session` the session's id, name the session's id. With a drive of another session, of another role, of scope `project`, with a session or a drive number never allocated, and with a session ref that already exists, it returns an error and neither ref exists afterwards (the existing one unchanged). Shown by store tests in `tests/store/sessions.rs`.
- [ ] `project_drive` gives none with no drive, none with only mission, initiative and session drives, the drive for a ref stored as `shared` before MIS-0085, and the lowest of two project drives; `session_drives` gives, for a mission with three sessions of which two have drives, those two in identifier order, a cleaned one included, and none of another mission's. Shown by store tests in `tests/store/drives.rs`.
- [ ] `push_drive` puts exactly the drive's ref and the drive counter ref on the authority (its other refs unchanged, a local mission ref not sent); with the authority's drive counter moved by another clone, it fails and the authority's refs are unchanged. Shown by store tests in `tests/store/sync.rs`.
- [ ] `init` in a repository with no drive prints `drive DRV-0001 created project permanent free reviewer everyone project` after the `init` line, JSON `drive` `{ "id": "DRV-0001", "state": "created", "sent": null }` and `drive_error` null; run again, it prints `drive DRV-0001 kept project project`, JSON `state` `kept`, and `list drives` holds one drive. With a drive ref stored as `shared` and with a `notebook` drive of scope `project`, it creates none and prints `kept` with that drive's name. In a bare repository it creates the drive. Shown by end-to-end tests in `tests/cli/init.rs`.
- [ ] With an authority: `init` on clone A creates the drive and the JSON says `sent` true; the authority then holds the drive ref and the drive counter; `init` on clone B then prints `kept` with A's drive identifier and creates none, and a `sync` on each clone afterwards is not refused. With the authority unreachable, `init` exits 0, prints the `note project drive not created: cannot fetch from …` line, JSON `drive` null and `drive_error` set, and creates no drive and moves no drive counter. With a push refused, `init` exits 0, the drive exists locally, JSON `sent` false, and the note names the drive and `minifactory sync`. Shown by end-to-end tests in `tests/cli/init.rs`.
- [ ] Two `init` started at once on one clone with no drive leave exactly one drive of scope `project`, and one of them prints `kept` with the other's identifier. Shown by an end-to-end test in `tests/cli/race.rs`.
- [ ] Under `run`, a session that writes nothing leaves one drive of scope `session` naming it, with writers its role, never saved (no content ref); its folder exists in the worktree and is writable during the session. A session whose agent writes a file in that folder leaves the drive's last save holding it, saved by its role. Shown by end-to-end tests in `tests/cli/run_sessions.rs`.
- [ ] A second session of the mission (a reviewer after a coder) finds the coder session's drive folder read-only and the coder session's drive head unchanged after it, while its own drive is writable and saved. Shown by an end-to-end test in `tests/cli/run_sessions.rs`.
- [ ] A refused `run` (a session of that role running) leaves the drive counter and every ref unchanged (`state_of` equal); `run --dry-run` the same. A resumed launch that fails followed by a fresh launch records two sessions, each with its own drive. Under `orchestrate`, each session it launches has exactly one drive naming it. Shown by end-to-end tests in `tests/cli/run_sessions.rs`, `tests/cli/run_resume.rs` and `tests/cli/orchestrate.rs`.
- [ ] `drive clean` with no identifier skips a session drive of a running mission with its reason and cleans the session drives of a done mission, printing `cleaned <DRV-ID> never-saved …` for one never saved; it skips the project drive `init` created. Shown by an end-to-end test in `tests/cli/clean.rs`, the mission moved to `done` with the helpers there (exist).
- [ ] `worktree <MIS-ID>` in a fresh worktree of a mission with two sessions restores their two drives after the mission's own drive; with one of them cleaned, prints that it was skipped; `worktree --remove` with an unsaved file in a session drive's folder fails naming that drive and `drive save`, and removes nothing. Shown by end-to-end tests in `tests/cli/worktree.rs`.
- [ ] `show <SES-ID>` of a session `run` recorded prints `link drive <DRV-ID>` after its mission link, and its JSON holds that link; `show` of a session written through the store without a drive prints no drive link. Shown by end-to-end tests in `tests/cli/read.rs`.
- [ ] Preserved behaviour: `drive create --scope session` by the human, mission drives created with their missions and initiative drives created at activation behave as before; every existing test passes with its assertions unchanged except for the three kinds of change Notes name (a drive identifier moved up by the drives allocated before it; `init`'s output gaining its drive line, keys and line count; `list drives`, `drive clean`, `worktree`, `show <SES-ID>` and ref listings gaining the new drives). The report names each changed file and the kind of each change. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `grep -n "project drive\|session drive" docs/getting-started.md` shows the `init` paragraph and the `run` description saying what milestones 2 and 4 describe.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0052 is the rule; DEC-0047 gives the session scope, its writers ("that session only") and its cleaning. MIS-0085 built the four scopes, `Drive::for_session`, `may_save_from`, the cleaning by scope, the initiative's drive created in one ref transaction with its activation, and its wiring in `worktree` and `Recorder::watch`: this mission does the same for sessions. `store/src/drive.rs` holds `create_mission_with_drive_held`, `activate_initiative_held` and `initiative_drive`; `store/src/transport.rs` holds `fetch`, `push_session` and `push`. `cli/src/init.rs` is where the drive is created; `cli/src/run.rs` holds `Recorder::start`, the one place a session is created (`run`, `run --step`, `run --launch` from `orchestrate`, and the fresh launch after a failed resume all go through it), and `Recorder::watch`; `cli/src/worktree.rs` holds `drives_of`, `usable` and `unsaved_drive`.

**Choices made by the author.**
- "Unless the repository already has a drive of that scope" is judged on the authority's refs as well as the clone's, so `init` fetches first and pushes the drive it creates. Every clone runs `init`; without the fetch and the push, the second clone of every repository would create its own `DRV-0001` and its `sync` would be refused for good. The push sends the drive ref and the drive counter only, so `init` sends nothing else the clone holds.
- A failed fetch creates nothing and exits 0: `init`'s other work is done, a project drive created blind would likely collide, and DEC-0052 says a later `init` creates it.
- The project drive is `Drive::new(…, "project", Scope::Project, Layout::Free)` with the project scope's default writers: the drive the human gets from `drive create --name project --scope project`. No model change.
- The session's drive is named after the session (`SES-0003`), as an initiative's drive is named after the initiative.
- The session's drive is restored by `run` right after its creation, because `worktree` runs before the session exists (`orchestrate` calls it first); an empty restore creates the folder and its marker, so the agent sees the folder and the end save compares against it.
- An earlier session's drive is restored by `worktree` and made read-only by `Recorder::watch` for later sessions: it stays readable for the next roles, as DEC-0047's readers are everyone, and writable for no one but its session. `worktree --remove` checks it so that a file never saved is not lost with the worktree.
- `show <SES-ID>` names its drive because the agent has no other direct way to know which drive is its own.
- Lane `full`: store transactions, a push, concurrency between clones and between processes. Difficulty `high`: coupling across store, `init`, `run`, `worktree` and the numbering of many tests; the oracle is clear. Model from `work/FLOW.md`.

**Which existing outputs shift, and why `tests/cli/*.rs` is in touches.** Checked on `9b43b62`: about thirty CLI test files assert drive identifiers, `init`'s output, `list drives`, `drive clean` or ref listings. Three kinds of change are expected and allowed. (1) Every test that runs `init` before creating a mission, an initiative's drive or a drive sees those identifiers move up by one, since the project drive takes `DRV-0001`: among others `boundary.rs`, `notebook.rs` (`NOTEBOOK` becomes `DRV-0002`), `forms_commands.rs`, `diff.rs`, `note_import.rs`, `merge.rs`, `clean.rs`, `drive.rs`, `initiatives.rs`, `marker.rs`, `notes.rs`, `questions.rs`, `rules.rs`, `run.rs`, `run_sessions.rs`, `logs.rs`. Every test that launches sessions before allocating a drive sees later identifiers move up by one per session. Tests that build their repository through the store helpers of `common.rs` without `init` or `run` do not shift. (2) `init`'s output: `init.rs` (the line counts of 4 become 5, `init_is_idempotent`'s replacement gains `created`→`kept`) and the form tests of `forms_commands.rs`. (3) `list drives`, `drive clean` with no identifier (a `skipped <project drive> …` line), `worktree`, `show <SES-ID>`, and the ref lists of `sync.rs`, `run_push.rs` and `Pair::refs` comparisons gain the new drives' refs and the drive counter. Any other change to an existing assertion is a stop condition.

**Existing code to reuse.** `create_mission_with_drive_held`, `activate_initiative_held`, `initiative_drive`, `check_allocated`, `transact`, `prepare_append`, `push_session`, `Store::fetch`; `Drive::new`, `Drive::for_session`, `Scope::default_writers`, `may_save_from`; `crate::write::writer`, `crate::drive::restore_folder`, `crate::drive::folder`, the `drive create` line in `cli/src/drive.rs`; `drives_of`, `usable`, `unsaved_drive` in `worktree.rs`; `Recorder::start`, `Recorder::watch`, `warn_now`, `one_line` in `run.rs`; `links_of_initiative`, `Link`, `Row::of` in `read.rs`; `state_of`, `Pair`, `Repo`, `run_as` and the fake agents of the CLI tests; `spawn` and `finish` in `tests/cli/race.rs`; `done` and `abandoned` in `tests/cli/clean.rs`.

**Making the two `init` failures in a test.** An unreachable authority: a remote whose URL names a path that does not exist. A refused push: a `pre-receive` hook in the bare authority that exits 1, which leaves the fetch working.

**Stop conditions.** If an existing test needs an assertion change of a kind not named above, name it in the report; if more than three do, stop and say so. If a session is created anywhere other than `Recorder::start` when you start (for example a steward launch merged since `9b43b62`), stop and say so: this mission does not decide that path's drive. If `Store::fetch` in `init` changes what an existing `sync` test sees beyond kind (3), stop and say why. If a change is needed outside `touches` (`crates/minifactory-model`, `orchestrate.rs`, `drive.rs` of the CLI), stop and say so. If a decision listed above looks wrong, stop and say so; do not edit it.
