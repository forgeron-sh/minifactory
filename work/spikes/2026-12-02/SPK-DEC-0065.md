# SPK-DEC-0065: cached 4-vCPU CI, split jobs, dependencies at opt-level 2

Machine: 4 cores, nothing else running, one cargo command at a time; each command waited for a 1-minute load under 1 (0.3-0.98 at start, in `/tmp/.../scratchpad/s0110/out-*/log.txt`). Rust 1.93.0. Base `73763d5`, worktree `spk-0110`, nothing committed. Profile `opt` = `--config 'profile.dev.package."*".opt-level=2'`, `def` = nothing. Each profile had a fresh empty target dir (3.5 GB for def), deleted at the end. Raw outputs: `scratchpad/s0110/out-def`, `out-opt`, `out-grp`, `out-cached`.

## 1. Cold build, `cargo test --workspace --no-run`

| profile | seconds |
|---|---|
| def | 55.3 |
| opt | 110.9 |

Opt-level 2 doubles the cold build (+55.6 s). The cold `cargo clippy --workspace --all-targets` right after went 19.8 s (def) to 32.3 s (opt): build scripts and proc-macros are packages matched by `"*"` too.

## 2. Incremental rebuild (`cargo test --workspace --no-run`, one comment appended)

| edit | def | opt |
|---|---|---|
| `minifactory-cli/src/view.rs` | 3.14 s | 2.85 s |
| `minifactory-store/src/lock.rs` | 3.93 s | 3.67 s |

Opt-level does not change what an agent pays at each edit: the workspace crates stay at opt-level 0 and the optimised dependencies are not rebuilt.

## 3. Clippy (`--workspace --all-targets -D warnings`)

| | def | opt |
|---|---|---|
| cold (check artifacts empty) | 19.8 s | 32.3 s |
| after a `lock.rs` edit | 4.53 s | 4.61 s |

No effect on the clippy an agent runs after an edit.

## 4. Test wall time (`finished in`, each run twice, load 0.9-0.98 at start unless noted)

| binary | def run 1 | def run 2 | opt run 1 | opt run 2 | gain (mean) |
|---|---|---|---|---|---|
| model (702 tests) | 0.04 | 0.04 | 0.04 | 0.04 | 0 |
| store `--test store` (419) | 48.68 | 49.50 | 42.14 | 41.76 | -7.1 s (-14%) |
| bins `--bins` (623) | 113.45 | 101.87 | 74.88 | 73.70 | -33.4 s (-31%) |
| cli `--test cli` (985 + 1 ignored) | 241.22 | 238.84 | 226.72 | 223.26 | -15.0 s (-6%) |
| cli, `--report-time` json run, suite `exec_time` | 239.5 | | 220.0 | | |

Sum of the four binaries: def about 397 s, opt about 341 s (-56 s, -14%). The first def bins run (113 s) is 11 s above the second; opt runs agree within 1.2 s. The CLI gain (6-8%) is repeatable in all three runs but small: the suite is dominated by sleeping tests (the two 130 s ones), which dependencies at opt-level 2 cannot shorten. The DEC-0065 table (store 52 to 47, bins 102 to 78) agrees in direction; here the gains are larger for store and bins.

## 5. CI groups for the CLI binary

### Method

`--report-time --format json` from `crates/minifactory-cli`, `CARGO_BIN_EXE_minifactory`, `CARGO_MANIFEST_DIR`, `CARGO_TARGET_TMPDIR` set, foreground (signals reset to default through a wrapper because the driver was detached; 985 pass, 1 ignored). Per-module sums of `exec_time`, then a simulator of libtest: tests start in name order, 4 threads, each takes the next test when free. Validation: the simulator gives 239.4 s for the whole binary against 239.5 s measured (def), and 219.9 s against 220.0 s (opt). The tests are sleep-bound, so a group's wall is its simulated schedule, not sum/4. MIS-0106 savings: its nine "after" times from `SPK-MIS-0106.md` replace the nine tests' times (about -270 s of sum).

### Module sums (s, opt profile, before MIS-0106 -> after)

`run_sessions` 219.0 -> 179, `run_push` 175.2 -> 43, `run` 165.9 -> 46, `status` 44.5, `notes` 31.1, `rules` 28.3, `orchestrate` 25.7, `sync` 22.1, `merge_round` 15.3, `orchestrate_queue` 12.8, `drive` 12.6; the others are under 12 s each. The mission's Notes list (notes 62, orchestrate 43, merge_round 37, ...) was measured under load: here `notes` is 37 (def), `merge_round` 19; use the table above, or measure again at the base.

### Proposal (computed on the opt run after MIS-0106, 4 threads)

- `cli-a` (23 modules, 396 tests): `abandon caps clean drive errors exit_codes flow forms_commands help initiatives instructions logs marker notebook run_missions run_resume run_screen run_sessions search sessions status steward worktree`. Sum 289 s.
- `cli-b` (29 modules, 589 tests + 1 ignored): `agents boundary checks coder create diff forms held init merge merge_round note_import notes orchestrate orchestrate_queue overview pipe questions race read review roles rules run run_detached run_push run_questions sync view`. Sum 296 s.

| | tests | sum before 0106 | sum after | simulated wall before 0106 | simulated wall after | real wall before 0106 (`finished in`) | real wall after (0106 patch applied) |
|---|---|---|---|---|---|---|---|
| cli-a | 396 | 329 | 289 | 96.0 | 74.2 | 96.15 | 76.44 |
| cli-b | 589 (+1 ignored) | 548 | 296 | 187.6 | 74.2 | 188.18 | 78.89 |

The real runs are `cargo test -p minifactory-cli --test cli --config ... -- <filters>` on the opt target, one run each, load under 1 at start. The estimate was within 0.6 s before 0106 and within 2.2 to 4.7 s after (the extra is the heartbeat and signal tests, which jitter a few seconds). Both runs after: 396 + 589 passed + 1 ignored = the 985 + 1 of the whole binary. The 0106 patch is the diff `73763d5..07da811` of `spk-0106`, applied in the scratch worktree and reverted.

The two groups are 3% apart after MIS-0106 (mission limit: a quarter). They are balanced for the state after MIS-0106 only. Without it, this split gives 96 s and 188 s; the best split of the base is 158 s and 158 s (the two 130 s tests set the floor, so `run`/`run_push` and `run_sessions` must be apart). The mission must say which order the two missions are merged in, or use the split of the state it is merged in. Both splits come from the same simulator (script `scratchpad/s0110/sim.py`).

### Filters cover every module once: substring hazard

libtest filters are substrings of `module::test`, not anchored. `questions::` matches `run_questions::`, `sessions::` matches `run_sessions::`, `view::` matches `overview::` and `review::`. The split above keeps each such family in one group (`sessions` and `run_sessions` in cli-a; `questions`, `run_questions`, `view`, `overview`, `review` in cli-b), so the substring match is harmless; the guard must still be at test level because a later module could create a new overlap. Do not use `--exact` with module names (it needs full test names).

Filter syntax, checked on the binary: `cargo test -p minifactory-cli --test cli -- abandon:: caps:: clean:: ...` (each module name followed by `::`, filters are ORed). Guard step, run in `cli-a`, which lists tests and compares:

```
list() { cargo test -q -p minifactory-cli --test cli -- --list --format terse "$@" | grep ': test$' | sort; }
all=$(list); a=$(list $CLI_A); b=$(list $CLI_B)   # CLI_A="abandon:: caps:: ..." from the workflow env
dup=$(comm -12 <(echo "$a") <(echo "$b")); miss=$(comm -13 <(printf '%s\n%s\n' "$a" "$b" | sort -u) <(echo "$all"))
[ -z "$dup$miss" ] || { echo "in both groups: $(echo "$dup" | sed 's/::.*//' | sort -u | tr '\n' ' ')"; echo "in neither: $(echo "$miss" | sed 's/::.*//' | sort -u | tr '\n' ' ')"; exit 1; }
```

I ran the listing part with the real binary: all = 986 (ignored test included), cli-a = 396, cli-b = 590, in both = 0, in neither = 0. I did not run the negative case (a module removed). A first run with a stale `cargo test` build line on stdout needs `-q` or the `grep ': test$'` as above. A module name that is dropped on both lists is found by "in neither"; a module name in a list that does not exist is not found by the guard (it only matches nothing): add a check that every name of the lists occurs as a module in `all` if wanted.

## 6. Last 10 successful runs (`gh api`, all `blacksmith-2vcpu`, job time = job `started_at` to `completed_at`)

| run | commit | job s | compile (sum of `Finished`) s | compile share | cli step s |
|---|---|---|---|---|---|
| 46917151403 | 73763d5 | 909 | 230 | 25.3% | 463 |
| 46904004264 | 8e16688 | 712 | 131 | 18.4% | 424 |
| 46896020154 | 792b607 | 701 | 122 | 17.5% | 439 |
| 46884284822 | 771ecf4 | 674 | 132 | 19.6% | 428 |
| 46877514883 | 0662d00 | 640 | 111 | 17.3% | 414 |
| 46866083647 | b96bcc1 | 633 | 114 | 17.9% | 414 |
| 46863978715 | e02dc1c | 624 | 108 | 17.3% | 414 |
| 46861062598 | 960ec18 | 658 | 122 | 18.6% | 423 |
| 46858578919 | d1b6cc4 | 653 | 115 | 17.6% | 429 |
| 46852489018 | c3df4ae | 515 | 125 | 24.3% | 275 |

Median job 655 s (10.9 min), median compile 122 s, **median compile share 18.2%**, median cli step 424 s (65% of the job). The compile is the six `Finished` lines of the log (clippy, model, store, bins, cli, Windows check). The newest run (a docs-only commit) was a slow runner (909 s, everything 15-40% slower), which shows the 2-vCPU runner varies by that much. The last row is before the CLI binary grew a 130 s test (275 s). The decision's 12.2 minutes is the run `8e16688` wall time with queueing; its job time is 712 s.

## 7. Estimated CI wall time after the decision

Compile with a cache hit, measured here by `cargo clean -p` of the three workspace crates in the opt target (dependencies kept; `Swatinem/rust-cache` keeps dependencies and drops the workspace crates and `incremental`, so the workspace is compiled from scratch):

| job | compile (4 cores here) |
|---|---|
| cli-a, cli-b (test binary `cli`, with model, store, lib and bin) | 19.0 s |
| core (model 9.8 + store 14.0 + bins 24.0, three commands) | 47.8 s |
| lint, clippy | 16.8 s |

Per job wall = setup 12 s (checkout and toolchain, from today's table) + cache restore and save 15 s (assumed, not measurable here; to be measured on the first runs) + cached compile + tests, times a slowdown factor f for Blacksmith 4 vCPU against this machine (f = 1.0 optimistic; 1.3 cautious; today's 2-vCPU is 1.8 on the CLI binary, 424 s against 240 s here, and about 1 on compile).

| job | steps | f = 1.0 | f = 1.3 |
|---|---|---|---|
| lint | fmt 1 + clippy 17 + Windows check about 15 | 60 s | 75 s |
| core | compile 48 + model 0 + store 42 + bins 75 | 192 s | 246 s |
| cli-a | compile 19 + guard 3 + tests 76 | 125 s | 154 s |
| cli-b | compile 19 + tests 79 | 125 s | 154 s |

Wall = the slowest job, in parallel: **about 3.2 minutes (f = 1.0) to 4.1 minutes (f = 1.3)**, against 10.9 minutes median today. The decision's "about 5 minutes, bounded by cli-a and cli-b" is conservative, and wrong about the bound: after MIS-0106 the slowest job is `core`, because the store (42 s) and the binary units (75 s) run one after the other, longer than a CLI group (76-79 s). Without MIS-0106 and with a base-balanced split, cli-a/b are 158 s of tests each: wall about 4.3 min (f = 1) to 5.3 min (f = 1.3), so the decision's 5 minutes holds only in that case.

A better split of the same four jobs (not tested): move the store tests into `lint` (store 42 + compile 14 on top of its 60 s: about 116 s) and keep `core` = model + bins (about 150 s). Then the slowest is `core` at about 150 s (2.5 min at f = 1, 3.2 at f = 1.3). The simulator and the numbers above are all that supports this; it changes the decision's job list.

## 8. Verdict on opt-level 2 for dependencies

Keep it, with the cost named.

- Gain at every full test run: -56 s of 397 s over the four binaries on 4 cores (bins -31%, store -14%, cli -6%). In CI, `core` gets -40 s (store -7, bins -33), the CLI groups about -7 s each.
- Cost, cold: +55.6 s on the test build and +12.5 s on a cold clippy. In CI this is paid only on a cache miss (a changed `Cargo.lock`, a new toolchain, a cache eviction), once per cache, in parallel across jobs. In a fresh agent worktree with its own target directory it is paid once: it pays back after one complete run of the suite, not after one `cargo test -p model`.
- Cost, incremental: none measured (2.9 against 3.1 s, 3.7 against 3.9 s, clippy 4.6 against 4.5 s). The edit loop is not slowed.
- Cost, disk: not measured for opt (def was 3.5 GB).
- Caveat: the test gain is mostly the store and bins; the dominant CLI time is sleeping tests (MIS-0106 matters 4 times more than the profile for the CLI jobs: -65 s of wall against -15 s).

## 9. How to measure after the change

- Per run: `gh api repos/forgeron-sh/minifactory/actions/runs/<id>/jobs`: for each of the four jobs, `started_at`/`completed_at`, and per step times; wall of the run = the slowest job. Record cache step outcome (hit/miss) and the `Finished` line of each job. Three consecutive runs of the final commit (the mission asks for it); report median, and compare with the 655 s median job / 10.9 min above.
- First run of a commit with a new `Cargo.lock` is a cache miss: report it apart; the second run is the one to compare.
- The cache step cost (restore at start, save in the post step) is not in the numbers above: read it from the step times and replace the 15 s assumed here.
- The balance of the groups: compare `finished in` of cli-a and cli-b every run; MIS-0110 revisits when one exceeds the other by half.
- Locally, per binary, as in section 4: `cargo test -p minifactory-store --test store` etc., twice, load under 1; for the whole CLI binary the `--report-time` run of section 5 (and `pkill -9 -f "debug/minifactory view"` after each run).

## 10. Corrections the mission needs

1. The split is only balanced for one state of the base: after MIS-0106 (74 s / 74 s simulated, 76.4 s / 78.9 s real); before it (96 s / 188 s, best possible 158 s / 158 s). State which of the two missions lands first, or give both lists.
2. The filter text: `questions`, `sessions` and `view` are substrings of other modules (`run_questions`, `run_sessions`, `overview`, `review`). `run` is not a problem for a `run::` filter (no module ends in `run`), but the Notes' warning is incomplete. The guard must compare test lists (`--list`), per group, as in section 5; the groups must keep these families together.
3. The module times in Notes (`notes` 62 s, `orchestrate` 43, `merge_round` 37, ...) were inflated by load: measured here with load under 1: `notes` 37, `orchestrate` 32, `merge_round` 19 (def). Tell the coder to use its own measurement, which the Notes already allow.
4. Milestone 1's `core` is the slowest job (about 190-245 s against 125-155 s for the CLI groups). Either accept it (wall about 3.2-4.1 min), or move the store tests into `lint` (changes DEC-0065 point 3). The decision's "about 5 minutes, bounded by cli-a/cli-b" is not what the numbers say.
5. The checklist's local before/after wall times (store, bins, cli): the values of section 4 are the expected ones; the CLI gain is small (-15 s) and a coder measuring a single run on a loaded machine will not see it: say "twice, load under 1".
6. `touches` lists `Cargo.lock`: the profile change does not alter it; keep only if a dependency change is expected.
7. rust-cache keys: by default the key includes the job id, so core, cli-a and cli-b hold three caches of the same test build. `shared-key` (one key for core, cli-a, cli-b) with `save-if` set on one job would hold one cache; not tested here. A missed cache on the first PR run is normal; the Windows check's `x86_64-pc-windows-gnu` target is in the same `target` directory of the `lint` cache.
8. The "cached compile above 60 s" test of the decision (sticky disk): the measured cached compile is 17-48 s per job here; at f = 1.3 the `core` job is 62 s, at the line. Say that the line applies per job and which job.
9. The report's test count line: 396 + 589 passed and 1 ignored (cli-b) = 985 + 1; the "ignored" is in cli-b.
