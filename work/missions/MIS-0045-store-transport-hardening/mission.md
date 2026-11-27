+++
id = "MIS-0045"
title = "store transport: push errors keep their cause, a push never sends from an unreadable ref, and a clean answers for its own drive"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0006", "DEC-0014", "DEC-0017"]
context = ["CLAUDE.md", "work/decisions/DEC-0014-cleaning-mission-drives.md", "work/decisions/DEC-0017-questions-go-through-the-inbox.md", "crates/minifactory-store/src/transport.rs", "crates/minifactory-cli/src/sync.rs", "crates/minifactory-store/tests/store/sync.rs", "crates/minifactory-store/tests/store/clean.rs", "crates/minifactory-cli/tests/cli/run_push.rs"]
touches = ["crates/minifactory-store/src/transport.rs", "crates/minifactory-store/src/config.rs", "crates/minifactory-store/src/lock.rs", "crates/minifactory-store/src/lib.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-cli/src/sync.rs", "crates/minifactory-store/tests/store/sync.rs", "crates/minifactory-store/tests/store/clean.rs", "crates/minifactory-store/tests/store/writer.rs", "crates/minifactory-cli/tests/cli/sync.rs", "crates/minifactory-cli/tests/cli/init.rs", "crates/minifactory-cli/tests/cli/run_push.rs"]
drives = []
+++

## Objective

The triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`, group 2) left seven notes on the store's transport. Each was checked against the code at commit `63ff5dc`, and the store's sources are unchanged since (MIS-0042 and MIS-0043 touched none of them). All seven still hold. None is fixed already.

- NB-0042: when the authority refuses a push, `reason` in `transport.rs` reads stderr only and keeps only `error:`, `fatal:`, `!` and "rejected" lines. On git 2.43.0, a pre-receive hook that prints `policy: ...` and refuses gives the reason `error: failed to push some refs to '<url>'`. The `remote: policy: ...` line on stderr is dropped, and so is the porcelain line `!	<ref>	[remote rejected] (pre-receive hook declined)` on stdout.
- NB-0040: `Store::push` with nothing to send and no cleaned drive runs no git, so a push to an unknown remote returns `Ok`.
- NB-0106: `Store::push` fails before sending when it cannot read a ref under `refs/minifactory/`. No test covers this, and the error does not have to name the ref. Something worse was found while checking: on git 2.43.0, a pattern push `refs/minifactory/*:refs/minifactory/*`, which is what `sync` sends, sends a **deletion** for a loose ref whose file is not an object id. That deletes the ref on the authority if the authority holds it.
- NB-0113: `push_clean` deletes the content of every cleaned drive in one atomic push. A refusal about another drive therefore fails this drive's clean with `CleanNotPushed { sent: true }`.
- NB-0036: if a `Store` method that takes the store lock is called while the same `Store` already holds it (for example `store.write_group` under a live `Writer`), it waits `LOCK_WAIT` (10 s). It then reports a lock left by a crashed writer.
- NB-0029: `Store::set_authority` checks the merged config, which includes the global config. So `init` writes no local `minifactory.authority` when the user's global config already names the same remote. This was reproduced with `HOME` pointing at a `.gitconfig` that sets it.
- NB-0090: when two clones answer one question, the second `sync` reports the question's ref as diverged. Neither answer is shown.

After this mission, each of these is fixed as written in the checklist. Each of the seven notes is proven by tests that fail on the current code.

## Scope

**Out of scope.**
- NB-0084 (run's heartbeat pushes every ref, not only the session ref). The human ruled on 2026-11-27 for a push of the session ref alone; MIS-0048 does it. The coder does not change which refs `Store::push` sends.
- NB-0077 (`drive clean` fetches once per drive) and NB-0060 (`diff` walks a drive's history three times). Moved to MIS-0048 by the human on 2026-11-27.
- NB-0114 (an offline push runs an `ls-remote` when a drive is cleaned). It is dormant until the heartbeat warning proves noisy. The `ls-remote` added for NB-0040 runs only when there is nothing to send.
- A new `StoreError` variant. The re-entry of NB-0036 reuses `StoreError::Locked`. A new variant would need an arm in the CLI's `failure.rs`, `init.rs`, `drive.rs`, `read.rs`, `notebook.rs` and `diff.rs`, which are outside `touches`.
- Changing the signature of `Store::clean_drive`, `Store::push`, `Store::sync` or `Store::exchange`. Their callers stay as they are.
- `question answer` warning that the clone is behind. NB-0090 offers it as an alternative. This mission takes the other option, which is in `sync`'s output.
- The reason of git commands other than `push` (fetch, ls-remote, and the merge and worktree commands). Their reason is unchanged.
- Pinning or recording the CI's git version (NB-0041).

**Accepted risks.**
- The re-entry check of NB-0036 is per `Store` value. A second `Store` opened on the same repository in the same thread still waits `LOCK_WAIT`, as today. Accepted: `run` opens its second `Store` on another thread on purpose, and that thread must wait.
- The CLI's fix for `Locked`, "remove <file> if no minifactory command is running", is also printed for a re-entry. A re-entry is a bug in the caller, and the file is gone once the process exits.
- When the authority refuses the deletion of another drive's content during a clean, this clean does not report it. The next `push` or `sync` deletes it again. This already exists (`a_deletion_that_failed_once_is_done_by_the_next_push_with_nothing_new`).
- The deletion behaviour of NB-0106 was observed on git 2.43.0 only. The tests prove the authority is unchanged on whatever git runs them.

**Review focus.**
- A broken loose ref that the authority already holds: neither `push` nor `sync` deletes it there (milestone 2).
- A push reason taken from the porcelain stdout as well as from stderr, with `hint:` lines left out (milestone 1).
- Re-entry refused at once on each of the eight lock-taking entry points, and the lock taken again normally once the `Writer` is dropped (milestone 3).
- A clean whose own deletion succeeds while another drive's deletion is refused (milestone 2).

## Milestones

1. **A refused push keeps its cause, and an empty push still reaches the remote, tests first.** For the `push` command only, the reason of `StoreError::Rejected` built in `git_in` (`transport.rs`, exists) is made of each line of stdout that starts with `!`, then each non-empty line of stderr that does not start with `hint:`. Each line is trimmed, and the lines are joined with `"; "`. Other commands keep today's `reason`. `Store::push`, when it has no refspec to send and no cleaned drive (the case where `delete_cleaned_locked` runs no `ls-remote`), runs one `git ls-remote --refs --end-of-options <remote>`. When that fails, push returns its `Rejected` error. When it succeeds, push returns `Ok` and moves nothing. Store tests in `tests/store/sync.rs`, written first: an authority whose `pre-receive` prints `policy: refs are frozen` and exits 1 gives a reason that contains `policy: refs are frozen`, the pushed ref's full name and `remote rejected`. A push over a stale head gives a reason that names the ref and `rejected`. Neither reason contains `hint:` or a line break. `push("nowhere")` on a repository with no Minifactory ref returns `Rejected`. `push("--upload-pack=touch <file>")` on that repository creates no file. `a_push_with_nothing_to_send_succeeds_and_moves_nothing` passes unchanged.

2. **A push never sends from an unreadable ref, and a clean answers for its own drive, tests first.** A *broken loose ref* is a file under `.git/refs/minifactory/` whose content is not an object id. When one exists, `Store::push` and `Store::sync` both fail before any `git push` runs, with an error whose text holds the ref's full name. `sync` fails in this case whether or not the authority holds that ref. `run`'s push warning carries that text. `push_clean` keeps its order: the drive ref first, then the deletion on the authority of this drive's content alone, if the authority holds it. Only after those two does it delete the other cleaned drives' content there, in a separate push. A failure of that last push does not fail the clean. A failure of either of the first two keeps today's `CleanNotPushed` with `sent: false`, respectively `sent: true`. Store tests written first. In `tests/store/sync.rs`, for each of `push` and `sync`: a broken loose ref that the authority holds, and one it does not. In each case, the authority's refs are the same before and after, and the error names the ref. In `tests/store/clean.rs`: drive B is cleaned while the authority's `update` hook refuses B's content. Drive A's clean then succeeds, and A's content is gone here and on the authority, while B's content stays there. Once the hook is gone, a push deletes B's content. A hook that refuses A's content gives `CleanNotPushed { sent: true }` for A. In `tests/cli/run_push.rs`, a broken loose ref gives one warning line on stderr that names it.

3. **A lock taken twice on one store fails at once, and init records its own authority, tests first.** `Store` records whether it holds the store lock. The `Store` value is not `Send` (`run.rs` says so), so this needs no synchronisation. `Store::lock` on a `Store` that already holds the lock returns `StoreError::Locked` for the lock file without waiting. The holder's drop clears the record. The `Locked` message in `error.rs` still names the file. It adds the case "held by this same process". The doc comments of `Writer` and `Store::writer` say that the `Store` methods that take the lock fail at once while the `Writer` lives, and that the `Writer`'s own methods are the ones to call. `Store::set_authority` writes the local entry unless the repository's local config already holds that value. The global and system configs no longer count. `Store::authority` still reads the merged config. Tests written first. In `tests/store/writer.rs`, under a live `Writer`, each of `writer`, `write_group`, `save_drive`, `clean_drive`, `create_mission_with_drive`, `fetch`, `push` and `sync` on the same `Store` returns `Locked` in under 2 s and writes nothing. After the drop, `store.writer()` succeeds. In `tests/cli/init.rs`, `init` run with `HOME` set to a directory whose `.gitconfig` sets `minifactory.authority = origin` leaves `origin` in `git config --local --get minifactory.authority`. `init_is_idempotent` passes unchanged. If an existing path takes the lock twice on one `Store`, stop and say so in the report.

4. **sync names a diverged question's two answers, tests first.** The store gains `Store::read_tracked::<S: Stored>(remote: &str, id: S::Id) -> Result<Option<Entry<S>>, StoreError>` in `transport.rs`. It returns the snapshot that the last fetch from `remote` recorded for `id`, validated as `read` validates. It returns `None` when that fetch recorded nothing for `id`. In `sync.rs`, each diverged line whose ref names a question ends with `; answered here: <A>; on <authority>: <B>`. `A` and `B` are the answer texts, quoted with Rust's `{:?}` so that the line stays one line, or `not answered`. The JSON gains `"answers"`: one object `{"reference", "here", "authority"}` for each diverged question, with `null` for an answer that does not exist. When either snapshot cannot be read, the line keeps today's text and the question has no entry in `"answers"`. The fix line is unchanged. Tests written first. In `tests/store/sync.rs`, `read_tracked` returns the authority's question after a fetch, and `None` for an id the fetch did not record. In `tests/cli/sync.rs`, two clones answer one question `"yes"` and `"no"`, and the second `sync` prints both answers and exits as a refused push. A diverged decision still prints today's line (`sync_reports_a_diverged_ref_instead_of_rewriting_it` passes unchanged).

## Checklist

- [ ] A push that a `pre-receive` hook refuses after printing a line gives a reason holding that line, the ref's full name and `remote rejected`. A push over a stale head gives a reason naming the ref and `rejected`. Neither holds `hint:` or a line break. Shown by store tests in `tests/store/sync.rs` that fail before the change (milestone 1).
- [ ] The reason of a failed `fetch` is unchanged: `an_unknown_remote_is_reported_on_one_line` passes unchanged (milestone 1).
- [ ] `Store::push` with nothing to send returns `Rejected` for a remote git cannot reach (`"nowhere"`), runs nothing for `--upload-pack=touch <file>`, and still returns `Ok` and moves nothing for a reachable empty or populated authority. Shown by store tests in `tests/store/sync.rs`, with `a_push_with_nothing_to_send_succeeds_and_moves_nothing` unchanged (milestone 1).
- [ ] With a broken loose ref under `refs/minifactory/`, `Store::push` and `Store::sync` each fail with an error naming that ref's full name, in both cases (the authority holds the ref, and it does not), and the authority's refs are identical before and after. Shown by store tests in `tests/store/sync.rs`, of which the "authority holds it" case for `sync` would fail if the push ran (milestone 2).
- [ ] `minifactory run` with a broken loose ref prints one push warning line that names the ref. Shown by a test through the binary in `tests/cli/run_push.rs` (milestone 2).
- [ ] A clean of drive A succeeds, and A's content is gone here and on the authority, while the authority refuses the deletion of an earlier-cleaned drive B's content. B's content is deleted by the next push once the refusal is lifted. A refusal of A's own content still gives `CleanNotPushed { sent: true }`. Shown by store tests in `tests/store/clean.rs` (milestone 2).
- [ ] Under a live `Writer`, each of `writer`, `write_group`, `save_drive`, `clean_drive`, `create_mission_with_drive`, `fetch`, `push` and `sync` on the same `Store` returns `StoreError::Locked` in under 2 s and writes nothing. After the `Writer` is dropped, `writer()` succeeds. Shown by store tests in `tests/store/writer.rs` (milestone 3).
- [ ] A lock file left by a crash is still reported with its file and "remove": `assert_locked` in `tests/store/lock.rs` and `a_stale_lock_is_named_with_the_file_to_remove` in `tests/cli/sync.rs` pass unchanged (milestone 3).
- [ ] `minifactory init` with `minifactory.authority = origin` in the global config (through `HOME`) writes it to the local config. `init` run twice leaves `.git/config` byte for byte unchanged. Shown by tests through the binary in `tests/cli/init.rs` (milestone 3).
- [ ] `sync` after two clones answered one question differently prints, on the question's diverged line, the answer made here and the one on the authority, and lists both under `"answers"` in its JSON. A diverged decision prints today's line. Shown by tests through the binary in `tests/cli/sync.rs` (milestone 4).
- [ ] `Store::read_tracked` returns the authority's snapshot after a fetch, and `None` for an id the fetch did not record. Shown by a store test in `tests/store/sync.rs` (milestone 4).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0014 says why the drive event goes to the authority before its content is deleted there. Milestone 2 keeps that order for the drive being cleaned. DEC-0017 says a question is answered once. Milestone 4 only shows the two answers and does not choose between them. `tests/store/sync.rs` and `tests/store/clean.rs` hold the patterns to follow: `refusing_authority`, `hook`, `slow_receive`, `Authority` and `Pair`, all of which exist. `run_push.rs` holds `setup` and `sync_warnings`, which exist.

**Choices made by the author.**
- NB-0042: the reason for `push` only, because `merge.rs` and `worktree.rs` match on other commands' reasons and do not need the change. Every stderr line except `hint:` is kept, because the classes the note names (`remote:` lines, plain lines such as "No refs in common") have no common prefix.
- NB-0040: one `ls-remote`, only when nothing is sent, so the cost of NB-0114 does not grow. Checking that the name is a configured remote would change the variant that `a_remote_named_like_an_option_runs_nothing` expects.
- NB-0106: fail before sending, rather than skip the ref as git's pattern push does, because git turns that ref into a deletion.
- NB-0036: refuse at once rather than make the lock re-entrant. A re-entrant lock would let a command holding a `Writer` push half of what it writes, which is what the `Writer` exists to prevent.
- NB-0090: the output of `sync`, because NB-0090 calls it the small change.

**Existing code to reuse.** `tracking_ref`, `snapshot_refspecs`, `delete_cleaned_locked`, `fetch_locked` and `push_clean` in `transport.rs` exist. The question helpers `ask` and `session` in `tests/cli/questions.rs` are `pub`. Use them, and do not edit `tests/cli/common.rs` or `tests/cli/questions.rs`, which are outside `touches`.

**Stop conditions.** Stop and say so in the report in any of these cases:
- a broken loose ref cannot be made to fail `sync` before its push without changing a file outside `touches`;
- an existing code path takes the store lock twice on one `Store`.

**Notebook.** This mission settles NB-0029, NB-0036, NB-0040, NB-0042, NB-0090, NB-0106 and NB-0113. NB-0060, NB-0077 and NB-0084 are MIS-0048's, and NB-0114 stays open: none of these four is settled here. The git 2.43.0 deletion found under NB-0106 goes in the report as a notebook candidate if any part of it is left open.

**Parallel work.** Checked against the `touches` of MIS-0044 to MIS-0048 as written on 2026-11-27.
- MIS-0041, MIS-0042 and MIS-0043 are merged. This mission starts from a base that holds them.
- MIS-0044 (model and store refusals) shares `crates/minifactory-store/tests/store/clean.rs`: its milestone 4 rewrites the setup of `a_drive_cleaned_by_its_event_alone_is_refused_too`, and this mission adds tests there. It adds no `StoreError` variant, so `error.rs`, where this mission changes only the message of `Locked`, is not shared. Order: MIS-0044 merges first.
- MIS-0046 (CLI readers and drive folders): no file in common. It may run at the same time.
- MIS-0047 (run, orchestrate and checks): no file in common. It relies on `a_launch_failure_prints_the_push_warning_with_it` in `tests/cli/run_push.rs`, which this mission leaves unchanged. Either order.
- MIS-0048 (run's push of one ref, one fetch for `drive clean`, one history walk for `diff`) shares `transport.rs`, the store's `lib.rs`, `tests/store/sync.rs` and `tests/cli/run_push.rs`. It starts after this mission merges.
