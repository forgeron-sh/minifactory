+++
id = "NB-0017"
status = "obsolete"
source = "MIS-0003 reviews 2 and 3"
file = "review method"
commit = "review-2 and review-3"
+++

Two checkouts of the same repository give a workspace member the same artifact hash, because cargo hashes its path relative to the workspace root, and files carry the commit's mtime. A shared `CARGO_TARGET_DIR` can run another commit's stale test binary and report the wrong result. Give each checkout its own target directory.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: in the reviewer's method, `.claude/skills/review-mission/references/full-lane.md:6` ("A shared build directory runs a stale binary")
