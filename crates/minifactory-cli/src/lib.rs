//! The pieces of the `minifactory` binary that the binary's own integration tests share:
//! the client of the project server, the address and token of a project, and the state
//! the commands read and write through them.

pub mod client;
pub mod connection;
pub mod state;
