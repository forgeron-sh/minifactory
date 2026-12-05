+++
id = "NB-0041"
status = "fixed"
source = "MIS-0009-review"
file = ".github/workflows/ci.yml"
commit = "8e2b8cf"
+++

The flake came from CI running a git twelve minor versions ahead of the agents machine (2.55 against 2.43), and nothing in the repository says which git the store is tested against. Record it in the CI log, or test on both.

Closed as fixed by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: CI prints `git --version` (`.github/workflows/ci.yml:30-33`, `8e2b8cf`), which is what the note asks ("record it in the CI log, or test on both")
