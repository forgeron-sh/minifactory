//! The sync thread against a server started in the test process, with a proxy between
//! them that tests cut and hold. One module, in `cfg(test)` as the `cache` tests are.

#[cfg(test)]
#[path = "sync/sync.rs"]
mod sync;
