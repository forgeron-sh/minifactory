+++
id = "NB-0040"
status = "fixed"
source = "MIS-0009-review"
file = "crates/minifactory-store/src/transport.rs"
commit = "c1a4ae4"
+++

Since MIS-0009 an empty clone push runs no git, so a push to an unknown remote returns Ok without a word. Nothing calls push alone and sync still reports it through the fetch. A future caller of push alone would lose that error.

Fixed by MIS-0045 (`65aa101`, valid at review 1, 2026-11-27).
