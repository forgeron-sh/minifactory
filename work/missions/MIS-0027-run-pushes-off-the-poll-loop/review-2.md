# MIS-0027 review 2

Reviewed head: `c110104` on `claude/mis-0027-run-push`, after fix round 1. The standard is `fix-brief-1.md` plus the mission's checklist. The fix diff is `de71a66..c110104`; the merge `ebfdbf3` brings in no code. Lane `full`.

Review finished 2026-11-26 08:55 UTC.

## Verdict: not valid

Both items of fix brief 1 are `fixed`. One blocking finding, introduced by the fix diff.

**Finding 1: a clean that overlaps a push leaves the cleaned content on the authority.** Fix brief 1, item 1.1, Expected: "The rules of today's push are unchanged: atomic, forward only, compare-and-swap against the advertised value, nothing sent when there is no ref, cleaned content never sent." `Store::push` now reads the refs under the lock, then releases the lock and sends those values. `drive clean` can now take the lock while the push is still in flight. When the drive's content ref is not on the authority yet, the clean's `push_clean` has nothing to delete there (its fetch did not see it), and the push lands afterwards and creates it. `drive clean` reports success, and the authority holds the cleaned content:

```
at c110104:
REPRO-C clean: Ok(Some(Head(..))); slow push: Ok(())
REPRO-C here: content None; authority: drive cleaned true, content Some("14a56d7a…") (saved head 14a56d7a…)
at 5ca0259 (old push, same test): authority content None
```

The reproduction is `notes/review-2/repro-c.rs`, appended to `tests/store/clean.rs` in a scratch worktree. The authority's `pre-receive` hook sleeps 3 s on the first push, which stands for a slow authority. Another clone that fetches drops the content (`dropped: [drive-content/DRV-0001]`), and the next `sync` of the cleaning clone deletes it on the authority. Until then the authority keeps content DEC-0014 says is gone. Who produces it: a human runs `minifactory drive clean` while a `run` session in the same repository pushes to a slow authority, and the cleaned drive holds a save that has not reached the authority yet (for example the end save of a session whose last push `run` gave up on, which is the mission's own accepted risk). Two commands of one repository running at once is normal use. Before the fix the clean waited for the lock (or failed on the lock left behind), so this path did not exist.

It is close to NB-0074 (another clone pushes the content between the clean's fetch and its push), which a reviewer judged "late, not broken". This path is new, comes from the fix diff, and its fix fits in `Store::push`, so it blocks. Fix brief 2 has one item.

**Chores:** none.

## Fix brief 1, item by item

| Item | Proof of done | Result at `c110104` |
| --- | --- | --- |
| 1.1 A push holds the store lock only to read the refs | `sync::a_write_does_not_wait_for_a_push_in_progress` | passes; fails at `5ca0259` (tests before code): `panicked at sync.rs:369` |
| | `sync::a_push_sends_the_refs_as_they_were_when_it_began` | passes; also passes at `5ca0259`, as the fixer says: the old lock kept the write out. It guards the snapshot rule and can fail if a push reads the refs after it releases the lock |
| | `run_sessions::the_end_save_is_made_while_a_long_push_runs` (REPRO-A, no lock left, `sync` after) | passes; fails at `5ca0259`: content subjects `[]` |
| | Review 1's REPRO-A, `notes/review-1/repro.rs`, re-run | `took 12.04s code 3`, subjects `["DRV-0001: SES-0001 at its end"]`, one warning naming `minifactory sync` |
| | `sync` unchanged | `exchange` and `push_locked` unchanged in the diff |
| | Rules of the push unchanged | atomic, no `+`, compare-and-swap, nothing sent with no ref: hold (store tests). Cleaned content never sent: **not fixed in all cases**, finding 1 |
| 1.2 A drive save does not wait for the pusher | `run_sessions::a_folder_is_saved_while_running_whatever_the_pusher_does` | passes; fails at `5ca0259`: listing `""` |
| | Review 1's REPRO-B re-run | listing `"milestones/MIL-0001/notes.md\n"`, subjects `["DRV-0001: SES-0001 while running"]` |

Item 1.1 is `fixed` for what it asked: the end save, the lock left behind, writes during a push. Finding 1 is a new defect inside its diff, not a failure of the item's proofs. Item 1.2 is `fixed`. Review 1's note 1 (lock left behind) is settled, shown by the REPRO-A test's lock and `sync` assertions.

## Commands

At `c110104`. Outputs in `notes/review-2/`.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 101, CLI end-to-end 262 passed and 1 ignored, model 236, store 0 and 152, doc tests 0, 1, 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run`, 5 runs | 78 passed, 1 ignored each; 64.3, 64.5, 62.7, 63.2, 62.8 s |
| `cargo test -p minifactory-store --test store sync::`, 5 runs | 10 passed each; 6.1 to 6.2 s |
| The four new tests at `5ca0259`, own target dir | 3 fail, 1 passes (the snapshot guard, above) |
| Review 1's REPRO-A and REPRO-B at `c110104` | both pass, `notes/review-2/repro-ab-at-c110104.txt` |
| REPRO-C at `c110104` and at `5ca0259` | fails at `c110104`, passes at `5ca0259` |

## Checklist

Review 1 accepted every line at `661a838`. The fix diff changes `run.rs` (`scan`, a warning, a comment), `push.rs` (an `expect` on `busy`), and `Store::push`. The lines it reaches:

| Line | Covering test | Holds |
| --- | --- | --- |
| Pusher unit behaviour | `run/push/tests.rs`, unchanged; `busy` kept for `a_request_returns_at_once_while_a_push_sleeps` | yes |
| TERM within 3 s, INT within 1 s, 60 s push exits within 15 s with one warning | `run_push.rs`, unchanged, five runs green | yes |
| Reachable authority, end last | `run_push.rs`, unchanged | yes |
| Preserved behaviour of `run`, `run_sessions`, `run_questions`, drive saves | existing tests unchanged and green; `run_sessions.rs` only gains two tests | yes |
| fmt, clippy, tests, five runs | above | yes |

## What I tried to break

- **Cleaned content sent by a push in flight** (DEC-0014, brief line "cleaned content never sent"): finding 1.
- **A stale snapshot moving a ref back on the authority**: the refspecs have no `+`, and the remote compares and swaps, so a snapshot older than the authority is refused as a whole. Covered by `a_push_over_a_stale_head_is_refused_as_a_whole`, green. No attempt moved a ref back.
- **A clean whose content was already on the authority, then saved again before the slow push**: read only. The push sends `old→new` for the content ref, the clean deletes it first, and the remote's compare-and-swap refuses the whole push. Not reproduced; only the "never pushed" case leaks.
- **Symbolic refs**: the fixer met and fixed this (`follow_to_object`); the four store tests that push one pass.

## Process checks

- Commits since `661a838`: `f28f523` (review 1), `de71a66` and earlier on the human's branch (ruling, widened mission, brief), merge `ebfdbf3`, `5ca0259` (tests), `cb3676b` (code), `c110104` (report).
- Tests before code: `5ca0259` compiles alone and its three new failing tests fail there.
- `touches`: the fix commits change `run.rs`, `run/push.rs`, `tests/cli/run_sessions.rs`, `minifactory-store/src/transport.rs` (`push` and a new private `snapshot_refspecs` only) and `tests/store/sync.rs`, all inside the widened `touches` and the brief's scopes.
- No assertion weakened: the test diff only appends; no removed `assert` line.
- No dependency added: no `Cargo.toml` or `Cargo.lock` change.
- `#[cfg_attr(not(test), expect(dead_code, reason = …))]` on `Pusher::busy`: `expect`, not `allow`, with a reason, as `CLAUDE.md` asks.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 review 2, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "c110104"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

When `run` gives up on its last push and exits, the `git push` process it started goes on. Since `cb3676b` it sends the refs it read at its start, and no lock is left. If a human cleans a drive in that window and the drive's content had not reached the authority, the abandoned process creates the content there after the clean reported success, as in finding 1 of review 2. A fix inside `Store::push` cannot cover it, since the thread that would check after the push ends with `run`. The mission's accepted risk says the abandoned process "may finish or fail on its own"; read literally, it does not cover a leak of cleaned content. The human decides whether it does.

Either accept it under the mission's risk, or a store mission that makes `push_clean` delete the content on the authority whether or not its fetch saw it (as NB-0074 proposes); small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 fix round 1, notebook candidate 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "cb3676b"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`Store::push` now fails before sending anything when a ref under `refs/minifactory/` cannot be read while it lists them. Before, git reported that ref during the push. The error still reaches `run`'s warning, but its text differs from `sync`'s for the same ref. No test covers it.

A test with a broken loose ref under `refs/minifactory/`, pushed by `run`; small.
```

## Notebook upkeep

- Review 1, note 1 (lock left by an abandoned push): settled by `cb3676b`, shown by `the_end_save_is_made_while_a_long_push_runs`. File it as `fixed` if it was filed.
- Review 1, note 2 (writes outside a `Writer`): stays open, as the fixer says.
- NB-0074: still `open`. Finding 1 is a second path to the same outcome; the remedy NB-0074 proposes would cover both, including the abandoned-process variant above.
- NB-0084: still `open`; unchanged by the fix (the push still sends every ref).
- NB-0040: still `open`; an empty clone's push still runs no git.
- NB-0083, NB-0089, NB-0092: `fixed` as review 1 proposed, once the mission is valid.
- NB-0012, NB-0015, NB-0016, NB-0027, NB-0042: untouched by the fix; still `open`.
