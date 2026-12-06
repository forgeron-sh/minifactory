+++
id = "NB-0155"
status = "obsolete"
source = "MIS-0044 review 1"
file = "crates/minifactory-store/src/stored.rs"
commit = "0a43c7e"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Stored::refused_by_append` is a public, hidden method with a default on the public sealed trait `Stored`, added so `Store::append` can name a refusal without a new type. The mission said the public API grows only by `DriveSave::role`. A caller can name it but not implement it. If that is wrong, a later mission moves it behind a private sealed trait; small.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: API shape only; the trait is sealed, so no caller can implement it (`minifactory-store/src/stored.rs:113`)
