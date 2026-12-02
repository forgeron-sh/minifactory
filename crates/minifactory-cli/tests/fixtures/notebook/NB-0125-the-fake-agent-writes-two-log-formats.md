+++
id = "NB-0125"
status = "obsolete"
source = "MIS-0032 review 4, note 2 (fixer's candidate)"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "4273801"
kind = "smell"
actor = "none"
evidence = "read only"
disposition = "none"
+++

The fake agent writes two log formats: four words per line in `AGENT_LOG` (`Fx::log`) and `<what> <tick>` in `ticks` (`Fx::ticks`). One tagged format would be simpler if the agent grows again.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: a test-helper smell with no behaviour at stake
