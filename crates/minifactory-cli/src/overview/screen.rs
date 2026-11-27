//! The screen of the overview: one line per project, and the view of the one opened.

use anyhow::Result;
use ratatui::Terminal;
use ratatui::backend::Backend;

use super::projects::Project;
use crate::session::Raised;
use crate::view::{Exit, Input};

/// Draws the overview and acts on its keys until the human quits or a signal comes.
pub fn overview_loop<B: Backend>(
    _terminal: &mut Terminal<B>,
    _input: &mut impl Input,
    _projects: &[Project],
    _raised: &dyn Fn() -> Raised,
) -> Result<Exit> {
    Ok(Exit::Quit)
}
