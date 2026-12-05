//! `minifactory view --all`: one read-only line per project of `projects.toml` (DEC-0030).

pub(crate) mod model;
pub(crate) mod projects;
mod screen;

#[cfg(test)]
mod model_tests;
#[cfg(test)]
mod projects_tests;
#[cfg(test)]
mod screen_tests;

use std::io::{self, IsTerminal};
use std::panic;
use std::sync::Arc;

use anyhow::Result;
use crossterm::terminal::disable_raw_mode;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use crate::failure::Failure;
use crate::output::Output;

use self::model::{Line, read_all};
use self::projects::Project;
use self::screen::overview_loop_on;
use crate::session::Watch;
use crate::view::{Exit, Keys, leave, scoped};

/// The overview as printed: one line per project, or one JSON value.
pub fn printed(lines: &[Line]) -> Output {
    let width = lines
        .iter()
        .map(|line| line.name.chars().count())
        .max()
        .unwrap_or(0);
    Output::new(
        lines.iter().flat_map(Line::plain).collect(),
        serde_json::json!({ "projects": lines.iter().map(Line::json).collect::<Vec<_>>() }),
    )
    .with_human(lines.iter().flat_map(|line| line.human(width)).collect())
}

pub fn run(json: bool) -> Result<Output> {
    let file = projects::path()?;
    let projects = projects::load(&file)?;
    if json || !std::io::stdout().is_terminal() {
        return Ok(printed(&read_all(&projects, crate::write::now())));
    }
    screen(&projects)
}

/// Takes the terminal as `view` does, and gives it back on every way out.
fn screen(projects: &[Project]) -> Result<Output> {
    // Held from before the screen is taken to after it is given back: a TERM or HUP in
    // between is caught, so the terminal is restored (DEC-0026).
    let watch = Watch::start().map_err(|why| Failure::new("cannot catch signals", why, None))?;
    // A panic puts the terminal back before its message is written, or the message is
    // lost in the alternate screen.
    let previous = Arc::new(panic::take_hook());
    let outer = Arc::clone(&previous);
    panic::set_hook(Box::new(move |info| {
        disable_raw_mode().ok();
        leave(&mut io::stdout()).ok();
        outer(info);
    }));
    let agent = projects::path_of(crate::run::CONFIG).map_err(|failure| failure.to_string());
    let shown = scoped(&mut io::stdout(), true, |_| {
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        // Without a data directory the projects are read on a timer, as before.
        let places = crate::events::Places::from_env().ok();
        let exit = overview_loop_on(
            &mut terminal,
            &mut Keys::new(&|| watch.raised()),
            projects,
            &agent,
            &|| watch.pending(),
            places.as_ref().map(crate::events::Places::data),
        );
        crate::view::end_if_gone(terminal, &exit);
        exit
    });
    panic::set_hook(Box::new(move |info| previous(info)));
    let output = Output::new(Vec::new(), serde_json::json!({}));
    Ok(match shown? {
        Exit::Quit | Exit::Interrupt => output,
        // The exit code of a process the signal ended, as `run` gives it.
        Exit::Signal(code) => output.with_code(code),
        Exit::Hangup => output.with_code(129),
    })
}
