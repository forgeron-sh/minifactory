# MIS-0122 review 2

Reviewer: fresh agent, branch `mis-0122`, head `70dc755`. The standard is `fix-brief-1.md`, applied to the fix diff `47fd95a..70dc755`.

## Verdict

**not valid, needs a human.** Both items of the brief are fixed. One new blocking finding, in the fix diff: the fix edits a file outside `touches`. The fix's design needs that file, so the human decides. No fix brief.

### Blocking finding 1: the fix edits `crates/minifactory-cli/src/overview.rs`, outside `touches`

- **Rule:** CLAUDE.md says "Stay inside the mission's touches. Needing a file outside them is a reason to stop."
- **What changed:** `overview_loop` gained a parameter for the place of `agent.toml`. So its caller in `overview.rs` (`screen`) was edited, two added lines: `let agent = projects::path_of(crate::run::CONFIG)…` and `&agent,`.
- **Where:** the change is in the tests commit `8324199` and stays at head (`git diff --stat 47fd95a 70dc755` lists `crates/minifactory-cli/src/overview.rs | 2 +`).
- **Reported:** `fix-round-1.md` mentions the other callers but does not say the file is outside `touches`.
- **Why the human decides:** the change itself is right and minimal. An in-`touches` alternative exists: `screen.rs` could resolve the path itself. But then the tests could no longer pass a temporary `agent.toml` without changing the process environment, which is worse.
- **The human's choices:** widen `touches` to `overview.rs`, accepting these two lines as they are (then the mission is valid with no further round), or send it back with that alternative.

### Chores

None.

## Fix brief items

| Item | Verdict | Proof |
| --- | --- | --- |
| 1.1 Project page of a `view --all` project | **fixed** | See the evidence below this table. |
| 1.2 Swallowed tracking-ref write | **fixed**, form (b) | See the evidence below this table. |

**Item 1.1 evidence:**
- **Tests on the old code:** at the tests commit `8324199`, the 3 new tests in `overview/screen_tests.rs` fail (`0 passed; 3 failed`).
- **Tests at head:** they pass (`3 passed`, 0.25s together, 1 thread).
- **Pty check at head:** I reran the review-1 pty check, `minifactory view --all`, Enter, `0`, once before `init` and once after it. Both give `'Nothing here yet' False`, `'Project drive' True`, `'Configuration' True`.
- **Warning line:** the row-4 test sees `no authority +4 · Project`.

**Item 1.2 evidence:**
- **Site comments:** both `record_sent` and `record_deleted` now carry a comment at the site. The comment gives a reason that applies to that site only: the push landed, and a missed record only reads as unsent until the next fetch or push. I accept it as CLAUDE.md's exception.
- **Nothing else changed** at those sites.
- **Store tests:** `sync::` 59 passed.

## Checks (DEC-0093)

Case applied: the head `70dc755` differs from the recorded `59db2a9` only by `fix-round-1.md` and `notes/checks.md`. The record holds a complete full run at `59db2a9` with no failure, so it stands. Every cargo command below used at most 2 test threads.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test -p minifactory-cli --bin minifactory -- overview` | 42 passed, 10.58s |
| `... -- project` | 79 passed, 13.83s |
| `cargo test -p minifactory-store --test store -- sync::` | 59 passed, 20.82s |

## Fix diff

**Commits since the reviewed head:**
- `b62c7c5` and `47fd95a`: the review and the brief.
- `a2a1fcd` and `fd36929`: the orchestrator widens `touches` to `overview/screen.rs` and `overview/screen_tests.rs`.
- `8324199`: the tests for item 1.1. This commit also carries the new signature and the edit of `overview.rs`, so it compiles.
- `59db2a9`: the fix for items 1.1 and 1.2.
- `70dc755`: `fix-round-1.md` and the checks.

**Existing tests:**
- Two existing `overview_loop` calls in `screen_tests.rs` now pass `&Err(String::new())` as the agent place. That is a setup-only change.
- In `view/project_tests.rs`, items changed from `pub(super)` to `pub(crate)`. That is visibility only.
- No assertion was weakened.

**Files:** apart from `overview.rs` (finding 1), every file is inside `touches`.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0122 review 2, note 1"
file = "crates/minifactory-cli/src/overview/screen.rs"
commit = "59db2a9"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Live::snapshot` (`view.rs`) and `Opened::read` (`overview/screen.rs`) each build the Project page the same way: they read the snapshot, then set `project` from the store and the place of `agent.toml`. A third way to open a project would have to repeat it, or it would show `Nothing here yet.` as `view --all` did before this round.

One helper in `view/project.rs`, used by both. Small.
```

## Notebook upkeep

From review 1: note 1 (the swallowed tracking-ref writes) is `fixed` by `59db2a9`, as an exception commented at both sites. Note 2 (the accessors for check names and `Failure` fields) stays open.
