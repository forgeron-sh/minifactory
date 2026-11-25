# MIS-0015 review

Reviewed head: `0a3089a8e360f4f871d04b849f676b56ecbaf9c1` on `claude/mis-0015-closed-pipe` (base `claude/charming-keller-nq6s5p`). The standard is `mission.md` at that head. Lane `light`.

Review started 2026-11-25 16:07 UTC, finished 16:11 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands.

## Commands

At `0a3089a`:

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 48, 145, 174, 0, 121, 0, 1 and 2 tests, 491 in all, 0 failed |
| `grep -nE '\b(e?print(ln)?!)' crates/minifactory-cli/src/main.rs` | prints nothing (exit 1) |
| `cargo test -p minifactory-cli --test cli pipe` at the tests commit `6f5d1cb` (old `main.rs`, separate worktree) | 4 failed, 1 passed (the preserved-behaviour guard) |

## Checklist

P is `crates/minifactory-cli/tests/cli/pipe.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| `decision --help` and `--version`, stdout closed, exit 1, no panic, tests fail before | P `help_into_a_closed_stdout_exits_1_without_a_panic`, `version_into_a_closed_stdout_exits_1_without_a_panic`; both fail at `6f5d1cb` | yes |
| Failure with stderr closed; failure with `--json` and stdout closed, exit 1, no panic | P `a_failure_into_a_closed_stderr_exits_1_without_a_panic` (exit 1 is the proof, the old code exits 101; stderr is closed so its text cannot be checked), `a_json_failure_into_a_closed_stdout_exits_1_without_a_panic`; both fail at `6f5d1cb` | yes |
| Preserved behaviour: help exits 0, same text; existing tests unchanged and pass | P `help_with_both_streams_open_exits_0_and_prints_the_help` (exit 0, `Usage`, `propose`, empty stderr); no existing test file changed except one `mod pipe;` line in `tests/cli/main.rs`; suite passes | yes. The test checks fragments, not the whole text (note 1); I compared the old and new binaries byte for byte on `decision --help`, `--help`, `--version` and `show --help`: identical |
| No print macros in `main.rs` | the grep above | yes |
| fmt, clippy, tests, code rules | commands above; new non-test code has no unwrap, panic, `let _ =` or unchecked index; the dropped stderr error uses `.ok()` with a why-comment, as the accepted risk allows | yes |
| Report maps each line to its proof | `report.md`, Checklist table and Commands | yes |

## What I tried to break

Review focus: a print macro left in `main.rs`. The grep prints nothing; I also read the whole diff of `usage`, `print`, `fail` and the new `say`: every write goes through a locked handle.

By hand, with the binary at `0a3089a`, in an initialised repository:

- `minifactory --version | true`: codes `1 0`, nothing on stderr.
- `minifactory --json show MIS-9999 2>err | true`: codes `1 0`, the failure line in `err`, no panic.
- `minifactory show MIS-9999 2>&1 >/dev/null | true` (stderr into a closed pipe): codes `1 0`.
- `minifactory --nope 2>&1 >/dev/null | true` (usage error into a closed stderr): codes `1 0`.
- `minifactory show MIS-9999 2>&-` (stderr descriptor closed, not a pipe): exit 1.
- `minifactory decision --help >/dev/full` (full disk): exit 1, no panic.
- `minifactory decision --help | head -1`: first line printed, codes `0 0`: the help fits the pipe buffer before `head` exits, so the write succeeds; this is correct, not a defect.

No attempt produced a panic or a wrong exit code.

## Process checks

- Tests before code: `6f5d1cb` (tests) precedes `8733fe9` (code), then `0a3089a` (report). Branch not moving: remote head equals the reviewed commit.
- Touches: the diff changes `src/main.rs`, `tests/cli/pipe.rs`, `tests/cli/main.rs` and the mission's `report.md`; all inside `touches` (the report is the mission's own output).
- Dependencies: no change to any `Cargo.toml` or `Cargo.lock`.
- No assertion weakened: no existing test line removed or changed.

## Notebook candidates

1.

```markdown
+++
id = "NB-0063"
status = "open"
source = "MIS-0015 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/pipe.rs"
commit = "0a3089a"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The checklist line "help exits 0 and prints the same text" is covered by `help_with_both_streams_open_exits_0_and_prints_the_help`, which checks `Usage`, `propose` and an empty stderr, not the whole text. A change that altered the help text while keeping those fragments would pass. At `0a3089a` the text is identical to the old binary's (compared byte for byte by the reviewer), so the line holds; only the test is weaker than the line. It does not block: no wrong result exists to reproduce.

A later mission could snapshot the help text, or compare it with clap's `render_help`: a few lines.
```

2.

```markdown
+++
id = "NB-0064"
status = "open"
source = "MIS-0015 review 1, note 2 (coder's report)"
file = "crates/minifactory-cli/tests/cli/pipe.rs"
commit = "0a3089a"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`tests/cli/pipe.rs` spawns `sh -c 'read _; exec "$0" "$@"'` and relies on POSIX pipe semantics, but is not gated on `cfg(unix)` as `tests/cli/run.rs` is. On a platform without `sh` the five tests would fail at spawn. The repository runs on Linux today, so nothing fails now.

Add `#[cfg(unix)]` on the module line in `tests/cli/main.rs` if the suite is ever run on Windows: one line.
```

## Notebook upkeep

- NB-0057 (`crates/minifactory-cli/src/main.rs`, help into a closed pipe panics): propose `fixed` by `8733fe9`. `decision --help` and `--version` into a closed stdout now exit 1 without a panic, shown by `pipe::help_into_a_closed_stdout_exits_1_without_a_panic` and `pipe::version_into_a_closed_stdout_exits_1_without_a_panic`.

No other open note names a file this mission touched.
