+++
id = "NB-0029"
status = "open"
source = "MIS-0006 review"
file = "crates/minifactory-store/src/lib.rs"
commit = "d858806"
+++

`Store::authority` reads the merged config, global included, so a user with `minifactory.authority` set globally gets no local entry from `init`. It still syncs, but the repository does not record its own authority.
