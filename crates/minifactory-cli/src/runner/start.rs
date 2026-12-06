//! `minifactory runner start`: reads the machine, the agents and the projects of this
//! computer, and serves until told to stop.

use anyhow::Result;
use serde_json::json;

use super::{Serve, Stop, Target, Tuning};
use crate::failure::Failure;
use crate::machine::{self, Machine};
use crate::output::Output;
use crate::overview::projects;
use minifactory_cli::connection::{self, ProjectUrl, SERVER_KEY};

/// The clone of each project of the machine, found by the address its git config records.
fn targets_of(machine: &Machine, what: &str) -> Result<Vec<Target>, Failure> {
    let file = projects::path()?;
    let clones = projects::load(&file)?;
    let mut recorded: Vec<(String, std::path::PathBuf)> = Vec::new();
    for clone in &clones {
        let Ok(store) = crate::state::Store::open(&clone.path) else {
            continue;
        };
        if let Ok(Some(address)) = store.config_value(SERVER_KEY) {
            recorded.push((address.trim_end_matches('/').to_owned(), clone.path.clone()));
        }
    }
    let mut targets = Vec::new();
    for project in &machine.projects {
        let wanted = project.url.trim_end_matches('/');
        let url = ProjectUrl::parse(wanted).map_err(|err| Failure::new(what, err, None))?;
        let root = recorded
            .iter()
            .find(|(address, _)| address == wanted)
            .map(|(_, path)| path.clone())
            .ok_or_else(|| {
                Failure::new(
                    what,
                    format!("no project of {} lists a clone of {wanted}", file.display()),
                    Some(format!(
                        "add the clone to {} and run minifactory project add {wanted} in it",
                        file.display()
                    )),
                )
            })?;
        let token =
            connection::token_for(&url.server).map_err(|err| Failure::new(what, err, None))?;
        let client = minifactory_cli::client::Client::new(&url.server, &url.project, &token)
            .map_err(|err| Failure::new(what, err, None))?;
        targets.push(Target {
            url: wanted.to_owned(),
            server: url.server,
            slug: url.project,
            root,
            client,
        });
    }
    Ok(targets)
}

/// Counts the interrupts and terminations this process receives into `stop`.
#[cfg(unix)]
fn watch_signals(stop: std::sync::Arc<Stop>) -> Result<(), Failure> {
    use signal_hook::consts::{SIGINT, SIGTERM};
    let mut signals = signal_hook::iterator::Signals::new([SIGINT, SIGTERM])
        .map_err(|err| Failure::new("cannot watch for signals", err, None))?;
    std::thread::spawn(move || {
        for _ in signals.forever() {
            stop.request();
        }
    });
    Ok(())
}

#[cfg(not(unix))]
fn watch_signals(_stop: std::sync::Arc<Stop>) -> Result<(), Failure> {
    Ok(())
}

pub fn start() -> Result<Output> {
    let what = "cannot start the runner";
    let machine = machine::load(what)?;
    let agents = crate::run::agent_file(what)?;
    let places = crate::events::Places::from_env()?;
    let targets = targets_of(&machine, what)?;
    let stop = std::sync::Arc::new(Stop::default());
    watch_signals(std::sync::Arc::clone(&stop))?;
    let serve = Serve {
        machine: &machine,
        agents: &agents,
        targets,
        tuning: Tuning::default(),
        spool: places.data().join("spool"),
    };
    serve.run(&stop);
    Ok(Output::new(
        vec![format!("runner of {} stopped", machine.name)],
        json!({ "machine": machine.name }),
    ))
}
