//! `minifactory events`, run as the compiled binary. One module, in `cfg(test)` as the
//! `cli` tests are, so the test rules of clippy.toml apply to its helpers.

#[cfg(test)]
#[path = "support/mod.rs"]
mod support;
#[cfg(test)]
#[path = "events/events.rs"]
mod events;
