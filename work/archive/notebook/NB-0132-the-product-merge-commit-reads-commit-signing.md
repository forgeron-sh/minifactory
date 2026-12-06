+++
id = "NB-0132"
status = "fixed"
source = "MIS-0037 review 1, note 2"
file = "crates/minifactory-store/src/merge.rs"
commit = "187f744"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`prepare_merge` makes the merge commit with `git merge --no-ff` through the store's helper, which does not set `commit.gpgsign`. A user whose global configuration signs commits gets a signed merge commit, or, when the signing program fails, a `Rejected` error from `merge` that `prepare_merge` then treats as a conflict or a rejection. Reproduced: the store `merge::` tests run with `GIT_CONFIG_GLOBAL` set to `gpgsign=true`, `gpg.program=false` fail (10 or more). Pre-existing, not touched by MIS-0037; the fixtures were made immune, the product was not.

A later mission decides first whether a signed merge is wanted; if not, `-c commit.gpgsign=false` in the merge's config pairs, small, with a store test under such a configuration.

Fixed by MIS-0039 (valid at review 1, 2026-11-26).
