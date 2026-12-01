+++
id = "NB-0225"
status = "fixed"
source = "test from scratch 2026-12-01, greet, SES-0009"
file = "crates/minifactory-cli/src/drive.rs"
commit = "0933c05"
kind = "risk"
actor = "normal use"
evidence = "seen twice: SES-0009 (merge round coder after reviewer SES-0008) and SES-0015 (merge round coder after reviewer SES-0014) both found the drive folder read-only; the second said so in its question: could not write fixes/merge-1/notes.md because the drive folder is read-only"
disposition = "fixed by MIS-0072 at a26bda9: no coder or fixer session restored the drive, so a folder left read-only by a reviewer stayed so; each session now fits the folder to its role"
+++

A merge round coder could not append to a finished milestone's notes. Cause not established.
