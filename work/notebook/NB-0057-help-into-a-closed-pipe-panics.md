+++
id = "NB-0057"
status = "fixed"
fixed_by = "8733fe9, MIS-0015"
source = "MIS-0011 review 1, note 3"
file = "crates/minifactory-cli/src/main.rs"
commit = "73f78ee"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Pre-existing, not introduced by MIS-0011. `minifactory decision --help | head -12` panics in `minifactory::usage` (`main.rs:128`): `failed printing to stdout: Broken pipe (os error 32)`, with a backtrace on stderr. Printing help into a pipe closed early is normal use. The `Output` path of the read commands does not panic (`search étape | head -1` exits 0).

A later mission would write the usage text with `writeln!` and treat a broken pipe as a normal end: a few lines and a test.
