# MIS-0107 review 1

Reviewed head: `ec8da9f` (last code commit `d0801d9`, base `89992d9`). Lane `full`.

**Verdict: valid.** No blocking finding. No chores.

## Checks

- Full workspace run reused (DEC-0063): `notes/checks.md` records fmt, workspace clippy and `cargo test --workspace --no-fail-fast` green on `d0801d9`, and `ec8da9f` adds only `report.md` and `notes/checks.md` (`git diff --stat`), so no code differs.
- `cargo fmt --check -p minifactory-store`: clean. `cargo clippy -p minifactory-store --all-targets -- -D warnings`: clean.
- `cargo test -p minifactory-store`: store binary 422 passed, 0 failed, 98.6 s (bounded by the 50 s race test, as the mission says); doc-tests 2 passed.
- Concurrency and lock tests (`lock::`, the three `logs::` and the `drives::` test, race test skipped) run five times: 18 passed each time, 1.6 to 2.3 s.
- The seven tests plus the three new ones, one thread: 10 passed, 4.3 s in all. The slowest of the seven is the two-ref-lock test (about 1.2 s per the report); none is near 10 s (DEC-0066: no test over 10 s).

## Checklist

| Line | Test | Result |
|---|---|---|
| Defaults 10 s from `open` and `discover` | `lock::a_store_from_either_constructor_waits_ten_seconds_by_default` (reads `lock_wait()`, no waiting) | pass |
| 300 ms store lock: `Locked` naming file, 300 ms <= wait < 2 s | `lock::a_short_wait_refuses_a_held_store_lock_after_its_length` | pass |
| Same for a ref lock in `write.rs` | `lock::a_short_wait_refuses_a_held_ref_lock_after_its_length` (through `append`) | pass |
| Seven tests under 3 s alone, assertions kept | the seven edited tests; diff only adds `.with_lock_wait(SHORT_LOCK_WAIT)` on every store that waits, including the three threads' stores and both stores of `a_ref_that_cannot_move_leaves_both_unchanged` | pass |
| No CLI file changed | `git diff --stat 89992d9 ec8da9f` lists none under `crates/minifactory-cli/`; cli suite green in `checks.md` | pass |
| fmt, clippy, workspace tests | reused run on `d0801d9` | pass |
| Report maps lines to tests | `report.md` | present |

## Old code

The tests commit `616cb3f` (stub getter and builder, compiles alone) in a separate worktree with its own target dir: all three new tests fail there. The two refusal tests report a wait of 10.2 s (`assert_waited_the_short_wait` panics), the defaults test fails on the stub. The base `89992d9` has no API, so the stub commit is the old-code run. The seven edited tests pass on old code too (only slower), as expected, since they keep their assertions.

## Process and API

- Tests came before code (`616cb3f` before `02a2c23`). Every touched file is inside `touches`. No dependency added. No assertion weakened or removed; the only change to existing tests is the added wait.
- Bypass search: the only readers of the wait are `Store::lock` and `transact` in `write.rs`; `LOCK_WAIT` is now used by the two constructors only. `Store` has two struct literals (`open`, `discover`), both default to `LOCK_WAIT`. No other store construction path exists, so no second path reaches a lock with a hard-coded wait.
- Code rules: no unwrap or panic added, `const fn` getter and builder, `#[must_use]` on the builder, doc link updated.

## Attacks (scratch crate outside the repo)

- Wait of zero on a held store lock: refused with `Locked` after 117 microseconds. Held.
- 300 ms on a held store lock: `Locked` after 301 ms. Held.
- `Duration::MAX`: `store.writer()` panics (`Instant + Duration` overflow in `Store::lock`). See note 1.
- `Duration::from_secs(u64::MAX/4)`: waits (killed by timeout after 20 s). Expected, it is what was asked.

## Notebook candidates

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0107 review 1, note 1"
file = "crates/minifactory-store/src/lock.rs"
commit = "d0801d9"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`Store::with_lock_wait(Duration::MAX)` (a caller who wants to wait forever) makes `Store::lock` panic at `Instant::now() + self.lock_wait` instead of waiting or returning an error. Reproduced from a scratch crate: `store.writer()` on a held store lock panicked. Nothing in the repository sets such a wait; the CLI does not expose the setting and the mission names only shorter waits, so it does not block.

A later mission that exposes the wait through the CLI would use `checked_add` and treat overflow as no deadline, or cap the setting. A few lines.
```

## Notebook upkeep

No open note on a file this mission touched was proposed for `fixed` or `obsolete` by this review; NB-0304 (named in `checks.md`) was not read here and is left as it is.
