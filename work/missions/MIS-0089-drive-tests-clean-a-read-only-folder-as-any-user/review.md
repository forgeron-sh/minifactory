# MIS-0089 review 1

Reviewed head: 594854f (starting commit b3a4357). Lane: light.

**Verdict: valid.** No blocking finding, no chore.

## Commands

- Unprivileged run (`runnb.sh`, `setpriv` uid/gid 65534, binaries copied readable, own HOME and TMPDIR, `--test-threads=1`):
  - 594854f as nobody: 3 passed, 0 failed.
  - 594854f as root: 3 passed, 0 failed.
  - b3a4357 as nobody (rebuilt, same script): 3 failed, 0 passed. The three tests named in the mission fail, as in CI.
- `cargo fmt --check -p minifactory-cli`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p minifactory-cli --test cli drive` (root): 97 passed, 0 failed.

## Checklist

| Line | Result |
| --- | --- |
| Three tests pass as nobody and root; fail as nobody on the start | Confirmed by the runs above. |
| No drive-folder removal ends in `.ok()` | Confirmed: the only `remove_dir_all` in the three tests' helpers is inside `remove_folder`, ending in a panic naming the path. The `.ok()` left on the `heads` file is not a folder. Line 366 is another test's removal of a scratch folder, unchanged and out of scope. |
| No assertion changed | Confirmed by `git diff`: only removal lines changed. |
| Diff lists only `drive.rs` and `report.md` | Confirmed (2 files). |
| fmt, clippy, drive tests | Confirmed. |
| Report maps lines to commands | Yes. |

## Cause and hiding

The stated cause is real: reverting to b3a4357 reproduces the failure only as non-root, and the fix makes the same runs pass. `remove_folder` makes every directory under the folder owner-writable (symlinked directories are not entered), then removes it and panics on error. A missing folder is skipped, which matches the old `.ok()` for that case. In `saves`, the first removal (restore refused) was already `unwrap()` and now uses the helper too. No removal hides an error.

## Process

Only `drive.rs` and the report changed, inside `touches`. No dependency added. Panics and unwrap are in test code, allowed by the rules.

## Notebook candidates

None.

## Notebook upkeep

No open note on this mission's files was checked beyond the mission's context.
