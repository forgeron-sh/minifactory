+++
id = "NB-0008"
status = "open"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/write.rs"
commit = "5039c43"
+++

gix's `PreviousValue::MustNotExist` accepts a ref that already holds the new value (`gix-ref` `prepare.rs:126`). Two writers of byte-identical commits then both "create" the ref. Every writer must make its commits unique (the store adds a nonce to the message), and racers in tests must write identical content, or the bug hides. (Any new writer, the CLI included, must do the same.)
