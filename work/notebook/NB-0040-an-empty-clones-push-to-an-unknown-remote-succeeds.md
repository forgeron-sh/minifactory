+++
id = "NB-0040"
status = "open"
source = "MIS-0009-review"
file = "crates/minifactory-store/src/transport.rs"
commit = "c1a4ae4"
+++

Since MIS-0009 an empty clone push runs no git, so a push to an unknown remote returns Ok without a word. Nothing calls push alone and sync still reports it through the fetch. A future caller of push alone would lose that error.
