+++
id = "MIS-0008"
title = "Drives: real folders saved in git refs, created and synchronized from the CLI"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0002", "DEC-0004", "DEC-0005", "DEC-0006", "DEC-0009", "DEC-0010"]
context = ["CLAUDE.md", "docs/direction.fr.md", "work/decisions/DEC-0004-drives-are-entities.md", "work/decisions/DEC-0005-findings-and-the-notebook.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/missions/MIS-0007-cli-write/mission.md", "work/missions/MIS-0007-cli-write/report.md", "work/missions/MIS-0007-cli-write/review.md", "work/notebook/NB-0021-a-ref-must-be-classified-before-it-is-read.md", "work/notebook/NB-0022-a-rule-needs-tests-in-every-sibling-folder.md"]
touches = ["crates/minifactory-cli/**", "crates/minifactory-model/**", "crates/minifactory-store/**", "Cargo.lock"]
drives = []
+++

## Objective

A drive is a real folder in the working environment that an agent reads with `ls`, `cat` and `grep`, saved in a git ref and carried to the other clones by `sync`. After this mission a human creates a drive, a role that may write it saves its folder, any clone restores it, and every mission has its own drive. The watch daemon and the hooks that save continuously are not in this mission: they wait for a spike (DEC-0004, Consequences).

This mission starts from `main` after MIS-0007. Choices the mission makes where DEC-0004 leaves room, for the human who validates it to read:

- **Where the content lives.** A drive's entity ref (`refs/minifactory/drives/DRV-NNNN`) holds its definition, as today. Its content is a second ref, `refs/minifactory/drive-content/DRV-NNNN`: a chain of commits whose tree is the folder, one commit per save, with no `event.json` or `state.json`. Keeping them apart means listing drives never reads a folder, and a corrupt folder never stops a board (NB-0021).
- **Where the folder lives.** `.minifactory/drives/<DRV-NNNN>/` at the root of the working tree. `init` adds `.minifactory/` to `.git/info/exclude`, so the project's code history never sees it.
- **Limits.** Text only (valid UTF-8, no NUL byte), at most 2 MiB in total and 200 files per drive, no symbolic link, nothing under `.git`, and no file named like a secret (`.env*`, `*.pem`, `*.key`, `id_rsa*`). These are refusals that name the file.
- **One writer at a time.** A save is a compare-and-swap on the content ref. A save that finds the ref moved since the folder was restored is refused with the new head; nothing is merged. Sequencing two missions that write one shared drive is not built here: the refusal is the whole mechanism.
- **Who may do what.** `drive create` is a human gate. `drive save` needs a role in the drive's `writers` and `drive restore` a role the drive's `readers` allows; the human may do both. A role that may only read gets its restored folder without write permission.
- **Not built.** Removing a drive by lifetime, the watch daemon, edit-begin and edit-end signals, and the lease on a shared drive.

## Milestones

1. **Rules in the model.** `Layout::Imposed` knows which paths are valid in a drive: the mission drive allows `milestones/<MIL-NNNN>/**`, `fixes/<round>/**` and `findings/**`; every other imposed path is refused naming the allowed ones. A path is valid when it is relative, has no `..` and no empty segment. `Layout::Free` allows every valid path. A `DriveLimits` value type holds the size cap, the file cap and the secret-name rule, and checks a list of (path, size) entries, returning every issue. The model does no I/O.
2. **The content ref in the store.** `Store::save_drive(id, folder, role, message)` reads the folder, applies the limits and the role check, writes the tree and one commit on `refs/minifactory/drive-content/<DRV>` with a compare-and-swap against the head the caller restored (`expected`), under the store lock. `Store::restore_drive(id, destination)` writes the head's files, read-only when asked. `Store::drive_head(id)` and a history of saves. The store recognizes the `drive-content` namespace: `list` neither reports it as a stray nor reads it as an entity, `fetch` moves it forward-only, `push` sends it, `verify` reports a content ref that has no drive, and a ref that holds a non-text file or goes over the cap is reported and set aside, never an error that stops a board (NB-0021). Tests cover every folder of the layout rule against this namespace (NB-0022).
3. **The commands.** `minifactory drive create --name <n> --scope mission|shared --lifetime mission|permanent --layout imposed|free [--writer <role>]... [--reader <role>]...` (human gate), `drive save <DRV> [--message <m>]`, `drive restore <DRV>`, `drive status <DRV>` (what changed in the folder since the last save, and whether the ref moved), and the existing `list drives` and `show <DRV>` extended with the head and the size. One line, or one JSON value with `--json`. `init` adds `.minifactory/` to `.git/info/exclude`.
4. **Every mission has a drive.** `mission new` creates, in the same group, the mission's drive (`Drive::for_mission`, imposed layout, writers coder and fixer), and the mission records it. `board` shows its identifier. A mission that exists without one (created before this mission) is reported by `list`, never by an error.
5. **Saves at the boundaries and `sync`.** `milestone start` and `done`, `review not-valid`, and `fix done` save the mission's drive when its folder exists, after the command's own write succeeded. A failed save prints one line on stderr and never changes the exit code (DEC-0004: a drive write is not a state change). `sync` fetches and pushes the content refs with the entities and reports a diverged content ref like any other. End to end: a coder writes a file in the mission drive, runs `milestone done`, a second clone runs `sync` and `drive restore`, and reads the same file.

## Checklist

- [ ] The model refuses a path outside the imposed layout of the mission drive, naming the allowed ones, and every limit has a test at its edge (2 MiB, 200 files, a symbolic link, a NUL byte, `.env`).
- [ ] A save writes one commit on `drive-content/<DRV>` whose tree equals the folder; a restore reproduces the folder byte for byte; two saves of an unchanged folder write no second commit.
- [ ] A save whose `expected` head is stale is refused naming the new head, and writes nothing; two writers racing through the binary never corrupt the ref.
- [ ] A role outside `writers` cannot save, a role outside `readers` cannot restore, with the one-line error naming the command and the role; the human can do both; `drive create` is refused to every agent role, in tests that run the binary with `MINIFACTORY_ROLE`.
- [ ] `list`, `read_board`, `fetch` and `verify` stay correct when a `drive-content` ref is a non-text commit, a blob, a tree, a symbolic ref, or has no drive (the same cases as NB-0021), and `list drives` still lists every drive.
- [ ] A restore never writes outside its destination (a path with `..` or an absolute path in a hand-made tree is refused, tested with a hand-made commit).
- [ ] `mission new` creates the mission drive in the same group as the mission, atomically; a failure leaves neither.
- [ ] A failed boundary save leaves the command's exit code and stdout unchanged.
- [ ] `sync` carries a drive's content to a second clone and the restored folders are equal; a diverged content ref is reported and left alone.
- [ ] `.minifactory/` is excluded from the project's code history after `init`, and `git status` of the working tree stays clean after a restore.
- [ ] The CLI uses anyhow and the libraries use thiserror; no unwrap, panic, unchecked index or `let _ =` on a fallible result outside tests; exhaustive matches without `_`; `clippy --workspace --all-targets -- -D warnings` passes.

## Notes for the coder

Tests first, then code, at every milestone. The CLI stays a thin layer: the rules are the model's, the refs the store's. Read the notebook notes the context lists: one unreadable ref must never stop another entity's board, and a rule is tested in every sibling folder. NB-0023 and NB-0033 (a missing item reads as complete) are known; a drive does not change them. If a command needs a model or store behaviour that does not exist, add it with its tests inside the touches and say so in the report. Do not build the watch daemon, the edit signals, removal by lifetime or the lease: they belong to later missions.
