//! The first load of a drive against a project in the test process. One module, in
//! `cfg(test)` as the `cache` tests are, so the test rules of clippy.toml apply.

#[cfg(test)]
#[path = "load/load.rs"]
mod load;
