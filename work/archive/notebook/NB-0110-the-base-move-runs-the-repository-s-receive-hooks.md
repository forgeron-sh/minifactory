+++
id = "NB-0110"
status = "fixed"
source = "MIS-0031 review 1, note 1"
file = "crates/minifactory-store/src/merge.rs"
commit = "a441367"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`move_base`, when the base is checked out nowhere, pushes the repository to itself. The local transport does not pass the `-c core.hooksPath=/dev/null` of the store's helper to `receive-pack`, so the repository's own `pre-receive`, `update`, `reference-transaction`, `post-receive` and `post-update` hooks run during the move, while the fast-forward path and the rest of the store run none. Reproduced with a failing `pre-receive` in `.git/hooks`: the move is refused (`pre-receive hook declined`) with nothing changed; a hook with side effects would run them. Not blocking: no mission line is false and the refusal is safe. The receive-side hooks of a working repository are rare.

Fix in one line: add `--receive-pack=git -c core.hooksPath=/dev/null receive-pack` to the push; verified by hand that the move then succeeds with the failing hook in place. Plus one store test with a failing `pre-receive`.

Fixed by MIS-0033 (valid at review 1, 2026-11-26), commit 5ca98c6.
