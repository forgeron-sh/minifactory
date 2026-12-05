+++
id = "NB-0217"
status = "fixed"
source = "MIS-0067 review, candidate 1"
file = "crates/minifactory-cli/Cargo.toml"
commit = "67cf05a"
kind = "wording"
actor = "maintainer"
evidence = "cargo tree: getrandom 0.4.3 (MIT OR Apache-2.0) comes into the normal build through gix-utils; tempfile is a dev-dependency"
disposition = "fixed by MIS-0069 at babeda0"
+++

The comment on the `getrandom` dependency says it was already in the tree through tempfile; it is through gix-utils. The dependency itself is accepted (outside MIS-0067's touches, needed for the agent session id).
