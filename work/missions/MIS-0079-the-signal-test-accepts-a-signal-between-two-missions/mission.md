+++
id = "MIS-0079"
title = "Tests: the signal test of orchestrate accepts a signal that lands between two missions"
status = "ready"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/tests/cli/orchestrate_queue.rs", "work/notebook/NB-0146-four-signal-tests-failed-once-under-load.md"]
touches = ["crates/minifactory-cli/tests/cli/orchestrate_queue.rs"]
drives = []
+++

## Objective

`orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` failed in CI on `main` at 1191d9c (the merge of MIS-0075) and twice on the head f62375d of the MIS-0077 pull request, with `HUP` and `TERM`: MIS-0001's line was a plain `held ...` and MIS-0002's was `mission MIS-0002 not-reached`, where the test expects `interrupted`. It passes alone and in a full local run. None of those changes touch `orchestrate`.

The cause is in the test, not the code. In `run_queue` (`crates/minifactory-cli/src/orchestrate.rs`), after `carry` returns the hold, `then.push(watch.raised())` records whether the signal was seen; at the top of the next turn, `interrupted = interrupted || watch.raised()` reads it again. A signal that lands between those two reads gives a plain `held` line (not seen when the hold completed) and stops the loop before MIS-0002 is carried, so MIS-0002 is `not-reached`. That is what DEC-0026 asks: an interrupt between two missions starts nothing more. The test's comment says this pair "was never seen"; under load it is.

After this mission the test accepts that outcome and still refuses every outcome DEC-0026 forbids, so the CI stops failing on it for a reason that is not a defect.

## Scope

**Out of scope.**
- Any change to `orchestrate.rs` or another source file: the behaviour is right.
- The three other signal tests NB-0146 names: they have not failed since; NB-0146 stays open for them.

**Accepted risks.**
- The window stays a race: which of the accepted outcomes a run gives depends on timing. The test does not try to force one.

**Review focus.**
- That the test still fails for a second mission whose coder was launched, for a held second mission, and for a plain `held` first line with no second line at all (milestone 1).

## Milestones

1. **The test accepts a signal between the two missions.** In the branch where the first mission is held and its line is a plain `held ...` (not `held then-interrupted`), MIS-0002's line may be `mission MIS-0002 interrupted` (its turn came and its first step was stopped) or `mission MIS-0002 not-reached` (the signal was seen between the two turns). The comment above the branch says why each happens, naming the two reads of `watch.raised()` in `run_queue`. Every other assertion of the test stays as it is: only MIS-0001's coder launched, MIS-0002 `ready` and not held, the `held then-interrupted` branch pairing with `not-reached`, and the not-held branch.

## Checklist

- [ ] With the first mission held and its line a plain `held ...`, a second line of `mission MIS-0002 not-reached` passes the test and `mission MIS-0002 interrupted` still passes it; any other second line fails it. Shown by reading the changed branch and by running the test.
- [ ] Preserved: the assertions on the launched coders (`["MIS-0001"]`), on MIS-0002's state (`ready`) and hold (none), the `held then-interrupted` branch and the not-held branch are unchanged, shown by `git diff`.
- [ ] `git diff --stat` against the starting commit lists only `crates/minifactory-cli/tests/cli/orchestrate_queue.rs` and this mission's `report.md`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p minifactory-cli --test cli orchestrate` pass five times in a row, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- The cause and the two reads are stated in the Objective; check them in `run_queue` before editing.
- The failing CI logs: job 143057628304 and 143062693798 (TERM and HUP), and the `main` run on 1191d9c.
- No new test is required: the case cannot be forced without a hook in the code, which is out of scope.
