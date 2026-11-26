# MIS-0027 fix round 2

Brief: `fix-brief-2.md`, item 2.1. The reviewed head is `c110104`. Final commit `d7fec51`. The commands and outputs are in `notes/fixes/round-2/commands.md`.

## Item 2.1: a push in flight leaves no cleaned drive's content on the authority

**What was wrong.** Since fix round 1, `Store::push` sends the refs it read under the lock. A drive cleaned after that read still had its content in the snapshot. When the clean ran while the authority was processing the push, the content landed after the clean had deleted it. REPRO-C left the content on the authority.

**What changed (`4a1e3fc`), all in `crates/minifactory-store/src/transport.rs`.**
- `snapshot_refspecs` also returns the drives whose content ref the push sends.
- After the git push, `push` calls `delete_cleaned_sent`, whatever the push returned, because a push that failed may still have landed. That function:
  - takes the store lock again, so a clean in progress ends first;
  - keeps the sent contents whose drive is now cleaned here;
  - asks the authority which of them it holds, with `git ls-remote --refs`, matched to the exact names;
  - deletes those in one atomic push of `:<ref>` refspecs.
- When no sent content's drive is cleaned, nothing more is run, so a normal push costs nothing extra. When a drive is cleaned, the extra cost is one `ls-remote` and at most one deleting push.
- `run_git` now goes through `git_output`, which returns stdout for the `ls-remote`. `run_git`'s behaviour is unchanged.
- The other rules of the push stay as fix brief 1 states them. `sync` (`push_locked`) and `push_clean` are untouched.

**Tests, in `crates/minifactory-store/tests/store/sync.rs`.** The helpers come from `clean.rs` (done mission, drive saved, everything on the authority but the content) and are copied in for the done mission only. Each test pushes on a thread, then runs `clean_drive(id, at, Some("origin"))` during the window. It asserts the push was still running at that point. After the push returns, it checks that the authority's drive ref equals the local one (the `Cleaned` event is there) and that the authority has no content ref.

| Test | Window | At `c110104` | At `d7fec51` |
| --- | --- | --- | --- |
| `a_clean_while_the_authority_receives_a_push_leaves_no_content_there` (REPRO-C, `f46f914`) | `pre-receive` sleeps 3 s on the first push, after reading the commands | fails: content `d2dddd1f…` on the authority | passes |
| `a_clean_before_the_authority_answers_a_push_leaves_no_content_there` (`f46f914`) | the clone's `remote.origin.receivepack` sleeps 3 s before `git-receive-pack`, before the advertisement | passes: the push is refused as a whole. Kept as the brief's guard | passes |
| `a_clean_after_a_push_landed_and_before_it_returns_is_not_undone_nor_repeated` (`d7fec51`) | `post-receive` sleeps 3 s: the content is on the authority, and the pusher waits for the hook | passes: the clean's own `push_clean` deletes it | passes, and the push returns `Ok` |

The third test is a sibling the brief's Expected names ("after it landed"). I wrote it after the code, as a guard: a version that deleted without asking the authority would fail there on a ref that is already gone.

**Siblings checked.**
- **Before the push reached the authority, while the authority processes it, after it landed:** the three tests above.
- **A clean with no authority (`clean_drive(.., None)`):** the content stays on the authority until a push. The snapshot leaves out a cleaned drive's content, which is unchanged, and the `clean.rs` tests pass five times.
- **A drive cleaned before the push read its refs:** its content is left out of the snapshot, as before. `clean.rs` covers this.

**Side effects checked.**
- **Callers of `run_git`** (`sync`, `fetch`, `push_clean`): unchanged behaviour, and the store suite passes (155).
- **A push with nothing to send:** returns before any of this, and `a_push_with_nothing_to_send_succeeds_and_moves_nothing` passes.
- **`run` end-to-end tests:** 5 runs of 5. `run` only reaches the new path when a human cleans during a session.
- **Lock:** the second lock is held only for a local read, plus the `ls-remote` and the deleting push when a sent content's drive is cleaned. That is the same lock `clean_drive` holds through its own `push_clean`.

## Decisions

- I ask the authority with `ls-remote` before deleting, instead of trusting the push's result. If the clean ran after the push landed, the clean's own `push_clean` has already deleted the content, and deleting a ref the remote lacks makes git fail. If the push failed, nothing of it landed, but its result is not proof of that.
- When the deletion fails, its error is returned, ahead of the push's own result: it says the authority may hold cleaned content. When the deletion succeeds, the push's own result is returned.

## Commands on `d7fec51`

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 101, CLI end-to-end 262 passed and 1 ignored, model 236, store 0 and 155, doc tests 0, 1, 2 |
| `cargo test -p minifactory-store --test store -- sync:: clean::`, 5 runs | 26 passed each run |
| `cargo test -p minifactory-cli --test cli run`, 5 runs | 78 passed, 1 ignored each run |

## Commits since the reviewed head

- `a7c6fdc` MIS-0027 review 2: not valid, fix brief 2 (merged)
- `f46f914` fix round 2 tests: REPRO-C and the guard before the authority answers
- `4a1e3fc` fix round 2: a push deletes on the authority the content of a drive cleaned while it flew
- `d7fec51` fix round 2 tests: the guard after the push landed
- this commit: fix-round-2.md and notes

## Not done

- **Review 2, note 1** (the git push that `run` abandons at exit, landing after a clean): a non-goal of the brief. It stays for the notebook as the reviewer wrote it.
- **NB-0074:** untouched.

## Notebook candidates

- When `delete_cleaned_sent` cannot reach the authority (`ls-remote` or the deleting push fails), `Store::push` returns that error. In `run` this is one more push warning, and the content may stay on the authority until a later push of this clone reaches it. A later push does not delete it, because the snapshot leaves the cleaned content out and `delete_cleaned_sent` only looks at contents it sent. Only `sync` after a fetch does (`push_locked` with `after_fetch`). File `crates/minifactory-store/src/transport.rs`, commit `4a1e3fc`. This is the same remedy NB-0074 proposes for `push_clean`.
