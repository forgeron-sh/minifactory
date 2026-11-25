+++
id = "MIS-0024"
title = "run: save the drives a session may write once writing stops, and at the end"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0004", "DEC-0016", "DEC-0020"]
context = ["CLAUDE.md", "work/decisions/DEC-0020-run-saves-drives-when-writing-stops.md", "work/decisions/DEC-0004-drives.md", "work/missions/MIS-0021-run-writes-sessions/report.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs"]
touches = ["crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/src/run/watch.rs", "crates/minifactory-cli/src/run/watch/tests.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/tests/cli/run.rs"]
drives = []
+++

## Objective

Today a drive is saved only at the CLI's boundaries (DEC-0004) or when an agent runs `drive save` itself, so what an agent writes between two boundaries is lost if the session crashes, and nobody else sees it until the next boundary. After this mission, per DEC-0020, `minifactory run` watches the folder of each drive the session's role may write, saves a folder once it changed and then stayed unchanged for five seconds, pushes the save to the authority when one is configured, and saves every watched drive once more when the session ends, whatever the way, before it writes the session's end (MIS-0021). The result is seen in the drive's content ref (`refs/minifactory/drive-content/<DRV-ID>`), on the clone and on the authority.

## Scope

**Out of scope.**
- A `drive watch` daemon or any watcher outside `run`: DEC-0020 drops it.
- Sessions started by hand, without `run`: they keep the boundary saves only (DEC-0020).
- Restoring a drive before the session: `run` saves only folders that exist; making a folder stays `drive restore`.
- Drive caps and their command: MIS-0023.
- Platform file watchers (inotify and the like): DEC-0020 polls.
- Any change to `drive save`, `drive restore`, the boundary saves or the store: this mission calls them.
- NB-0044 (a save follows a drive folder that is a symbolic link) and NB-0043: open, not settled here.
- NB-0083 (pushes run on the poll loop, so a slow authority delays the timeout and signal forwarding) and NB-0084 (`run` pushes every Minifactory ref): open, a later mission moves pushes off the poll loop; the drive pushes here use the same push as the session's records, in the same place.

**Accepted risks.**
- With a slow authority, each drive push delays the next check of the agent as the session's own pushes already do (NB-0083): accepted until the later mission that moves pushes off the poll loop.
- Up to five seconds of writes lost if the machine itself stops during the quiet period: DEC-0020 accepts it.
- A file written while a save reads the folder may be saved half written; the next change and the end save write it whole: accepted, the end save is the last word.
- A change that keeps a file's size and modification time within the clock's resolution is not seen until the end save: accepted, the end save reads contents.

**Review focus.**
- The end save on every way `run` ends: exit and timeout, tested end to end; a forwarded interrupt and a launch failure after the session was created, which must reach the same end save, checked by reading `run.rs` at the reviewed head; the save written before the session's end (milestone 2).
- A drive the role may not write being saved, or saved under another role (milestone 2).
- A refused or failed save, or a failed push, stopping the agent or changing `run`'s exit code (milestone 2).
- A burst of writes giving more than one save before the quiet period ends (milestone 1).

## Milestones

1. **When to save, as pure decisions, tests first.** In a new module `crates/minifactory-cli/src/run/watch.rs`, declared in `run.rs` (exists), pure functions decide from injected instants, with no clock and no file system: given a folder's previous listing, its new listing (each a sorted list of relative paths with size and modification time, or absent when the folder does not exist), the instant of its last change and the instant now, whether the folder changed, and whether it is due for a save (changed since the last save, then unchanged for five seconds). A scan is due every two seconds. A folder whose listing never changed is never due. After a save is attempted, refused or not, the folder is due again only after its next change. A separate function lists a folder on disk into that form, recursively, without reading contents and without following symbolic links. The two intervals are constants of the module, two and five seconds. Unit tests in `crates/minifactory-cli/src/run/watch/tests.rs`, written first: no change is never due; one change is due five seconds after it and not before; three changes one second apart give one due point, five seconds after the last; a folder that appears, and one that disappears, count as changes; after a save, no due point until the next change; a refused save followed by no change is not retried; a file whose size changes and one whose modification time changes count as changes; the listing of a folder with a nested file and a symbolic link lists the nested file and does not descend into the link. Leaves the saves to milestone 2.

2. **run saves the watched drives, end to end, tests first.** After the session is created (MIS-0021, exists), `run` computes the watched drives from the mission: its own drive and the drives it declares, each kept when `Drive::may_save` (exists) allows the session's role; a drive that cannot be read is not watched and gives one warning line. Between two checks of the agent (the `tick` of `spawn_and_wait`, exists, reuse), when a scan is due, it lists each watched folder; a folder due for a save is saved with `drive::save_folder` (exists, reuse) as the session's role, with the message `<SES-ID> while running`, then the store is pushed to the authority when one is configured. When the agent stops, by exit, timeout or forwarded interrupt, and when the spawn fails after the session was created, every watched folder that exists is saved once more with the message `<SES-ID> at its end`, then pushed, and only then is the session's end written. A save refused by the drive's rules or failed prints one warning line naming the drive, once per drive and cause, and never stops the agent or changes `run`'s exit code; a failed push is retried by the next push `run` makes (heartbeat or end), with the single push warning of MIS-0021. `--dry-run` watches and saves nothing. End-to-end tests in `tests/cli/run_sessions.rs` (exists), through the binary with the fake agent and a drive whose writers include `coder`, restored before the run, written first: an agent that writes a file, waits nine seconds, records whether the drive's content ref then holds that file, then exits, sees it saved while running, and the run leaves one `while running` save before the end save; an agent that writes a file and exits at once leaves it in the content ref, saved `at its end`; the same with a timeout leaves it saved; a drive whose writers exclude `coder`, linked to the mission, gets no new save; with an authority, the saves reach it; a save refused (a file whose name the drive's content check refuses, as the existing tests of `drive save` do) prints one warning naming the drive, and `run` returns the agent's exit code; with no drive on the mission, the run behaves as before. The existing tests of `run` keep their assertions.

## Checklist

- [ ] Pure decisions: no change is never due; a change is due five seconds after the last change of a burst and not before; three changes one second apart give one due point; a folder appearing or disappearing is a change; after a save attempt, nothing is due until the next change, shown by unit tests in `run/watch/tests.rs` that fail before the code.
- [ ] The folder listing is recursive, reads no contents, notices a change of size and of modification time, and does not descend into a symbolic link, shown by unit tests.
- [ ] While the agent runs, a file it writes and then leaves unchanged for five seconds is in the drive's content ref before the agent exits, saved with the message `<SES-ID> while running`, shown by an end-to-end test that fails before the change.
- [ ] At the end, for each of the endings exit and timeout, a file written just before the end is in the content ref with the message `<SES-ID> at its end`, and that save precedes the session's end event, shown by end-to-end tests that fail before the change.
- [ ] The watched drives are exactly the mission's own drive and its declared drives whose writers allow the session's role: a linked drive whose writers exclude the role gets no save, and every save is made as the session's role, shown by an end-to-end test.
- [ ] With an authority configured, the saves reach the authority's content ref; with an authority that cannot be reached, the agent runs to its end, `run` returns its exit code, and one push warning is printed, shown by end-to-end tests.
- [ ] A save refused by the drive's rules prints one warning line naming the drive, is not retried without a new change, and leaves the agent's run and `run`'s exit code unchanged, shown by an end-to-end test.
- [ ] Preserved behaviour: a mission without a drive runs as before, `--dry-run` writes nothing, and the existing tests of `run`, `drive save` and the boundary saves pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `run` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

Context: DEC-0020 is the rule this mission builds; DEC-0004 is why a save is refused or unchanged (one writer at a time, nothing merged, a folder equal to its head writes nothing). MIS-0021 built the `Recorder` in `run.rs`, its `tick` and its `push`; the watcher hangs on the same `tick` and the same push. `drive.rs` holds `folder` and `save_folder` (exist, reuse; no change to `drive.rs`, which MIS-0023 changes). `tests/cli/run_sessions.rs` holds the setup with `heartbeat_seconds` and the fake agent to follow.

Choices made by the author:
- The watcher lives under `run/`, not as a top-level module, so this mission does not touch `main.rs`, which MIS-0023 changes.
- Polling by listing paths, sizes and modification times, as DEC-0020 says, with no new dependency.
- The two intervals are constants: DEC-0020 fixes them; no configuration key.
- The end save comes before the session's end, so a reader that sees a session ended sees its drives saved.
- A refused save is retried only after a new change: retrying an unchanged folder would print the same refusal every five seconds.
- The listing does not follow symbolic links: a link out of the folder must not make `run` walk the disk.

Stop conditions: if the end save cannot be placed before the session's end without changing MIS-0021's ending paths beyond `run.rs`, or if a change is needed outside `touches` (in particular in `drive.rs`, `main.rs` or the store), stop and say so in the report. No new dependency.
