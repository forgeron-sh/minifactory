+++
id = "NB-0019"
status = "open"
source = "MIS-0003 reviews 2 and 3"
file = "crates/minifactory-store/src/stored.rs"
commit = "dd43834"
+++

Rustdoc checks the error code of a `compile_fail,E....` doc test only on a nightly build. On the pinned stable toolchain any compile error passes, so such a test proves the seal only by failing when the snippet compiles. To see the check, run with `RUSTC_BOOTSTRAP=1`.
