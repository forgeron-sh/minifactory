+++
id = "NB-0012"
status = "fixed"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/transport.rs"
commit = "e25f871"
+++

Never put a caller-supplied string where `git` parses options: a remote named `--upload-pack=<cmd>` runs `<cmd>`. Use `--end-of-options`. (Addressed by the first round of fix of MIS-0003.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `--end-of-options` on every git call with a caller value (`transport.rs:265, 431, 576, 608, 622, 681`, `config.rs:95`, `merge.rs:76, 212`); MIS-0003 fix round 1
