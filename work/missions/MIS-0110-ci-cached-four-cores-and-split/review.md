# MIS-0110 review

Reviewed head: `273b4c3` (MIS-0110 diff `902b995..7dd1726`, coder head `b5ba8d7`). Lane `light`.

**Verdict: valid.** No blocking finding, no chore.

## Checks (DEC-0093)

Case applied: head code is the recorded commit `7dd1726` (diff touches only `.github/workflows/ci.yml` and `Cargo.toml`, both inside `touches`; `Cargo.lock` unchanged), `notes/checks.md` is complete, and CI on the session branch is green on `fad5e7c` and `91da685`. The whole suite was not rerun. No Rust code changed, so fmt and clippy are covered by the record and by the `lint` job.

## Checklist

| line | verified by |
|---|---|
| Four jobs in parallel on `blacksmith-4vcpu-ubuntu-2404` | runs 46996699708 and 46998602317: `lint`, `core`, `cli-a`, `cli-b`, label as required, started within 1 s, all `success` |
| Every old step has a counterpart | `git diff`: fmt, clippy, Windows check in `lint`; model, store, binary units in `core`; CLI end to end in `cli-a`/`cli-b`; each test step keeps `timeout -k 15 600` and `timeout-minutes: 12` |
| Counts sum to the base | run 1 logs: `cli-a` 410 passed (576 filtered), `cli-b` 575 passed + 1 ignored (410 filtered): 986, the base binary's 985 + 1 ignored |
| Guard | run locally against the built `cli` binary (see below); in CI the guard step passed silently in both runs |
| Shared cache, compile shorter | both runs: `shared-key: tests`; `save-if` true only in `cli-a` (`core`, `cli-b` log `save-if: false`); run 1 "No cache found", run 2 "Cache hit ... full match: true" in `cli-a` and `cli-b` and `core`; `lint` uses `key: lint` |
| Groups within a quarter | CI: A 71.78 s, B 63.49 s (run 1); A 69.68 s, B 59.39 s (run 2): ratio 1.13 to 1.17. Local record: 109.84 s and 122.16 s |
| Job and wall times | report's run 1 and run 2 job times match the API start and end times (lint 104/26 s, core 183/98 s, cli-a 163/93 s, cli-b 167/85 s) |
| Local suite, fmt, clippy | `notes/checks.md` on `7dd1726`, complete and passing |

## Guard attacks (local, `cli-917bd9ee074d3a55`, step text extracted from the yaml, bash `-eo pipefail`)

- Real lists: rc 0, no output.
- `worktree` removed from A: `module worktree is in 0 lists, expected 1`, rc 1.
- `view` added to A and removed from B: `a filter of cli-a catches module overview` and `... review`, rc 1.
- `agents` added to A, left in B: `module agents is in 2 lists, expected 1`, rc 1.
- `pipe` removed from B: `module pipe is in 0 lists, expected 1`, rc 1.

Files unchanged afterwards (`git status` clean); no `minifactory view` left running.

## Notes

- Run 46997336439 (`549b0d7`) failed in `lint` on the Windows check (`rustix` unresolved), at a commit that contains another mission's code, not this diff; later runs are green. Not this mission's.
- Dev-profile `opt-level = 2` for dependencies is in `Cargo.toml` as milestone 1 asks.

## Notebook candidates

- `pipe::version_into_a_closed_stdout_exits_1_without_a_panic` failed once under load 11 to 16 (exit 0, expected 1) and passed alone: kind `question`, the coder's candidate stands; not reproduced here, not a block.

## Notebook upkeep

None: no open note names `ci.yml` or `Cargo.toml`.
