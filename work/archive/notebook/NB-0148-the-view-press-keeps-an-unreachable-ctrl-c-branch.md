+++
id = "NB-0148"
status = "obsolete"
source = "MIS-0043 review 1"
file = "crates/minifactory-cli/src/view/app.rs"
commit = "6b015b0"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`App::press` keeps its Ctrl-C branch (`Flow::Quit`), which `view::event_loop` now pre-empts since MIS-0043, so it is reachable only by a direct `press` call. A harmless duplicate with the same answer; a later mission drops it or the loop's check.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: a harmless duplicate with the same answer (`view/app.rs:39, 174`)
