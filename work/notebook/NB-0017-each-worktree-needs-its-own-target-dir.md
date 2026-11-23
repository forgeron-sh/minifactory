+++
id = "NB-0017"
status = "open"
source = "MIS-0003 reviews 2 and 3"
file = "review method"
commit = "review-2 and review-3"
+++

Two checkouts of the same repository give a workspace member the same artifact hash, because cargo hashes its path relative to the workspace root, and files carry the commit's mtime. A shared `CARGO_TARGET_DIR` can run another commit's stale test binary and report the wrong result. Give each checkout its own target directory.
