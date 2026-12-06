+++
id = "NB-0152"
status = "fixed"
source = "MIS-0045 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "65aa101"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "MIS-0095, DEC-0053"
+++

`readable_refs` now reads every ref under `refs/minifactory/`, the content refs of cleaned drives included. Before, `snapshot_refspecs` skipped a cleaned drive's content ref without reading it. A broken loose file at that ref now blocks every `push` and `sync` until the file is fixed, although git would not have sent it (the exclusion refspec covers it). Mission line 2 read literally ("a broken loose ref") asks for this, so it does not block.

A later mission would skip cleaned content refs in the sync check as well. Small.
