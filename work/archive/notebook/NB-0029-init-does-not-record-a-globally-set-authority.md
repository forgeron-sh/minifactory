+++
id = "NB-0029"
status = "fixed"
source = "MIS-0006 review"
file = "crates/minifactory-store/src/lib.rs"
commit = "d858806"
+++

`Store::authority` reads the merged config, global included, so a user with `minifactory.authority` set globally gets no local entry from `init`. It still syncs, but the repository does not record its own authority.

Fixed by MIS-0045 (`65aa101`, valid at review 1, 2026-11-27).
