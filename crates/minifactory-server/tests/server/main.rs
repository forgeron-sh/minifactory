//! The server's tests, in one binary so the fixtures are shared.

#[cfg(test)]
mod backup;
#[cfg(test)]
mod binary;
#[cfg(test)]
mod common;
#[cfg(test)]
mod http;
#[cfg(test)]
mod judge;
#[cfg(test)]
mod mcp;
#[cfg(test)]
mod sync;
#[cfg(test)]
mod tokens;
#[cfg(all(test, feature = "warehouse"))]
mod warehouse;
#[cfg(test)]
mod writer;
