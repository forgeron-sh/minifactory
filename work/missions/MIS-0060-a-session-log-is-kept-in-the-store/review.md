# Review of MIS-0060, round 1

- Reviewed head: `9add8cd` (base `cf222b4`), lane full.
- Verdict: **valid**. No blocking finding, no chore.
- One mission line is false as written (the log is kept after the end, not before). I judge it justified by DEC-0034, which the mission also lists as decided; the human may want to settle it (note 1).

## Commands at the reviewed head

- `cargo fmt --all -- --check`: no change.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace --no-fail-fast`: 378 + 600 (1 ignored) + 283 + 285 + 1 + 2 passed, 0 failed. Same counts as the report.
- `TERM=dumb cargo test --workspace`: one failure, `cli/errors.rs::the_human_form_paints_the_failure_in_the_danger_colour` (no colour escape with `TERM=dumb`). That file is not in the mission's diff; the test passes with the default `TERM` (note 4). Nothing of MIS-0060 fails with `TERM=dumb`.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| M1 ref `refs/minifactory/logs/<SES-ID>`, one blob, no parent, lock, actor line, second write refused, absent ref | `store/logs.rs` (8 tests: write and read back incl. non-UTF-8, empty, second write refused and ref unchanged, absent ref, actor for three roles, stale lock stops the write, push then fetch, misnamed refs refused) | read; all pass |
| M2 ref holds the file's bytes at exit 0, non-zero, timeout 124 | `cli/run.rs` log tests (exit 0, 3, 124) | pass |
| M2 no file or empty file: no ref, no error | `cli/run.rs` (no output, file deleted by the agent) | pass |
| M2 failure: one warning naming the session and the command, exit code unchanged | `cli/run.rs` refused-write test (exit 0 and 3) | pass |
| M2 "after `capture.finish()` and before the end is recorded" | none, and false at head: the log is kept after the end (note 1) | deviation, judged below |
| M2 push at the end sends the ref (authority) | `cli/run.rs::the_push_at_the_end_of_the_session_sends_its_log` | pass |
| M3 file first, else ref, else "no log"; `-f` on ref only; `--json` `source` | `cli/logs.rs` (store read, file wins, `-f`, `--json` source, neither) | pass |
| M3 a clone that ran `sync` reads a log run in another clone | `cli/logs.rs::a_clone_that_synced_reads_the_log_of_a_session_run_in_another_clone` (asserts exit 1 before `sync`, then `source: store`) | pass |
| M4 guide paragraph | read of `docs/getting-started.md`: kept in the store, sent by `sync`, a secret reaches the authority | ok |
| No test writes large output to the runner's stdout or stderr | read of the added tests: no `println!`/`eprintln!` of output, no inherited stdio, no large writes; logs go to files and refs | ok |
| fmt, clippy, tests, `report.md` | above | ok |

## The points the coder asked me to judge

1. **Log kept after the end, not before.** The reason holds: DEC-0034 (listed as decided) says the end of a session never waits for the lock, and `write_log` takes it (DEC-0039 says so too). I read the commits: `c08e53a` kept it before the end and `7e32940` moved it after, the lock test being the reason. Judged justified: the mission's order cannot hold with its own two decided decisions. Can a reader see a session ended with its log not yet kept? **Yes.** I reproduced it at head: with a ref diverged at the authority, the authority holds `SES-0001` ended and no `logs/SES-0001`. The same window exists in the normal case between the end's push and the full push, on any other clone that syncs in between, and for good if `run` is killed after the end and before `keep_log`. Nothing in the repository reads "ended" as "log is there": `logs` falls back to "no log", as today. The local file is read first, so the machine that ran the session is never affected. Note 1.
2. **No `Named::Log`.** Accepted. `sync.rs` is outside `touches`; `layout::log_session` plus the fetch change in `transport.rs` do the work, and `tests/store/logs.rs` covers the misnamed refs. Note 3.
3. **The end-of-session push becomes full when a log is kept.** It widens what the session sends. `push_one` sends the session's ref alone; the full push sends every ref under `refs/minifactory/` of the clone (other missions, unsynced work, other logs), as a drive save already does. The destination is the same authority and `sync` would send the same refs, so nothing new leaves the authority's reach. But it brings back what NB-0084 (fixed) removed: with any ref diverged from the authority, the atomic full push fails as a whole. I reproduced it: authority holding another commit on `logs/SES-0099`, local another; `run` exits 0 with one warning (`git push refused … non-fast-forward … atomic push failed`), the authority gets the session's end (the earlier plain push) and not the log; `sync` is named as the way to send it. This breaks no mission line: the ref is sent when the authority is in step, and a failure is one warning. Note 2.
4. **`--json` `path` is null for a stored log.** Accepted: the key stays, the guide says so in the `logs` row.

## What I tried to break

- **Diverged ref at the authority** (above): exit 0, one warning, log not sent, session end sent.
- **Second clone**: the covering test fails before `sync` (exit 1) and passes after, so it can fail.
- **`-f` on a store-only log**: covered by the `-f` test; prints the last lines and exits 0.
- **Log ref with a non-log commit** from a fetch: read of `read_log` only, not run: it returns a corrupt-ref error (`holds no SES-….log`) and `logs` turns it into a failure, so no panic is expected.
- Old code: the new store tests and the CLI tests need `Store::write_log` and `read_log`, which do not exist at `cf222b4`, so they fail to compile there. I could not run them against the old binary separately; the test that matters for the order, `run_records_heartbeats_and_its_end_while_another_process_holds_the_lock`, failed with the log first (coder's account in `report.md`) and passes at head.
- The lock tests (`while_another_process_holds_the_lock`, store `lock::`) were part of the full run; they passed.

## Process

- Tests before code: milestones 2 to 4 yes (`803ec45` holds tests only, before `c08e53a`). Milestone 1 only in part: its two "tests" commits (`9146b34`, `4ca167b`) also hold the store code they test (`layout.rs`, `lib.rs`, `log.rs`); only the fetch change in `transport.rs` (`9fcc144`) comes after its tests. Process finding, not one of the four blocking tests. I did not build each tests commit alone.
- Every changed file is inside `touches` (plus `report.md`). No dependency added. No existing assertion weakened: the test diffs only add lines.
- No `unwrap`, `panic` or `let _ =` in the added source. The match in `fetch` replaces the `Named` wildcard-free match by an `Option<Named>` match with `None` joined to `Content`: all variants still answer; the comment says why.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0060 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "9add8cd"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The mission asked for the log to be kept before the end of the session is recorded; `Recorder::end` keeps it after, so a reader, on this machine or on another clone, can see a session ended with no log yet, and for good if `run` is killed in between. Reproduced with a diverged ref at the authority: `SES-0001` ended, no `logs/SES-0001`. DEC-0034 and DEC-0039 together forbid the mission's order (the write takes the lock, the end never waits for it), so the mission line is the one that is wrong.

A human decision: either amend the mission wording, or let `write_log` skip the lock for its one new ref, as `append` does, which needs a change to DEC-0039 and a new decision. About one small decision.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0060 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "9add8cd"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

When a log is kept, the end of the session asks for a full push (`push_save`), which sends every ref under `refs/minifactory/` in one atomic push. Any ref diverged from the authority makes it fail as a whole, which NB-0084 (fixed) removed for the session's own records. Reproduced: a ref diverged on `logs/SES-0099`, `run` exits 0 with one push warning, the authority holds the session's end but not its log. Not blocking: the failure is one warning, `sync` sends the rest, and the mission asks only that the push send the ref. A cheap fix.

A later mission adds a push of the session's ref and its log ref together (`push_one` takes more than one ref, in `transport.rs`), and a test with a diverged ref. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0060 review 1, note 3"
file = "crates/minifactory-store/src/layout.rs"
commit = "9add8cd"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Named` has no log variant because `sync.rs` matches it without `_` and was outside `touches`. `layout::log_session` stands beside it, so a caller of `named` treats a log as a ref it does not know, and `sync` reports a diverged log ref in its generic form with no fix line.

A later mission that touches `sync.rs` adds the `Named::Log` variant and the fix line for a diverged log. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0060 review 1, note 4"
file = "crates/minifactory-cli/tests/cli/errors.rs"
commit = "9add8cd"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`errors::the_human_form_paints_the_failure_in_the_danger_colour` fails when the test runner runs with `TERM=dumb` (`cargo test --workspace` at `9add8cd`: 599 passed, 1 failed), and passes with the default `TERM`. The file is not touched by MIS-0060 (it comes from MIS-0062), so this is not a finding against it.

A later mission makes the test set its own environment (`TERM`, `NO_COLOR`) as the `NO_COLOR` test next to it does. Cheap.
```

## Notebook upkeep

- NB-0084 (status `fixed`, `run` pushes every ref): the fix holds for heartbeats and for the end record, but the end of a session that keeps a log is a full push again. Stay `fixed`; note 2 above records the return.
- NB-0027 (`fixed`): unchanged by this mission.
