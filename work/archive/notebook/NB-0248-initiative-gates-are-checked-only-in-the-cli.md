+++
id = "NB-0248"
status = "fixed"
source = "MIS-0083 review 1, note 2"
file = "crates/minifactory-store/src/stored.rs"
commit = "94c4f88"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "fixed by MIS-0094"
+++

The three human gates of an initiative are enforced only by the CLI (`require_human` in `crates/minifactory-cli/src/initiative.rs`); a caller of `Writer::append::<Initiative>` appends `Activated`, `Done` or `Abandoned` with any role, and `initiative done`'s check of missions under way is likewise CLI-only. Same shape as `Decision`, and DEC-0010 places the check in the CLI. Not a block: only a caller written to bypass its own gate takes this path.

None needed unless a decision moves gates into the store.
