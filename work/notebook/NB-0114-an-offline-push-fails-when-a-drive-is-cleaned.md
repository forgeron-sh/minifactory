+++
id = "NB-0114"
status = "obsolete"
source = "MIS-0033 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "5ca98c6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Store::push` with nothing to send used to return `Ok` without touching the remote. When a drive is cleaned here it now runs an `ls-remote` and fails if the authority is unreachable, so an offline `run` heartbeat reports a failure it did not report before. This is what the mission asks (NB-0107), at the cost of one `ls-remote` per push.

Nothing to do unless the heartbeat's warning proves noisy.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: the cost the mission chose (NB-0107); the note says "nothing to do unless the heartbeat's warning proves noisy", and nothing showed it is
