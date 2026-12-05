+++
id = "NB-0037"
status = "fixed"
source = "MIS-0007 review"
file = "crates/minifactory-store/src/hash.rs"
commit = "c91776c"
+++

content_hash follows a link in the working tree to a directory outside it, so the recorded hash covers a file outside the tree that --files refuses when given directly.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
