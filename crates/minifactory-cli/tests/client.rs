//! The client against a server started in the test process. One module, in `cfg(test)`
//! as the `cli` tests are, so the test rules of clippy.toml apply to its helpers.

#[cfg(test)]
#[path = "client/client.rs"]
mod client;
