# SPK-CI: cached build, 4 vCPU, split jobs (DEC-0095 / MIS-0110)

Spike on throwaway PR #101 (branch `claude/spike-ci-cache`, base 73763d5), 2026-12-02. PR closed. The branch could NOT be deleted: the proxy refused `DELETE git/refs/heads/claude/spike-ci-cache` (HTTP 403, "Write access to this GitHub API path is not permitted"). It is still on origin at a09fecf and needs a human to delete it. Worktree removed. No test was run locally.

## Workflow used

Plus, in `Cargo.toml`: `[profile.dev.package."*"] opt-level = 2`.

```yaml
name: CI

on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read

# A newer push to the same ref makes the older run useless.
concurrency:
  group: ci-${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

env:
  # Modules of crates/minifactory-cli/tests/cli/ run by cli-a. cli-b runs every
  # other test by skipping these; the guard step in cli-a checks the lists.
  # Libtest filters are substrings, so each ends in "::" ("run::" never
  # matches "run_push::").
  CLI_A_MODULES: run run_detached run_missions run_push run_questions run_resume run_screen run_sessions orchestrate orchestrate_queue
  CLI_B_MODULES: abandon agents boundary caps checks clean coder create diff drive errors exit_codes flow forms forms_commands held help init initiatives instructions logs marker status merge merge_round note_import notebook notes overview pipe questions race read review roles rules search sessions steward sync view worktree

jobs:
  lint:
    runs-on: blacksmith-4vcpu-ubuntu-2404
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v4

      # The toolchain pin lives only in rust-toolchain.toml. Recent rustup no
      # longer installs it on first use, so install it explicitly.
      - name: Install the pinned toolchain
        run: rustup toolchain install

      - uses: Swatinem/rust-cache@v2

      - name: Show tool versions
        run: |
          git --version
          cargo --version

      - name: Format
        run: cargo fmt --all -- --check

      - name: Clippy
        run: cargo clippy --workspace --all-targets -- -D warnings

      # The Windows branch of the session code is compiled by nobody else.
      - name: Check the Windows target
        env:
          RUSTFLAGS: -D warnings
        run: |
          rustup target add x86_64-pc-windows-gnu
          cargo check --workspace --target x86_64-pc-windows-gnu

  core:
    runs-on: blacksmith-4vcpu-ubuntu-2404
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v4

      # The toolchain pin lives only in rust-toolchain.toml. Recent rustup no
      # longer installs it on first use, so install it explicitly.
      - name: Install the pinned toolchain
        run: rustup toolchain install

      - uses: Swatinem/rust-cache@v2

      - name: Show tool versions
        run: |
          git --version
          cargo --version

      # One step per test binary, each stopped by `timeout` before the step's own limit,
      # so a hung test is named in a log the runner still uploads.
      - name: Test the model
        timeout-minutes: 12
        run: timeout -k 15 600 cargo test -p minifactory-model

      - name: Test the store
        timeout-minutes: 12
        run: timeout -k 15 600 cargo test -p minifactory-store

      - name: Test the binary's units
        timeout-minutes: 12
        run: timeout -k 15 600 cargo test -p minifactory-cli --bins

  cli-a:
    runs-on: blacksmith-4vcpu-ubuntu-2404
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v4

      # The toolchain pin lives only in rust-toolchain.toml. Recent rustup no
      # longer installs it on first use, so install it explicitly.
      - name: Install the pinned toolchain
        run: rustup toolchain install

      - uses: Swatinem/rust-cache@v2

      - name: Show tool versions
        run: |
          git --version
          cargo --version

      - name: Check that the groups cover every module once
        run: |
          cargo test -p minifactory-cli --test cli -- --list --format terse 2>/dev/null | grep ': test$' | sed 's/: test$//' > tests.txt
          test -s tests.txt
          fail=0
          for m in $(sed 's/::.*//' tests.txt | sort -u); do
            a=0; b=0
            for x in $CLI_A_MODULES; do [ "$x" = "$m" ] && a=1; done
            for x in $CLI_B_MODULES; do [ "$x" = "$m" ] && b=1; done
            if [ $((a + b)) -ne 1 ]; then echo "module $m is in $((a + b)) groups, expected 1"; fail=1; fi
          done
          for x in $CLI_A_MODULES $CLI_B_MODULES; do
            grep -q "^$x::" tests.txt || { echo "listed module $x has no tests"; fail=1; }
          done
          # A substring filter must not catch a test of a module outside group A.
          for x in $CLI_A_MODULES; do
            for m in $(grep -F "$x::" tests.txt | sed 's/::.*//' | sort -u); do
              case " $CLI_A_MODULES " in *" $m "*) ;; *) echo "filter $x:: catches module $m"; fail=1 ;; esac
            done
          done
          exit $fail

      - name: Test the command line, group A
        timeout-minutes: 12
        run: |
          timeout -k 15 600 cargo test -p minifactory-cli --test cli -- $(for m in $CLI_A_MODULES; do printf '%s:: ' "$m"; done)

  cli-b:
    runs-on: blacksmith-4vcpu-ubuntu-2404
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v4

      # The toolchain pin lives only in rust-toolchain.toml. Recent rustup no
      # longer installs it on first use, so install it explicitly.
      - name: Install the pinned toolchain
        run: rustup toolchain install

      - uses: Swatinem/rust-cache@v2

      - name: Show tool versions
        run: |
          git --version
          cargo --version

      - name: Test the command line, group B
        timeout-minutes: 12
        run: |
          timeout -k 15 600 cargo test -p minifactory-cli --test cli -- $(for m in $CLI_A_MODULES; do printf -- '--skip %s:: ' "$m"; done)
```

Differences from the current workflow: the model/store/units steps move to `core`; fmt, clippy and the Windows check to `lint`; the CLI binary is split. `cli-b` runs "everything not in group A" with `--skip <module>::` for each A module, rather than listing its own modules (see corrections). The `CLI_B_MODULES` list is used only by the guard.

## Runs

Wall of a run is created_at to updated_at. Job times are completed_at minus started_at. Compile is the `Finished ... in` lines of the step logs (the guard step in `cli-a` hides its compile, so its step time is given). The Actions API returned null step times for some steps of run 2; job times and log lines are reliable.

### Run 1, cold cache (65be6ba, run 46939735218): success, wall 302 s

| Job | Wall | Compile | Tests | Cache hit |
| --- | --- | --- | --- | --- |
| lint | 123 s | clippy 45 s, Windows check 59 s | none | no, saved |
| core | 214 s | model 19 s, store 45 s, units 63 s | model 702; store 419+1+2; units 623 | no, saved |
| cli-a | 285 s | guard step 92 s (compile and list), test step 0.09 s | 221 passed, 1 ignored (173 s) | no, saved |
| cli-b | 161 s | 82 s | 764 passed (61 s) | no, saved |

CLI count: 221 + 764 = 985 passed, 1 ignored, as the single-job binary at 73763d5. The guard passed.

### Run 2, Markdown only (docs/legacy.md; cf82ef4, run 46942136350): success, wall 213 s

| Job | Wall | Compile | Tests | Cache hit |
| --- | --- | --- | --- | --- |
| lint | 34 s | clippy 10 s, Windows 5 s | none | yes, full key match |
| core | 130 s | 8.5 s, 9.5 s, 20.8 s | same counts | yes |
| cli-a | 197 s | guard step 12 s | 221 + 1 ignored (170 s) | yes |
| cli-b | 92 s | 15 s | 764 (58 s) | yes |

### Run 3, comment appended to crates/minifactory-cli/src/view.rs (a09fecf, run 46947891427): success, wall 205 s

Two earlier pushes of the same kind (c50ea4a, 8b650c4) triggered no run: GitHub had an open "Webhooks and Actions" incident. The run for a09fecf started about 11 minutes after the push; its numbers are valid.

| Job | Wall | Compile | Tests | Cache hit |
| --- | --- | --- | --- | --- |
| lint | 34 s | clippy 9.7 s, Windows 4 s | none | yes |
| core | 138 s | 6.6 s, 14.5 s, 21.2 s | same counts | yes |
| cli-a | 195 s | guard step 10 s | 221 + 1 ignored (169 s) | yes |
| cli-b | 109 s | 20.7 s | 764 (65 s) | yes |

The cache key was the same in runs 2 and 3 (Cargo.lock unchanged). No new cache was saved on the warm runs (the key exists). Whether the first run of a new PR restores a cache saved on another branch was not tested.

## Comparison with the current single-job workflow

Last successful run on `claude/bold-cannon-bcm5z3`: 73763d5, run 46917151403, `blacksmith-2vcpu-ubuntu-2404`, one job, 909 s job time, 921 s wall. Steps: toolchain 9 s, clippy 60 s (compile 60 s), model 18 s, store 136 s (compile 40 s, tests 94 s), units 177 s (compile 64 s, tests 113 s), CLI 463 s (compile 17 s, tests 446 s; 985 passed, 1 ignored), Windows check 35 s (compile 31 s). Two earlier runs of the same workflow took 712 s and 701 s of job time, so runner speed varies by about 30%.

| | Wall | Sum of job times | Billed minutes (each job rounded up) | Billed minutes in 2-vCPU price (4 vCPU counted double) |
| --- | --- | --- | --- | --- |
| Before (2 vCPU, one job) | 921 s | 909 s | 16 | 16 |
| After, run 1, cold | 302 s | 783 s | 15 (4+3+5+3) | 30 |
| After, run 2, warm, Markdown | 213 s | 453 s | 10 (3+1+4+2) | 20 |
| After, run 3, warm, Rust | 205 s | 476 s | 10 (3+1+4+2) | 20 |

Billed minutes are my arithmetic from job times (rounding up per job is an assumption), not an invoice. Warm, the cost is about 1.25 to 1.3 times the old one (20 against 16; 906 to 952 s against 909 s without rounding); cold about 1.9 times.

Wall time falls from about 15.3 minutes to about 3.5 minutes warm (-77%) and 5 minutes cold (-67%). DEC-0095 expected about 5 minutes.

## Findings

- The cache works: every job restored with a full key match on runs 2 and 3. Compile on a warm run is 4 to 21 s per step, workspace crates only.
- `cli-a` sets the wall time: 195 to 197 s warm against 92 to 109 s for `cli-b`, 130 to 138 s for `core` and 34 s for `lint`. Its tests take 169 s against 58 to 65 s for `cli-b`: the split from the measured sums is not within a quarter (MIS-0110 milestone 2).
- Summed test time of the CLI binary: 446 s before (2 vCPU, default profile), 169 + 65 = 234 s after, in two jobs in parallel.
- The guard passed on all three runs. It was not tested for failure here. It compiles the CLI test binary first: 92 s cold, 10 to 12 s warm.
- `core` runs store (58 s) and units (54 s) one after the other; `lint` has 34 s, so work could move there.

## Verdict

DEC-0095's choice holds. Warm CI runs in about 3.5 minutes instead of 15, cold in 5. The cost in billed minutes goes up by about a quarter warm and nearly doubles cold, because the runner is twice the price; DEC-0095's "same order" is true of the order of magnitude only. The workflow worked on the first run and every test ran exactly once (985 passed, 1 ignored). The remaining wall time is `cli-a`, so the split needs rebalancing.

## Corrections MIS-0110 needs

1. Balance. With all `run*` and `orchestrate*` modules in `cli-a`, its tests take about 170 s against about 62 s for `cli-b`, so the "within a quarter" criterion fails. Move `run` (177 s in the sums) or `run_push` (176 s) to `cli-b`, after finding which module holds the two 130-second tests (they bound the group that has them). The sums in Notes do not predict wall time (A-list 644 s and B-list 292 s of module sums, yet 170 s and 62 s wall on 4 cores): say which numbers to use or ask for a re-measure from a CI run.
2. Group B by `--skip`. Substring filters collide: `sessions::` matches `run_sessions::`, `questions::` matches `run_questions::`. The spike runs `cli-a` with positive filters and `cli-b` with `--skip <A module>::` for each A module, and keeps the B list only for the guard. The mission says "the workflow names the modules of each group as filters"; it should say this.
3. The guard must also fail when an A filter catches a test of a module outside A (the spike's guard does), and must not require tests in helper modules: `common` has none, so it is in no list.
4. The guard step compiles the CLI test binary, so the test step of `cli-a` shows 0.09 s of compile. The checklist line comparing compile times of the first two runs should read the job or guard step times (92 s cold, 10 to 12 s warm).
5. The cost sentence in DEC-0095 ("stay of the same order") should give the measured ratio: about 1.25 to 1.3 times warm, about 1.9 times cold.
6. The 12.2-minute baseline is one run; the latest successful run took 15.3 minutes and others 11.7 to 12.2. The before and after of the report should name the runs compared.
7. Cache across branches: caches saved by a PR are scoped to its ref, and the first run of a new PR restores one only if the base branch saved it. Not tested; the mission's "second run restores the cache" is the right check.
8. A GitHub incident dropped two pushes' runs here; the "three consecutive runs" item may need a retry for that reason.
9. Not done here: the guard-failure scratch commit, the local `cargo test` timings, the fmt and clippy of the workflow's Cargo.toml change (only `cargo metadata` was run).
