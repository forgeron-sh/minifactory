+++
id = "MIS-0049"
title = "run retries a failed full push after a drive save as a full push, and notebook reads its drive once"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0016", "DEC-0020"]
context = ["CLAUDE.md", "work/decisions/DEC-0020-run-saves-drives-when-writing-stops.md", "work/missions/MIS-0048-run-pushes-its-own-ref-and-drive-reads-once/report.md", "work/missions/MIS-0048-run-pushes-its-own-ref-and-drive-reads-once/review.md", "crates/minifactory-cli/src/run/push.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/src/diff.rs"]
touches = [
  "crates/minifactory-cli/src/run/push.rs",
  "crates/minifactory-cli/src/run/push/tests.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/tests/cli/notebook.rs",
]
drives = []
+++

## Objective

Three notes from MIS-0048's review, each checked against the code at `471d935`.

- NB-0163: DEC-0020 (accepted) says a push that fails after a save "is retried at the next heartbeat and at the end". Since MIS-0048, the push thread of `run/push.rs` (the note names `run.rs`; the flag lives in `run/push.rs`) takes its `saved` flag when a push starts, so a full push (`Store::push`) that fails is followed only by pushes of the session ref alone (`Store::push_one`): the drive's refs wait for `sync` or the next save that writes. DEC-0020 wins: the flag stays set until a full push succeeds.
- NB-0162: since MIS-0048, a broken loose ref that is none of the session's reaches `run`'s stderr only through the full push after a drive save, and no binary test shows it.
- NB-0164: `notebook::run` reads its drive with `drive_save_files` (save 0, for the readers rule), `drive_history`, then `drive_save_files` again, which walks the history a second time; `Store::drive_read` (exists since MIS-0048) does it in one walk.

After this mission a drive save that a refused or failed full push left behind reaches the authority at the next push `run` asks for (a heartbeat or the end), the session ref still moves at each push whatever the full push met, and `minifactory notebook` reads its drive through `drive_read` with unchanged output.

## Scope

**Out of scope.**
- The text and the timing of the push warning. A push that failed once still gives the one warning naming `minifactory sync` at the end of `run`, even when a later full push sent everything (`push_warning` and `finish` in `run.rs`, unchanged; `run.rs` is not in `touches`).
- A retry inside the end itself: when the push that fails is the last one `run` asks for (the end's or `finish`'s), nothing retries it; `sync` sends it, as the warning says. DEC-0020 asks a retry at the end of a failure before the end.
- `Store::push`, `Store::push_one` and every store file: unchanged. The closure given to `Pusher::spawn` in `Recorder::pusher` (`run.rs`) is unchanged, and so are the signatures of `Pusher::spawn`, `request`, `request_save`, `wait` and `finish`.
- Every other reader of two saves than `notebook` (`diff` was settled by MIS-0048).
- NB-0114 stays open.

**Accepted risks.**
- While another ref diverged on the authority, every push `run` asks for after an unsent save is a full push that the authority refuses, followed by the one-ref push: two pushes per heartbeat until the session ends. The cost is a refused push per heartbeat, off the poll loop; the session ref still moves, and the end's wait stays bounded by `LAST_PUSH`.
- With an authority that does not answer, the one-ref push after a failed full push doubles the time a push request occupies the thread. Bounded by `LAST_PUSH` at the end, as today.

**Review focus.**
- A failed full push that clears the flag, or a successful one that keeps it, so the push after it is the wrong kind (milestone 1).
- A failed full push not followed by the one-ref push, so the session ref stops moving on the authority while another ref diverged or a ref is broken (milestones 1 and 2).
- `wait` or `finish` returning between the failed full push and its one-ref push (milestone 1).
- A retry test that passes on the old code because the end save wrote a new commit and asked its own full push (milestone 2).
- `notebook` giving another error, or reaching another error first, for a refused role or a notebook never saved (milestone 3).

## Milestones

1. **The push thread keeps a save until a full push succeeds, tests first.** In `run/push.rs` (exists), when the push given `true` fails, the thread sets `saved` again, so the next push it starts, whatever asked for it, is full; when it succeeds, `saved` stays as the requests since its start left it. Right after a failed full push, in the same turn and with `running` still true, the thread calls the push once more with `false` (the session ref alone) and records its failure too; `wait` and `finish` therefore return only after both. A failed push given `false` changes nothing about the next one. Unit tests in `run/push/tests.rs`, with `Fake` (exists, its `failing` counts failures down), written first and failing before the code: a save request whose full push fails, then two plain requests, each made after `wait` returned, give the kinds `[true, false, true, false]` (the failed full push, its one-ref push, the retried full push, a plain push); a save request whose full push fails, then `finish`, give `[true, false, true]`; a plain request that fails, then a plain request, give `[false, false]`; after a failed full push `wait` returns with both pushes completed (`completed` is 2). Every existing test of `run/push/tests.rs` passes unchanged. Leaves the binary proof to milestone 2.

2. **`run` sends a refused save at the next heartbeat and at the end, tests first.** Three binary tests in `tests/cli/run_sessions.rs`, with `sessioned`, `restored`, `with_authority`, `NOTES` and `CONTENT` (exist), and an authority whose `pre-receive` hook refuses the first push that updates `refs/minifactory/drive-content/DRV-0001` and accepts every later push (a marker file outside the repository, written on the first refusal). (a) Agent with `AGENT_WRITE` of `NOTES`, `AGENT_SAVED` and `AGENT_AUTHORITY`: the saved file reads `NOTES` and `authority NOTES`, so the retried full push reached the authority while the agent ran; after `run`, the authority's `CONTENT` and session ref equal the local ones, and exactly one stderr line names `minifactory sync`. (b) The same authority with `heartbeat_seconds = 3600` (so no heartbeat comes), `AGENT_WRITE`, `AGENT_SAVED` without `AGENT_AUTHORITY`, and `AGENT_PAUSE` 3: the subjects of `CONTENT` are exactly `["DRV-0001: SES-0001 while running"]` (no end save asked its own push), and after `run` the authority's `CONTENT` and session ref equal the local ones. (c) NB-0162: a plain authority (`with_authority`), a loose ref `refs/minifactory/broken` whose file is no object id (as in `a_ref_that_cannot_be_read_does_not_stop_the_session_ref_reaching_the_authority` of `tests/cli/run_push.rs`), `AGENT_WRITE` and `AGENT_SAVED`: `run` exits 0, stderr is one line that names `refs/minifactory/broken` and `minifactory sync`, the authority holds no `CONTENT` and no broken ref, and its session ref equals the local one. (a) and (b) fail with `run/push.rs` as it was before milestone 1 and pass after; (c) passes both before and after, and fails if the one-ref push of milestone 1 is removed. The existing tests of `tests/cli/run_sessions.rs` and `tests/cli/run_push.rs` pass unchanged. If (a) or (b) needs a change outside `touches` to pass, stop and say so in the report.

3. **`notebook` reads its drive once through `drive_read`, tests first.** `notebook::run` reads through `Store::drive_read(id, role)` (exists in store `drive.rs`) only: `history().len()` is the save count and `files(count)` the files of the last save, with save 0 empty for a notebook never saved. Its errors go through the `failure` function of `notebook.rs` (exists) as today. Every text and JSON of `notebook` is unchanged. A binary test in `tests/cli/notebook.rs`, written first, with `with_notebook` (exists, two saves): the JSON of `minifactory notebook --all --json` (through `listed`) has `"save": 2` and no note `NB-0009`, which only the first save holds. It passes before and after the change and guards the count. Every existing test of `tests/cli/notebook.rs` passes unchanged, the refused role and the notebook never saved included.

## Checklist

- [ ] After a failed full push, the next push the thread starts is full, whether a heartbeat, a plain request or `finish` asked for it; after a successful one, the next plain request gives a plain push; a failed plain push leaves the next one plain. Shown by unit tests in `run/push/tests.rs` that fail before the change (milestone 1).
- [ ] A failed full push is followed at once by a push of the session ref alone, and `wait` returns only after both complete. Shown by unit tests in `run/push/tests.rs` (milestone 1).
- [ ] With an authority that refuses the first push of `DRV-0001`'s content and accepts later ones, `minifactory run` sends the drive save at the next heartbeat while the agent runs, and, with no heartbeat due and no new save, at the end; in both cases the authority's content and session refs equal the local ones after `run`. Shown by binary tests in `tests/cli/run_sessions.rs` that fail with the `run/push.rs` of before milestone 1 (milestone 2).
- [ ] With a broken loose ref that is none of the session's and a drive save, `minifactory run` prints one stderr line naming the ref and `minifactory sync`, sends neither the drive's content nor the broken ref, and the authority's session ref equals the local one. Shown by a binary test in `tests/cli/run_sessions.rs` (milestone 2).
- [ ] The existing tests of `run/push/tests.rs`, `tests/cli/run_sessions.rs` and `tests/cli/run_push.rs` pass unchanged (milestones 1 and 2).
- [ ] `grep -n "drive_history\|drive_save_files" crates/minifactory-cli/src/notebook.rs` prints nothing; `minifactory notebook --json` on a notebook of two saves gives `"save": 2` and the second save's notes, shown by a binary test in `tests/cli/notebook.rs`; the existing tests of `tests/cli/notebook.rs` pass unchanged (milestone 3).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0020 is the rule this mission restores: a failed push after a save is retried at the next heartbeat and at the end. MIS-0048's report and review explain why the flag is taken at the start of a push today and why the pushes after a session record send the session ref alone (NB-0084): that stays. `run/push.rs` is the thread milestone 1 changes. `tests/cli/run_sessions.rs` holds the helpers and the `pre-receive` pattern (`logged_authority`) milestone 2 reuses. `diff.rs` shows how MIS-0048 moved `diff` onto `drive_read`; `notebook` follows it.

**Choices made by the author.**
- NB-0163, the flag: kept until a full push succeeds, as the note's first option, because DEC-0020 is accepted and the human ruled it wins.
- The one-ref push after a failed full push: without it, a full push that keeps failing (another ref diverged, a broken ref) would make every later push full and refused, and the session ref would stop moving on the authority, undoing NB-0084. It lives in the thread, not in the closure of `run.rs`, so the unit tests see it and `run.rs` stays untouched.
- No change to the push warning (see Out of scope): what it says was true when it happened, and a reworded warning is a separate change of `run.rs`.
- Milestone 2 test (b) uses `heartbeat_seconds = 3600` so that only the end can retry, and checks the subjects of `CONTENT` so that the test cannot pass through an end save that writes a new commit (DEC-0004: a folder equal to its last save writes nothing).
- Milestone 2's red evidence: its tests are written after milestone 1's code, so run (a) and (b) with `crates/minifactory-cli/src/run/push.rs` restored from milestone 1's parent commit, then restore it; say the commands and the output in the report.

**Existing code to reuse.** `Fake`, `wait_started` and the `full` record in `run/push/tests.rs`; `sessioned`, `restored`, `with_authority`, `logged_authority`, `files_at`, `subjects`, `NOTES`, `CONTENT` in `tests/cli/run_sessions.rs`; `Setup::config` and `Setup::agent` in `tests/cli/run.rs` (not in `touches`: use, do not edit); `with_notebook`, `listed` and `notebook_as` in `tests/cli/notebook.rs`; `Store::drive_read` and `DriveRead` in the store. Do not edit `run.rs`, `tests/cli/run.rs`, `tests/cli/run_push.rs` or `tests/cli/common.rs`.

**Stop conditions.** Stop and say so in the report when:
- milestone 1 needs a change to the signature of `Pusher::spawn` or to `run.rs`;
- an existing test of `run/push/tests.rs`, `tests/cli/run_sessions.rs` or `tests/cli/run_push.rs` must change to pass;
- `notebook` cannot keep its output through `drive_read`.

**Notebook.** This mission settles NB-0162, NB-0163 and NB-0164. NB-0114 stays open.
