# MIS-0005 fix round 3

I am the coder of MIS-0005. This round works the blocking finding of review 3, at `ea80681` (`review-3.md` on `claude/mis-0005-review-3`), and its non-blocking note on blobs, trees and tags. I worked on `claude/mis-0005-store-hardening`. Findings 2 to 10 of review 1 and the other notes of reviews 2 and 3 are not touched. The tests commit comes first, then the code commit, then this report.

## What was wrong

Round 2 decided "another entity" by identity. A commit whose snapshot names no entity at all still counted as the ref's own entity, tampered: a counter's commit, a commit of code, or a commit without `event.json`.

- **Every board failed.** `fetch` stored such a ref under `fixes/`, as milestone 4 allows. But `read_board` reads every fix ref of the repository, so it stopped on that ref, and every board failed in every clone that held it.
- **The pushing clone could no longer fetch.** It hit its own local symbolic ref in `head_of` and stopped.
- **Listings failed.** Review 3 also noted that round 2 made `list` read each ref's commit and give up on any error that was not about content. A ref at a blob, a tree or an annotated tag then made the whole listing of its type fail.

## What changed

**One classification.** `Store::holds` says what a ref under an entity's name points at. It first reads the object's kind, so a non-commit is a classification and not a git error. There are four answers:

- **Own:** a commit whose snapshot is the ref's own entity, valid or not.
- **Other:** a commit whose snapshot is another entity, by identity as in round 2.
- **NoSnapshot:** a commit with no `event.json` or `state.json`, or whose state names no entity.
- **NotACommit:** a blob, a tree or a tag.

**`list`** returns refs of the last two kinds among its strays, with a new reason, `StrayReason::Unreadable`, just as it returns another entity's commit as `OtherEntity`. `read_board` takes its fix items from `list`, so it never reads such a ref, and no listing fails on a blob, tree or tag.

**`fetch`** refuses another entity and a non-commit, reported in `refused`. It still stores a commit with no snapshot: that is a bad commit under an entity's name, and milestone 4 says to store it and report it. `verify` then reports it in `tampered`. A local ref that `fetch` cannot read, such as the symbolic ref of the clone that pushed it, is reported in `refused` as `Symbolic` and skipped, and the fetch goes on with the other refs. That clone fetches and pushes as before.

## What the board of its own mission shows

**A fix ref like `fixes/FIX-0006 -> counters/fixes`** names no mission, so no board claims it. It is not part of any board, and every board reads as it did before the ref appeared. The ref shows up in the fix listing's strays, and in `tampered` after a fetch that stored it.

**A fix item of a real mission whose own commit becomes unreadable** is different. For example, FIX-0001 moved by hand to the counter's commit. I checked this case with a throwaway test I did not commit:

- The fix listing returns no identifiers, and FIX-0001 among its strays as `Unreadable`.
- `read_board(MIS-0001)` fails with `Board(Flow(EmptyRound { mission: MIS-0001, round: 1 }))`. MIS-0001 is in round 1, and its only item can no longer be read, so the round looks empty. The board says what is wrong with it, and it stops only its own mission.
- `read_board(MIS-0002)` reads.

## Tests, and how they fail on `ea80681`

There are four new tests in `crates/minifactory-store/tests/store/names.rs`. The setup is the one from round 2: two boards, MIS-0002 without any fix item, and a decision. The refs are `fixes/FIX-0006 -> refs/minifactory/counters/fixes` and `fixes/FIX-0007 -> refs/heads/codebranch`, a commit of code outside `refs/minifactory/`.

- `fix_refs_to_a_counter_or_a_branch_on_the_authority_do_not_stop_a_board_from_reading`: the symbolic refs are on the authority. A second clone fetches. Both refs are reported, both boards and the decision read as in the writer, and the fix listing holds FIX-0001 with both refs among its strays. The writer then fetches them too, with the same assertions, and pushes.
- `fix_refs_to_a_counter_or_a_branch_pushed_by_a_clone_do_not_stop_a_board_from_reading`: a clone holds the symbolic refs. It reads every board, pushes, fetches and pushes again. A second clone then fetches, with the same assertions there.
- `fix_refs_to_a_counter_or_a_branch_stored_by_hand_do_not_stop_a_board_from_reading`: the refs are written as direct refs in a clone, which reads, pushes, fetches and pushes again. A second clone then fetches, with the same assertions.
- `refs_at_a_blob_a_tree_or_a_tag_do_not_stop_a_listing_or_a_board`: a blob under `fixes/`, a tree under `missions/` and an annotated tag under `decisions/`, written by hand. The fix, mission and decision listings hold their real entities with these refs among their strays. Every board reads. The clone pushes and fetches, and a second clone's fetch reports all three and reads every board.

I checked them on `ea80681` in a git worktree outside the repository, with its own `CARGO_TARGET_DIR`. I added only the new `names.rs` and the `Unreadable` variant. All four fail:

- **on the authority:** at the first board read, `Corrupt { fixes/FIX-0006: <commit> has no event.json }`;
- **pushed by a clone:** at the pushing clone's own `fetch`, `Corrupt { fixes/FIX-0006: is a symbolic ref }`;
- **stored by hand:** at the first board read, the same `has no event.json` error;
- **blob, tree or tag:** at the first board read, a `Git` error "supposed to be of kind commit, but was kind blob".

The eight earlier tests of `names.rs` pass there. No existing test or assertion changed. I ran `cargo fmt` before the tests commit, and the code commit touches only `read.rs` and `transport.rs`.

## What I decided

- **A commit with no snapshot is stored by `fetch`, while a non-commit is refused.** The brief asks that the first stay stored and reported as tampered. A ref at a blob, a tree or a tag cannot be an entity's history at all: storing it would make `leads_to` and `verify` fail with a git error on every later fetch, so `fetch` refuses it.
- **An entity's own commit whose state no longer parses is also `Unreadable`.** It leaves its listing, so its own mission's board reports the gap, as shown above, and the other boards read. It is still a ref of that entity. `read` of it still fails as before, and `verify` reports it.
- **Counters are not classified.** A counter ref at a non-commit still makes a fetch that moves it fail. That is outside the boards, and outside this round.
- **Review 3's note on cost stands.** `read_board` reads each fix commit twice, once in `list` and once in `read`. Round 2's report said otherwise, and review 3 was right. Reading each commit once would mean `list` returning snapshots, which is a larger change than the finding.

## Commands

- `cargo fmt --all -- --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: model 141 passed; store 71 passed (67 before this round plus 4); store doc tests 1 + 2 passed; nothing failed or ignored.
- `cargo test -p minifactory-store --test store`, twice more in a row: 71 passed each time, in 101 s and 100 s.
