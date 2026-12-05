//! `minifactory report`, run as the compiled binary, with the user's directories in a
//! temporary folder. One module, in `cfg(test)` as the `cli` tests are, so the test
//! rules of clippy.toml apply to its helpers.

#[cfg(test)]
#[path = "report/report.rs"]
mod report;
