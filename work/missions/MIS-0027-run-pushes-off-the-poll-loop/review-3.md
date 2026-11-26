# MIS-0027 review 3

Reviewed head: `8e83485` on `claude/mis-0027-run-push`, after fix round 2. The standard is `fix-brief-2.md` plus the mission's checklist. The fix diff is `c110104..8e83485`; it holds the merge of review 2 (`a7c6fdc`, no code), `f46f914` (tests), `4a1e3fc` (code), `d7fec51` (test) and `8e83485` (report). Lane `full`.

Review finished 2026-11-26.

## Verdict: valid

Item 2.1 is `fixed`. No blocking finding in the fix diff.

**Chores:** none.

## Fix brief 2, item by item

| Item | Proof of done | Result at `8e83485` |
| --- | --- | --- |
| 2.1 A push in flight leaves no cleaned drive's content on the authority | `sync::a_clean_while_the_authority_receives_a_push_leaves_no_content_there` (REPRO-C as a test) | passes; fails at `c110104` with the fix's tests in place: `assertion left == right failed: cleaned content on the authority (Ok(()))` |
| | `sync::a_clean_before_the_authority_answers_a_push_leaves_no_content_there` (guard, wait in `receivepack`) | passes; also passes at `c110104`, as the brief expected |
| | `sync::a_clean_after_a_push_landed_and_before_it_returns_is_not_undone_nor_repeated` (sibling "after it landed") | passes; also passes at `c110104` (the clean's own `push_clean` deletes it). Guards against a deletion that does not ask the authority first |
| | Review 2's REPRO-C, `notes/review-2/repro-c.rs`, appended to `tests/store/clean.rs` in a scratch worktree | `authority: drive cleaned true, content None`; at `c110104` it was `content Some("14a56d7a…")` |
| | `sync` unchanged | `push_locked`, `exchange` and `push_clean` are not in the diff |
| | Other rules of the push (atomic, no `+`, compare-and-swap, nothing sent with no ref, cleaned content left out of the snapshot) | unchanged in the diff; store suite green |

Each test asserts the push was still running when the clean ran (`!pushing.is_finished()`), so none passes by missing its window.

## Commands

At `8e83485`. Outputs in `notes/review-3/`.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 101, CLI end-to-end 262 passed and 1 ignored, model 236, store 0 and 155, doc tests 0, 1, 2; 0 failed |
| `cargo test -p minifactory-store --test store -- sync:: clean::`, 5 runs | 26 passed each; 8.5 to 8.6 s |
| `cargo test -p minifactory-cli --test cli run`, 5 runs | 78 passed, 1 ignored each; 62.4 to 63.5 s |
| REPRO-C at `8e83485` | authority content `None` (`repro-c-at-8e83485.txt`) |
| The three new tests at `c110104` (code of `c110104`, `sync.rs` of `d7fec51`) | 1 fails (REPRO-C), 2 pass (`tests-at-c110104.txt`) |

## Checklist

Reviews 1 and 2 accepted every line. The fix diff touches only `Store::push` and its private helpers, plus `tests/store/sync.rs`. `run` reaches the new path only when a drive is cleaned while one of its pushes is in flight. The `run` end-to-end tests (TERM, INT, 60 s push, reachable authority, end save, sessions) pass five times out of five, unchanged.

## What I tried to break

- **A clean with no authority (`clean_drive(.., None)`) during the slow push**: REPRO-C with `None`, `attempt-local-clean.txt`. After the push the authority has no content; `delete_cleaned_sent` deleted it, since the drive is cleaned locally. Held.
- **The `ls-remote` pattern matching a longer ref name** (`DRV-0001` against `DRV-00010`): read only. `ls-remote` patterns match the tail of a name at a `/`, and the code keeps only exact names. Held.
- **Lock order**: `delete_cleaned_sent` takes the store lock after the git push has ended, in `push`'s caller thread; `sync` calls `push_locked`, not `push`, so no path takes it twice. A clean in progress ends first, then its deletion is seen by `ls-remote`, which the third test shows.
- **A normal push**: `contents` holds no cleaned drive, the function returns before any git command; `a_push_with_nothing_to_send_succeeds_and_moves_nothing` and the `run` tests are green.

## Process checks

- Commits since `c110104`: `a7c6fdc` (review 2, merged), `f46f914` (tests), `4a1e3fc` (code), `d7fec51` (test written after the code, as a guard, as the fixer says), `8e83485` (report and notes).
- Tests before code: `f46f914` precedes `4a1e3fc`, and its REPRO-C test fails at `c110104`.
- Scope: `transport.rs` (`push`, `snapshot_refspecs`, new `delete_cleaned_sent` and `git_output`; `run_git` now delegates to `git_output` with the same behaviour) and `tests/store/sync.rs`. Inside the brief's scope and `touches`. `clean.rs` untouched; its helpers are copied into `sync.rs`.
- No assertion weakened: the test diff removes no line.
- No dependency added.
- No unwrap, panic or `let _ =` outside tests in the diff.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 fix round 2, notebook candidate 1; review 3"
file = "crates/minifactory-store/src/transport.rs"
commit = "4a1e3fc"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

When `delete_cleaned_sent` cannot reach the authority (its `ls-remote` or deleting push fails), `Store::push` returns that error, ahead of the push's own result, and the cleaned content may stay on the authority. A later `Store::push` does not delete it: the snapshot leaves the cleaned content out, and `delete_cleaned_sent` only looks at contents that push sent. Only `sync` after a fetch does. In `run` this is one more push warning. When both the push and the deletion fail, the warning shows the deletion's error, not the push's.

The remedy NB-0074 proposes (`push_clean` deletes the content on the authority whether or not its fetch saw it) would not cover this either; a store mission that has `Store::push` also delete the authority's contents of locally cleaned drives would. Small.
```

## Notebook upkeep

- Review 2, finding 1 (cleaned content landed by a push in flight): `fixed` by `4a1e3fc`, shown by `sync::a_clean_while_the_authority_receives_a_push_leaves_no_content_there`.
- Review 2, note 1 (the git push `run` abandons at exit): a non-goal of this round; stays `open` as review 2 wrote it.
- Review 2, note 2 (an unreadable ref fails `Store::push` before sending): unchanged by the fix; stays `open`.
- NB-0074: still `open`; untouched.
- NB-0083, NB-0089, NB-0092: `fixed` now that the mission is valid, as review 1 proposed.
- NB-0012, NB-0015, NB-0016, NB-0027, NB-0040, NB-0042, NB-0084: untouched by the fix; still `open`.
