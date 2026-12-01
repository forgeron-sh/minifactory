//! `minifactory notes`: the notes of the six types of DEC-0046, read from the store.

use anyhow::Result;

use crate::cli::NotesArgs;
use crate::failure::Failure;
use crate::output::Output;

pub fn run(_args: &NotesArgs) -> Result<Output> {
    Err(Failure::new("cannot list notes", "not built yet", None).into())
}
