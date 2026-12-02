# MIS-0089 report

The three drive tests now make a drive folder writable before removing it, and a failed removal fails the test. The change is one helper, `remove_folder`, in `crates/minifactory-cli/tests/cli/drive.rs`. It sets owner write and search on every directory under the folder, then calls `remove_dir_all` and panics with the path on error. It replaces the three removals of a drive folder in `saves` and in the initiative test; the `.ok()` on the folder removal is gone. The `.ok()` on the `heads` file removal is untouched: it is not a drive folder. The removal at the "No folder at all" step of another test is outside the three tests and unchanged.

Unprivileged runs used `setpriv --reuid=65534 --regid=65534 --clear-groups`, with the test binary and the `minifactory` binary copied to `/tmp/nb91/debug/` (readable by all), `HOME` and `TMPDIR` set to writable directories there, and `--test-threads=1`.

- Checklist 1. On the starting commit b3a4357, as nobody: 3 failed, 0 passed, with "its folder holds changes that were never saved, which a restore would drop: note.md". After the change: as nobody 3 passed; as root 3 passed.
- Checklist 2. `git diff` shows no remaining `remove_dir_all(folder(...)).ok()`; the only `remove_dir_all` left in the diff is inside the helper, ending in `unwrap_or_else(panic)`.
- Checklist 3. `git diff` touches no assertion; only removal lines changed.
- Checklist 4. The diff lists `drive.rs` and this report.
- Checklist 5. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test -p minifactory-cli --test cli drive`: 97 passed, 0 failed (as root).

Rulings: the helper does not follow symlinks to directories when opening permissions. A missing folder is not an error (the old `.ok()` allowed it).
