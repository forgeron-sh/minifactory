//! `minifactory rules` and the run of the rules of DEC-0050 after a note or a verdict.

use anyhow::Result;

use crate::failure::Failure;
use crate::output::Output;

/// `minifactory rules check`.
pub fn check() -> Result<Output> {
    Err(Failure::new("cannot check the rules", "not built yet", None).into())
}
