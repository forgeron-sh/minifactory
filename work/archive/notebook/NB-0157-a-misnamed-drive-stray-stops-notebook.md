+++
id = "NB-0157"
status = "fixed"
source = "MIS-0046 review 1, note 1"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "03a76d2"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "MIS-0095"
+++

`find` fails with "cannot tell whether a drive named notebook exists" on the first stray of the drive listing when no readable drive is named `notebook`. A stray the store skips only because of its ref name (not a drive that could be the notebook) stops `notebook` the same way, and the fix it gives is `minifactory list drives`. Produced by a hand-made ref under the drives namespace with a name the store does not accept. Read only: I did not make such a ref.

A later mission could tell a stray of the drives namespace that is an unparseable identifier from one that is misnamed, and fail only on the first. Small.
