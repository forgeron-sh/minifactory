+++
id = "MIS-0095"
title = "Hardening of the lock, sync, merge and worktree: a signal releases the store lock, cleaned content and an unborn base block nothing, sync refuses the coder and the fixer"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0010", "DEC-0014", "DEC-0022", "DEC-0026", "DEC-0034", "DEC-0039", "DEC-0053"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0034-which-writes-take-the-store-lock.md",
  "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md",
  "work/decisions/DEC-0014-cleaning-mission-drives.md",
  "work/decisions/DEC-0022-a-worktree-and-a-branch-per-mission.md",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/actor.rs",
]
touches = [
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/src/merge.rs",
  "crates/minifactory-store/tests/store/lock.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-store/tests/store/clean.rs",
  "crates/minifactory-store/tests/store/merge.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/sync.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/worktree.rs",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/tests/cli/sync.rs",
  "crates/minifactory-cli/tests/cli/roles.rs",
  "crates/minifactory-cli/tests/cli/overview.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/worktree.rs",
  "crates/minifactory-cli/tests/cli/notebook.rs",
  "work/notebook/NB-0025-ctrl-c-during-a-push-leaves-the-store-locked.md",
  "work/notebook/NB-0031-show-of-a-decision-lists-no-reverse-links.md",
  "work/notebook/NB-0152-a-broken-cleaned-content-ref-blocks-push-and-sync.md",
  "work/notebook/NB-0153-a-clean-error-after-both-pushes-is-not-clean-not-pushed.md",
  "work/notebook/NB-0157-a-misnamed-drive-stray-stops-notebook.md",
  "work/notebook/NB-0158-worktree-fails-on-a-file-at-the-drive-folder-path.md",
  "work/notebook/NB-0165-show-of-a-mission-says-nothing-of-a-missing-fix-item.md",
  "work/notebook/NB-0166-the-subreaper-adopts-orphans-of-run-s-other-children.md",
  "work/notebook/NB-0169-dec-0034-lists-lost-sessions-as-never-under-the-lock.md",
  "work/notebook/NB-0179-the-instruction-texts-hold-rules-the-binary-does-not.md",
  "work/notebook/NB-0180-merged-follows-the-checked-out-branch.md",
  "work/notebook/NB-0181-an-unborn-branch-makes-the-queue-unreadable.md",
  "work/notebook/NB-0192-dec-0040-names-an-orchestrate-dry-run.md",
  "work/notebook/NB-0206-sync-names-no-fix-for-a-diverged-log.md",
  "work/notebook/NB-0207-a-diverged-log-ref-stops-the-session-push.md",
]
drives = []
+++

## Objective

Fifteen open notebook notes concern the store lock, push and sync, the merge queue, worktrees and `show`. DEC-0053 answers eight of them. After this mission, a command that holds the store lock and is sent INT, TERM or HUP removes `minifactory.lock` before it ends (NB-0025). A broken content ref of a cleaned drive no longer blocks `push` and `sync` (NB-0152). A clean whose two pushes succeeded is reported as done (NB-0153). An unborn base reads as "not merged" (NB-0181). `sync` refuses the `coder` and the `fixer` (NB-0179), and it names a fix for a diverged log (NB-0206). `show` of a mission names a listed fix item that is missing (NB-0165). `worktree` keeps a file found where a drive folder should be (NB-0158). `notebook` and `note import` ignore a misnamed drive ref (NB-0157). The six other notes are closed with their reason. Each note's front matter records the outcome.

## Scope

**Out of scope.**
- `run.rs`, `live.rs` and `orchestrate.rs`: other missions change them at the same time. No note here needs them (see Notes). The tests of `run`, `orchestrate`, `merge`, `checks` and `view` are not edited either.
- The commands that catch signals themselves through a `Watch` of `session.rs` (`run`, `orchestrate`, `merge`, `checks`, `view`, `view --all`): their handling of INT, TERM and HUP stays as it is (DEC-0026).
- SIGKILL, and any other signal than INT, TERM and HUP: a lock left by them is still removed by hand. The refusal already names the file (NB-0025's first half, which exists).
- The second remark of NB-0179, that the coder and fixer texts find the base from the first line of `git worktree list`: DEC-0053 does not answer it. The texts of `crates/minifactory-cli/instructions/` are not edited: "You do not run `minifactory sync`" stays true.
- A `Named::Log` variant in `layout.rs`: logs are kept apart from `Named` on purpose (see `layout::log_session`). NB-0206 is fixed in `sync.rs` alone.
- A base recorded per mission, or a queue judged against more than one base (NB-0180): DEC-0022 defines the base as the branch the orchestrator runs on.
- A reverse index from a decision to its missions (NB-0031), `orchestrate --dry-run` (NB-0192), a change to the subreaper (NB-0166), and a change to where lost-session records are written (NB-0169): DEC-0053 answers each one "no" or "stands".
- Splitting the end-of-session push of the session ref and the log ref (NB-0207): see Notes.
- Editing a decision. DEC-0053 amends DEC-0034 and DEC-0040 by itself.

**Accepted risks.**
- After a signal, the process stops only when the step that holds the lock ends. A step that never ends, such as a `git push` waiting on a remote that does not answer, delays the stop until SIGKILL. SIGKILL leaves the lock file, and the existing refusal names it. This is accepted because ending earlier would let a `git push` still running read refs without the lock, which DEC-0034 forbids.
- When a signal is deferred until the lock is released, the process ends at the release. A write that completed under the lock is then not reported on stdout. `show` and `log` show it.
- A drive that cannot be read is not known to be cleaned. A broken content ref of such a drive still blocks `push` and `sync`, as it does today.

**Review focus.**
- The lock file must be gone when the deferred signal ends the process: removed before the hook reports the release, never after (milestone 1).
- A process that does not hold a lock file must never remove it, for example while it waits for another writer's lock (milestone 1).
- No change to `run`, `orchestrate`, `merge`, `checks` and `view` on a signal (milestone 1).
- Only cleaned drives' content refs are skipped: a broken ref anywhere else still blocks `push` and `sync` (milestone 2).
- `sync` as `coder` or `fixer` refuses before it fetches anything. The `author`, the `reviewer` and the human are not refused (milestone 3).

## Milestones

1. **A process that holds the store lock and is sent INT, TERM or HUP removes the lock file before it ends, tests first.** `lock.rs` gains a process-wide hook, `minifactory_store::set_lock_hook(hook: fn(&Path, bool))`, set once. It is called with the lock file and `true` once this process holds the store lock, and with `false` once that file has been removed, never before. The store itself does no signal handling and takes no new dependency. `main.rs` sets the hook. In `session.rs`, a hold counts as one more listener of the existing `Listener` (exists, reuse), and it records the INT, TERM or HUP caught during the hold. At release, if no other listener or `Watch` is active, the process ends by that signal's default action: INT before TERM before HUP when several came, the order `Raised::exit_code` uses (exists). A signal caught while the lock is not held ends the process at once, as today. A signal the process started with ignored stays ignored (`ignored_signals`, exists). On non-unix systems the hook changes nothing. Tests first: a store test in `tests/store/lock.rs`, then end-to-end tests in `tests/cli/sync.rs` (unix only, every wait bounded by a deadline). If this cannot be built without `unsafe` code, a new dependency, or a change to `run.rs`, `orchestrate.rs` or `live.rs`, stop and say so in the report.

2. **The store skips cleaned content refs, reports a finished clean as done, and reads an unborn base as not merged, tests first.** In `transport.rs`, `push` and `sync` no longer read the content refs of cleaned drives (DEC-0053), so a broken loose ref at one of them blocks nothing. The refspec still leaves that ref out, so git sends neither the ref nor a deletion of it, except the deletion DEC-0014 already sends. In `push_clean`, an error from listing the other cleaned drives, after the drive ref push and this drive's content deletion succeeded, gives `Ok(())`, as the failure of the following push already does. In `merge.rs`, `branch_merged` reads HEAD without resolving it: `git symbolic-ref -q HEAD` works on an unborn branch, and an unborn base is "not merged". Detached and mission-branch HEADs still give false. Tests first: in `tests/store/sync.rs` (reuse `broken_ref`), `tests/store/clean.rs`, `tests/store/merge.rs` and `tests/cli/overview.rs` (reuse `done_project`). For the clean, the test makes the listing fail after the second push, for instance with a hook on the authority that leaves an unreadable drive ref in the clone. If the store refuses that input earlier, the report names the earlier check, and the line is judged by reading. If git still fails on the excluded broken ref, stop and say so. This milestone sets NB-0152, NB-0153 and NB-0181.

3. **`sync` refuses the coder and the fixer, and names a fix for a diverged log, tests first.** `sync::run` reads the actor first, before it opens the store, and refuses `coder` and `fixer` with exit 3 (`Failure::refused`, exists). The one line reads `cannot run minifactory sync as agent:<role>`, with the cause that this role's records are sent when its session ends (DEC-0053), and the fix `the human runs minifactory sync`. Nothing is fetched or pushed, with or without an authority configured. The role match is exhaustive. The human, `author` and `reviewer` sync as before. In `refused`, a diverged ref that `layout::log_session` (exists) names gets its own fix: `git update-ref <ref> <tracking ref> takes the authority's log of <SES-ID> and drops the one written here`. The `tracking` closure exists. The line is given whatever else diverged. Tests first: in `tests/cli/roles.rs` (reuse `refused_to`) and `tests/cli/sync.rs`, with log refs written in two clones with git plumbing. If a hand-made diverged log ref is not reported among `diverged`, stop and say so. This milestone sets NB-0179 and NB-0206.

4. **`show`, `worktree` and `notebook` report the three cases, and the six notes are closed, tests first.**
   - `show <MIS-ID>`: each fix item listed in the mission's `round_fixes` that `fixes_of` did not return is shown through `read.rs`'s `link` (exists). The plain line is `link fix-item <FIX-ID> missing`, or `unreadable` when the ref exists, and the JSON link has the same state. The exit code stays 0.
   - `worktree`: when a drive's path is not a directory, it counts as an entry (DEC-0053). The output is the existing `drive <DRV-ID> kept <path>` line and the existing warning, the file stays unchanged, and the exit code is 0.
   - `notebook` and `note import` (via `notebook::find`): a stray of reason `Misnamed` no longer stops the search. The other three reasons still do.
   - Tests first in `tests/cli/read.rs`, `tests/cli/worktree.rs` and `tests/cli/notebook.rs`.
   - Then the six closures of the Notes table, with no code change.

## Checklist

- [ ] The hook of `set_lock_hook` is called, for a `writer()` and for a `sync`, once with `true` while the lock file exists and once with `false` after it is gone, in that order. The test's hook filters calls by the path of its own repository. Shown by a store test in `tests/store/lock.rs` that fails before the change.
- [ ] `sync` is held under the lock by an `update` hook on the authority (the shape of `hook` in `tests/store/clean.rs`, which the authority runs) that, on its first call, writes a marker file, then sleeps three seconds. Once the marker exists, the test sends the signal to the pid of `sync` alone:
  - TERM: the wait status names SIGTERM, the push landed (the authority holds the clone's refs), and `.git/minifactory.lock` does not exist;
  - HUP: the same, with SIGHUP;
  - INT sent to the process group of `sync`, as Ctrl-C would be: the wait status names SIGINT and the lock file does not exist.

  After each case, a new `sync` exits 0 and its stderr does not name `minifactory.lock`. Shown by end-to-end tests in `tests/cli/sync.rs` that fail before the change (the file remains).
- [ ] A lock file is made by hand and a `sync` is waiting for it. Sent TERM, the `sync` ends with a wait status naming SIGTERM within five seconds, and the hand-made file still exists. Shown by an end-to-end test in `tests/cli/sync.rs`.
- [ ] A stale lock is still refused on one line that names `minifactory.lock` and says to remove it. Shown by `a_stale_lock_is_named_with_the_file_to_remove` in `tests/cli/sync.rs` and the lock test of `tests/cli/race.rs`, passing unchanged.
- [ ] Signals still behave as before in `run`, `orchestrate`, `merge`, `checks`, `view` and `view --all`. Shown by their existing tests (`tests/cli/run*.rs`, `orchestrate*.rs`, `merge.rs`, `checks.rs`, `view.rs`, `overview.rs`, and the tests of `session.rs`) passing with their assertions unchanged.
- [ ] A cleaned drive's content ref holds a loose file with no object id. `Store::push` and `Store::sync` succeed, the file is left as it is, and the authority holds no content ref for that drive. The same file at the content ref of a drive that is not cleaned still makes both fail, naming the ref. Shown by store tests in `tests/store/sync.rs`.
- [ ] Once the drive ref push and this drive's content deletion succeeded, a failure to list the other cleaned drives leaves `clean_drive` returning success, not `CleanNotPushed` or another error. Shown by a store test in `tests/store/clean.rs`, or, when the report shows that no input reaches that point, by reading the change.
- [ ] With a mission branch present and HEAD on an unborn branch (`git checkout --orphan`), `branch_merged` returns false. `view --all` lists the project with its counts and `queued 1`, with no `unreadable` line. Detached HEAD still gives false, and a branch merged into the checked-out base still gives true. Shown by `tests/store/merge.rs` and by `tests/cli/overview.rs`.
- [ ] `sync` as `coder` and as `fixer` exits 3, with and without `--json`, and with and without an authority. Each prints one line naming `minifactory sync` and `agent:<role>`, and the refs of the clone and of the authority do not change. As `author`, as `reviewer` and as the human, `sync` exits 0 and pushes. A malformed marker is still refused as before (`tests/cli/marker.rs`, unchanged). Shown by end-to-end tests in `tests/cli/roles.rs`.
- [ ] A log ref `refs/minifactory/logs/SES-0001` diverged between a clone and the authority makes `sync` fail. Its fix names `git update-ref refs/minifactory/logs/SES-0001` with the tracking ref and `SES-0001`, alone and with an entity that diverged too. Shown by end-to-end tests in `tests/cli/sync.rs`.
- [ ] Take a mission at round 1 with two listed fix items:
  - one item's ref deleted: `show <MIS-ID>` exits 0 and prints `link fix-item <FIX-ID> missing` for it, and its JSON link has state `missing`;
  - one item's ref replaced by a commit that holds no entity: `show` prints `unreadable` for it;
  - the item still present is shown as before.

  Shown by end-to-end tests in `tests/cli/read.rs`.
- [ ] A drive's path in an existing worktree holds a regular file and no restore marker. `worktree <MIS-ID>` exits 0, prints `drive <DRV-ID> kept <path>`, and gives the existing warning on one line. The file's bytes do not change. Shown by an end-to-end test in `tests/cli/worktree.rs`.
- [ ] With only a misnamed ref under `refs/minifactory/drives/` (for example `refs/minifactory/drives/notebook`), `notebook` answers as with no notebook drive. Beside a notebook, its notes are listed. A stray holding no entity (`DRV-0009`, the existing test) still fails as before. Shown by end-to-end tests in `tests/cli/notebook.rs`.
- [ ] Each of the fifteen notes has the `status` and `disposition` of the Notes table, with its body and its other fields unchanged. Shown by `grep -H '^status\|^disposition' work/notebook/NB-0025-*.md work/notebook/NB-0031-*.md work/notebook/NB-015[2378]-*.md work/notebook/NB-0165-*.md work/notebook/NB-0166-*.md work/notebook/NB-0169-*.md work/notebook/NB-0179-*.md work/notebook/NB-018[01]-*.md work/notebook/NB-0192-*.md work/notebook/NB-020[67]-*.md`.
- [ ] Every existing test passes with its assertions unchanged, and the report names any change to an existing test. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0053 holds the answers this mission applies.
- DEC-0034 is why the lock exists, and why a step under it must finish before the lock goes: a `git push` that still runs must not read refs without the lock.
- DEC-0026 is the precedent for "a step already writing finishes", and it gives the signals of the `Watch` commands this mission must not change.
- DEC-0014 is the cleaned-drive rule that `transport.rs` keeps.
- DEC-0022 defines the base.
- `lock.rs` is where the hook goes. Its `StoreLock` drops the `Marker` after `Drop::drop` runs, so reporting the release after the file is gone needs care.
- `session.rs` holds the `Listener`, with `register_conditional_default` and its `idle` flag, and `Watch` and `Raised`: the pieces milestone 1 reuses.
- `actor.rs` holds `Actor`, `Failure::refused` and the refusal shape that `sync` follows.

**Choices made by the author.**
- The signal is deferred until the lock is released, not handled at once. Removing the file at once would need `unsafe` code in a signal handler (the workspace forbids it). It would also leave a `git push` reading refs unlocked.
- The hook keeps the store free of signal code and of `signal-hook`. The decision of whether a signal ends the process stays in one place, `session.rs`, which already makes it for `Watch`.
- `sync` refuses before it opens the store, so the refusal is the same with or without an authority. A malformed marker is refused first, as today, since `Actor::from_env` reads it.
- The fix for a diverged log follows the counter's fix shape: a log has no events for `log` to show.
- NB-0157 is still relevant: `notebook` and `note import` both call `notebook::find`. Only `Misnamed` is skipped, because the store never reads such a ref as a drive, so it cannot be the notebook. A `Symbolic`, `OtherEntity` or `Unreadable` stray might be, so it still stops the search.
- NB-0153 is still in the code (the `self.cleaned_drives()?` in `push_clean`).
- NB-0181 is still in the code (`rev-parse --symbolic-full-name HEAD`).
- NB-0025's first half (the refusal names the file) is already in the code and its tests.

**The notes table.** Set `status` and `disposition` as below, and add `disposition` where a note has none (NB-0025, NB-0031). Change nothing else in a note.

| Note | status | disposition | Reason |
| --- | --- | --- | --- |
| NB-0025 | `fixed` | `"MIS-0095, DEC-0053"` | milestone 1 |
| NB-0031 | `obsolete` | `"MIS-0095, DEC-0053"` | no reverse index for now |
| NB-0152 | `fixed` | `"MIS-0095, DEC-0053"` | milestone 2 |
| NB-0153 | `fixed` | `"MIS-0095"` | milestone 2 |
| NB-0157 | `fixed` | `"MIS-0095"` | milestone 4 |
| NB-0158 | `fixed` | `"MIS-0095, DEC-0053"` | milestone 4 |
| NB-0165 | `fixed` | `"MIS-0095, DEC-0053"` | milestone 4 |
| NB-0166 | `obsolete` | `"MIS-0095, DEC-0053"` | accepted as it is |
| NB-0169 | `obsolete` | `"MIS-0095, DEC-0053"` | the code stands; DEC-0053 amends DEC-0034 |
| NB-0179 | `fixed` | `"MIS-0095, DEC-0053"` | milestone 3; the base remark is out of scope |
| NB-0180 | `obsolete` | `"MIS-0095"` | the code follows DEC-0022's base; more than one base needs a decision first |
| NB-0181 | `fixed` | `"MIS-0095"` | milestone 2 |
| NB-0192 | `obsolete` | `"MIS-0095, DEC-0053"` | no `orchestrate --dry-run`; DEC-0053 amends DEC-0040 |
| NB-0206 | `fixed` | `"MIS-0095"` | milestone 3 |
| NB-0207 | `obsolete` | `"MIS-0095"` | a log ref diverges only when its session id was written in two clones, and the session ref then diverges too, so the atomic push stops nothing that could have landed alone; milestone 3 gives the fix line |

**Existing code to reuse.**
- In the CLI: `Listener`, `Watch`, `Raised::exit_code`, `ignored_signals` (`session.rs`); `Actor::from_env`, `Failure::refused`; `layout::log_session`; the `tracking` closure and `refused` (`sync.rs`); `link` and `links_of_mission` (`read.rs`); `has_entry` and the kept warning (`worktree.rs`); `find` and `shown::stray_reason` (`notebook.rs`).
- In the store tests: `broken_ref`, `with_a_broken_ref` (`tests/store/sync.rs`) and the authority `hook` helper (`tests/store/clean.rs`).
- In the CLI tests: `refused_to` (`tests/cli/roles.rs`), `done_project` (`tests/cli/overview.rs`), `unreadable_drive` (`tests/cli/notebook.rs`).
- Signal tests start the binary with `process_group(0)` and send signals with `rustix::process::kill_process`, as `tests/cli/view.rs` and `tests/cli/orchestrate.rs` do.
- Keep new helpers inside the test file that uses them. `tests/cli/common.rs` and `tests/cli/main.rs` are not in `touches`, because other missions edit them now.

**Stop conditions.**
- Milestone 1, 2 or 3 states its own.
- If a change is needed outside `touches`, stop and say so in the report. This includes `run.rs`, `orchestrate.rs`, `live.rs`, the instruction texts and `layout.rs`.
- If a decision listed above looks wrong, stop and say so. Do not edit it.

## Human ruling after the coder's report

2026-12-02. The `show <MIS-ID>` part of milestone 4, and its checklist line, are dropped. `show` of a mission with a listed fix item missing keeps its exit 1 and its one-line refusal naming the item: that already names the missing item, as DEC-0053 asks for NB-0165, and `review::a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it` keeps stopping the fixer there. NB-0165 is closed as already covered; the other fourteen notes keep the Notes table.
