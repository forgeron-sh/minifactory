//! `minifactory note`: the six note types of DEC-0046, written and moved through the store.

use anyhow::Result;

use crate::cli::NoteWrite;
use crate::failure::Failure;
use crate::output::Output;

fn unbuilt() -> Result<Output> {
    Err(Failure::new("cannot run note", "not built yet", None).into())
}

pub fn write(_args: &NoteWrite) -> Result<Output> {
    unbuilt()
}

pub fn claim(_id: &str, _link: &str) -> Result<Output> {
    unbuilt()
}

pub fn fix(_id: &str) -> Result<Output> {
    unbuilt()
}

pub fn mitigate(_id: &str) -> Result<Output> {
    unbuilt()
}

pub fn obsolete(_id: &str, _reason: &str) -> Result<Output> {
    unbuilt()
}

pub fn archive(_id: &str) -> Result<Output> {
    unbuilt()
}

pub fn move_to_project(_id: &str) -> Result<Output> {
    unbuilt()
}

pub fn accept(_id: &str) -> Result<Output> {
    unbuilt()
}

pub fn acknowledge(_id: &str) -> Result<Output> {
    unbuilt()
}

pub fn close(_id: &str) -> Result<Output> {
    unbuilt()
}
