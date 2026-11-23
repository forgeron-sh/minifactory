+++
id = "NB-0011"
status = "open"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/write.rs"
commit = "e25f871"
+++

A ref transaction on the files backend is all-or-none for writers, but readers that take no lock, `git push` included, can see half of it between renames. Atomic local write plus atomic push is not atomic end to end without a lock around both. (Addressed by MIS-0005 milestone 1.)
