//! `minifactory drive`: create a drive, and save, restore and compare its folder.

use anyhow::Result;
use minifactory_model::{Layout, Lifetime, Role, Scope};

use crate::failure::Failure;
use crate::output::Output;

fn not_built(command: &str) -> anyhow::Error {
    Failure::new(
        format!("cannot run minifactory {command}"),
        "not built yet",
        None,
    )
    .into()
}

pub fn create(
    _name: &str,
    _scope: Scope,
    _lifetime: Lifetime,
    _layout: Layout,
    _writers: Vec<Role>,
    _readers: Vec<Role>,
) -> Result<Output> {
    Err(not_built("drive create"))
}

pub fn save(_input: &str, _message: Option<&str>) -> Result<Output> {
    Err(not_built("drive save"))
}

pub fn restore(_input: &str) -> Result<Output> {
    Err(not_built("drive restore"))
}

pub fn status(_input: &str) -> Result<Output> {
    Err(not_built("drive status"))
}
