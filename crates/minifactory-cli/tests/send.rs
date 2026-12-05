//! `minifactory events ingest` against a project server: events leave the machine
//! scrubbed, through the spool, and the server stores each once (MIS-0175). One module,
//! in `cfg(test)` as the `cli` tests are, so the test rules of clippy.toml apply.

#[cfg(test)]
#[path = "send/send.rs"]
mod send;
