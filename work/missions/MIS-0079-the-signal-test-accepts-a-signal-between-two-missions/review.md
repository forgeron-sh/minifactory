# Review MIS-0079

Reviewed head: 4048e9e (coder work 72c1ac3..4048e9e). Lane: light.

**Verdict: valid.** No blocking finding. No chores.

## Commands (at 4048e9e)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p minifactory-cli --test cli orchestrate`, five runs: 48 passed, 0 failed each time.

## The stated cause

Real. In `run_queue` (`crates/minifactory-cli/src/orchestrate.rs`), `then.push(watch.raised())` follows `carry`, and `interrupted = interrupted || watch.raised()` opens the next turn. A signal between the two gives a plain `held` line, then `break`. Since `interrupted && next.is_some()`, MIS-0002 is pushed as `Fate::NotReached`. That is the behaviour DEC-0026 asks for, so the defect is in the test, not the code.

## Checklist

| Line | Covered by | Result |
| --- | --- | --- |
| Plain `held`: `not-reached` and `interrupted` pass, any other fails | the changed branch of `a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted`: exactly two strings in an `||` | true by reading; the race cannot be forced (mission says so) |
| Preserved assertions | `git diff` | coders `["MIS-0001"]`, MIS-0002 `ready` and not held, the `held then-interrupted` branch, the not-held branch and the `held ` prefix check are untouched |
| Diff stat | `git diff --stat` | only `orchestrate_queue.rs` and `report.md` |
| fmt, clippy, tests five times | commands above | pass |
| Report maps each line | `report.md` | yes |

## What I tried to break (mission's Review focus)

- A second mission whose coder was launched: `fx.coders() == ["MIS-0001"]` is unchanged and still fails it.
- A held or non-ready second mission: `second.state == Ready` and `second.held == None` are unchanged and still fail it.
- A plain `held` first line with no second line: `summary()` panics when no `mission MIS-0002 ` line exists, so the test still fails. The not-reached line also cannot be confused with the held branch, since the `held then-interrupted` branch still requires `not-reached` exactly.
- Any other second line (for example `merged`, `held`): neither equality matches, so the assertion fails.

I did not mutate the code to run these; they are by reading, which the mission accepts.

## Process checks

Only the one test file in `touches` changed. No dependency added. The only assertion changed is the one the mission asks to widen; none was weakened beyond it. Code rules hold: no unwrap beyond what the test already used, comments say why. The new comment names both reads of `watch.raised()`.

## Notebook candidates

None.

## Notebook upkeep

NB-0146 stays open for the three other signal tests, as the mission says. No note on this test is proposed as `fixed` here: whether NB-0146's entry for this test should be marked fixed is for the human after the merge.
