+++
id = "NB-0077"
status = "fixed"
source = "MIS-0018 review 1, note 5"
file = "crates/minifactory-cli/src/drive.rs"
commit = "3e3b621"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`drive clean` without an identifier calls `clean_drive` once per drive, and each call with an authority fetches from it, then pushes twice for each drive cleaned. With many drives that is one fetch per drive, skipped ones included. Correct, only slow; the mission does not ask for one fetch.

A later mission could fetch once and check eligibility before taking each drive; medium, since the lock is held per drive.

Fixed by MIS-0048 (`2d80941`, valid at review 1, 2026-11-27).
