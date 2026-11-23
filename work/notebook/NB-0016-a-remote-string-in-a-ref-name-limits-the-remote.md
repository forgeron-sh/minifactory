+++
id = "NB-0016"
status = "open"
source = "MIS-0003 reviews 2 and 3"
file = "crates/minifactory-store/src/transport.rs"
commit = "e25f871"
+++

Embedding a remote's string in a ref name (`refs/remotes/<remote>/...`) limits the remote to names that are valid ref components: URLs and paths fail `fetch` with "invalid refspec" while `push` to the same string succeeds. The CLI must resolve the authority to a configured remote name. (Addressed by MIS-0006 milestone 2.)
