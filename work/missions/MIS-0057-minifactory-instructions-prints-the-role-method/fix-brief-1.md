# Fix brief 1 for MIS-0057

Mission MIS-0057, reviewed commit `e2ee9246826e9d1fb35739daa909733a419fa318`, round 1 of 3.

Items in working order: 1.1.

Everything not listed here is a note in the notebook, and is not to be touched in this round. Keep every existing assertion.

### Item 1.1: Tell the coder to read each milestone's body with `show`

- **Blocks because:** the mission says each text is the method of its skill adapted so that "every step that reads or changes the work is a `minifactory` command", and the coder's Phase 1 requires "one row for each ... sentence of the milestone". Neither `minifactory show <MIS-ID>` nor `minifactory board <MIS-ID>` prints a milestone body; the coder text names no command that does.
- **Evidence:** at `e2ee924`, on a scratch project with MIS-0001 and MIL-0001 (body "b"): `minifactory show MIS-0001` lists `milestone  MIL-0001  done  One` as a link only; `minifactory board MIS-0001` prints `1  MIL-0001  planned  One`; `minifactory show MIL-0001` prints `title: One` and the body `b`. `grep -n 'show <MIL' crates/minifactory-cli/instructions/coder.md` finds nothing.
- **Actor:** a `coder` session launched by `minifactory run`, following the text verbatim.
- **Expected:** `coder.md` Phase 0 tells the coder to run `minifactory show <MIL-ID>` for each milestone listed by `minifactory board` and to read its body before writing its contract; it also covers the milestone being resumed (Resuming section) and the fixer text, which reads milestones only through the fix items, is unchanged.
- **Scope:** `crates/minifactory-cli/instructions/coder.md`, and the required-strings unit test in `crates/minifactory-cli/src/instructions.rs` (a new assertion that the coder text holds `minifactory show <MIL-ID>`).
- **Proof of done:** first a unit test asserting the coder text holds `minifactory show <MIL-ID>`, failing at `e2ee924`; then the text change. Commands: `cargo test -p minifactory-cli instructions` and `cargo clippy -p minifactory-cli --all-targets -- -D warnings`.
- **Non-goals:** the wrong claim that `log` shows the last verdict's findings (reviewer, fixer and mission text), the unnamed base of the diff, the example `--allowedTools` and the unenforced `sync` rule; all four are notes in this review.
- **Depends on:** none.
