//! `replay`: a frozen case of the replay set (DEC-0088) run under an instructions version and a
//! model. Nothing runs on this machine (DEC-0110): the command checks what it was given and
//! asks the server, which has no queue yet, so the request is refused and nothing is written.

use std::path::Path;

use anyhow::Result;
use minifactory_model::ModelName;
use minifactory_model::replay::ReplayCase;

use crate::failure::Failure;
use crate::output::Output;

pub fn run(case: &Path, instructions: &str, model: &str) -> Result<Output> {
    let what = format!("cannot replay {}", case.display());
    let text = std::fs::read_to_string(case).map_err(|err| {
        Failure::new(
            what.clone(),
            format!("the case file cannot be read: {err}"),
            None,
        )
    })?;
    let case = ReplayCase::parse(&text).map_err(|err| Failure::new(what.clone(), err, None))?;
    model.parse::<ModelName>().map_err(|err| {
        Failure::new(
            what.clone(),
            err,
            Some("name the model as agent.toml does".to_owned()),
        )
    })?;
    if instructions.trim().is_empty() {
        return Err(Failure::new(what, "--instructions names no version", None).into());
    }
    Err(Failure::new(
        what,
        format!(
            "queue not available yet: the server takes no replay job for {}",
            case.name()
        ),
        None,
    )
    .into())
}
