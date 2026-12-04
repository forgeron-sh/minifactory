# Spike SPK-MIS-0108: the interrupt test of `checks` is deterministic

Worktree: `/tmp/claude-0/-home-user-minifactory/59fe76a1-edbd-5577-b82f-0bb298c2aa01/scratchpad/spk-0108`, branch `spike-0108-local`, commit 0bcea31 (local only). 4 cores, no `stress`; load = 4 busy shell loops (8 for one extra series). Test binary run directly, one test per process.

## Verdict

The mission's design as written (read the marker, then send INT with `kill(1)`) does NOT fix the flake: 3 failures in 21 loaded runs afterwards, the same failure as before. The mission works only with one more change: send the INT in-process with `rustix::process::kill_process` (already a dev-dependency of the cli crate, used in `view.rs`; no Cargo.toml change). With that, 0 failures in 60 loaded runs and 5 loaded module runs. The "skip a round" rule never fired in any run (0 skipped rounds), so the real fix is the in-process signal, and the skip rule is a safety net that is not exercised. The test still catches a broken product, but only when two guards in `checks` are broken together (see 4). Verdict: valid with corrections below.

## 1. Baseline (original test, HEAD)

| series | runs | failures |
|---|---|---|
| alone, idle | 20 | 0 |
| alone, 4 loops | 20 | 1 (run 3) |
| whole `checks::` module, 4 loops | 5 | 1 (run 2) |

Both failures are the same: `round 3: exit 130, "check first passed / check second interrupted", second=true later=false`. Time of the test alone: 0.50 s idle, 0.62-0.79 s loaded (15 rounds).

## 2. The race

The test spawns `minifactory checks` (three checks: first `touch ended`, second `touch second-started; sleep 5`, third `touch later`). It polls for `ended` every 1 ms, then forks and execs `kill -INT <pid>`, then asserts exit 130, `interrupted`, no `second-started`, no `later`.

`checks` runs first, sees it end, asks `stop()` (the signal watch), and spawns the second. Two orders are possible:
- INT lands before `checks` reaches that point (while it still waits for the first check, or in the `stop()` before the start): the first is `Interrupted`, or the second is not started. The test's assertions hold. Almost all rounds go this way when the machine is idle: the INT arrives within a fraction of a ms of the marker.
- INT lands after the second check was spawned. `checks` forwards the INT to it, the summary says `check second interrupted`, exit 130, and `second-started` exists, so the test reports a failure. DEC-0026 allows this: "after an interrupt no new step starts"; a check that started before the interrupt "receives the signal and ends as `run` ends it". Nothing starts after the INT here.

The window between the marker and the arrival of the INT is the fork+exec of `kill(1)` (and the scheduler time of the polling thread). It is under 1 ms idle and several ms under load, longer than `checks`'s own path from the first exit to the second spawn. That is why it fails only under load, and why it does not depend on privilege (NB-0304's guess).

## 3. Prototype

Commit 0bcea31 on `crates/minifactory-cli/tests/cli/checks.rs` only. Rounds loop until 5 are counted (max 200 rounds, 20 s deadline for the whole test). Before sending the INT the test reads whether `second-started` exists; if yes the round is counted as skipped. Otherwise it is counted and judged as before. After the loop: failures assert, then `counted >= 5` assert with a message saying how many were skipped. A `SPIKE counted/skipped/elapsed` eprintln is left in for measurement (and one line fails `rustfmt`); clippy `-D warnings` on the cli crate passed.

Step A, literal mission design (INT still sent with `kill(1)`):

| series | runs | failures | skipped rounds |
|---|---|---|---|
| alone, idle | 20 | 0 | 0 in every run |
| alone, 4 loops | 20 | 2 (rounds 0, second=true, exit 130) | 0 |
| module, 4 loops | 5 | 1 | 0 |
| alone, 4 loops (repeat) | 20 | 1 | 0 |

The failing rounds were not skipped because the second check started in the gap between the read of the marker and the INT's arrival, which is the same gap as before. So skipping on "existed before the INT was sent" cannot work when "sent" takes milliseconds.

Step B, INT sent in-process (`rustix::process::kill_process(pid, Signal::INT)` right after the marker read):

| series | runs | failures | skipped rounds | test time |
|---|---|---|---|---|
| alone, idle | 20 | 0 | 0 | 0.15-0.17 s |
| alone, 4 loops | 40 | 0 | 0 | 0.22-0.25 s |
| module `checks::`, 4 loops | 5 | 0 | 0 | module 1.25 s, test 0.24 s |
| alone, 8 loops | 30 | 0 | 0 | 0.24-0.35 s |
| whole `cli` binary, 4 loops | 3 | 0 (985 passed each) | 0 | 0.21-0.23 s; binary 297-304 s per run |

The whole binary alone idle: 985 passed, 3 min 56 s, test 0.15 s.

Forced low count (marker read replaced by `true`): `counted=0 skipped=200 elapsed=6.4 s`, fails with "only 0 rounds counted of 5: the second check had already started in 200 rounds, so the interrupt was not tested". The skip count never rose above 0 naturally, so this is the only way to see that path run.

## 4. Does it still catch a broken product?

Scratch edits to `crates/minifactory-cli/src/checks.rs`, reverted after (`git checkout`), prototype test of step B:

| edit | result |
|---|---|
| M1: `stop()` before a check starts is made to return none (`run_one`, line 267) | test PASSES (3 of 3) |
| M2: `run_all` no longer breaks after an `Interrupted` verdict | test PASSES (3 of 3) |
| M1 and M2 together: the next check starts after an INT | test FAILS (3 of 3): `exit 256, "check first interrupted / check second passed 5.0s / check third passed", second=true later=true`, 4 rounds failed, 20.3 s |

So the two guards cover each other, and the INT arrives in the wait for the first check nearly every time, so the pre-start `stop()` is almost never the guard that matters. The mission's second checklist line ("break the interrupt check of `checks`") is not provable with one edit: the coder has to break both. The original test has the same blind spot (not measured separately, same mechanism). A failing run takes the 20 s test deadline because each failing round waits for the 5 s sleep.

## 5. Checklist line 1

"Ten times in a row in the whole `cli` binary while every core is loaded" is provable but costly: one run of the binary takes 5 min under 4 loops, 4 min idle, so ten runs is about 50 min, and other tests of the binary may fail under load for their own reasons (none did in 3 runs here). It also proves less than a series of the single test, because the test runs once per binary run (5 counted rounds) and the machine is loaded by the test threads anyway. Proposed wording: "The test passes 20 times alone and 5 times in the whole `checks::` module while 4 busy loops (or `stress --cpu 4`) load every core, and 3 times in the whole `cli` binary under the same load, shown by the commands and their output. Before the change the same series fails (reported by this spike: 1 in 20 alone, 1 in 5 in the module)." If `stress` is not installed, busy loops are enough here (a parallel `cargo test` of another binary was not tried).

## Corrections the mission needs

1. Milestone 1: the INT is sent in-process (`rustix::process::kill_process` right after the marker read), not through `kill(1)`. Without it the mission fails its own first checklist line. Keep `touches` as is: rustix with `process` is already a unix dev-dependency (no Cargo.toml edit).
2. State that the skip rule is a safety net: expect 0 skipped rounds in practice; the reviewer should not read "skipped > 0" as needed. Say how the coder proves the skip path (forced marker, as in step 3).
3. The "at least five counted" test also stops at five: the original ran 15 rounds, now 5 (0.15-0.35 s instead of 0.5-0.8 s). Say if more rounds are wanted (e.g. 10 counted, still under 1 s); 5 is the mission's number.
4. Checklist line 2: "breaks the interrupt check of `checks`" needs to name both guards: `run_all` stops after a non-passing outcome and `run_one` asks `stop()` before spawning. Breaking one alone leaves the test green.
5. Checklist line 1: reword as above (series count and the cost of ten whole-binary runs).
6. Notes for the coder: `--report-time` needs nightly (`-Z unstable-options`); on stable use "finished in" of `cargo test`, or the `SPIKE`-style eprintln of the elapsed time. Checklist line 4 should say that.
7. Failure message when the failures assert comes first: with a broken product the failure list is shown and not the count; fine, but a failing run takes 20 s.

## How the reviewer should measure

Build the cli test binary, then run it directly (one test per process), under 4 busy loops, killing leftovers with `pkill -9 -f "debug/minifactory view"` after each run:
- before (at the parent commit) and after: 20 runs of the test alone, 5 runs of `checks::`; expect about 1 failure in 20 and 1 in 5 before, 0 after; with only the `kill(1)` change expect failures to remain.
- 3 runs of the whole binary under load (about 15 min).
- the two scratch edits M1 and M2 together make it fail; each alone does not.
- the forced-low-count run prints the "only N rounds counted" message.
Failure rates are small (about 5% per run), so 20 runs do not prove zero; 60 loaded runs with 0 failures here is the stronger evidence (95% bound near 5%).
