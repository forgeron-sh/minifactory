//! The cache of the CLI against a server started in the test process. One module, in
//! `cfg(test)` as the `client` tests are, so the test rules of clippy.toml apply.

#[cfg(test)]
#[path = "cache/cache.rs"]
mod cache;
