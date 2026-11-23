+++
id = "NB-0041"
status = "open"
source = "MIS-0009-review"
file = ".github/workflows/ci.yml"
commit = "c1a4ae4"
+++

The flake came from CI running a git twelve minor versions ahead of the agents machine (2.55 against 2.43), and nothing in the repository says which git the store is tested against. Record it in the CI log, or test on both.
