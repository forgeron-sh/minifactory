//! `minifactory view`: a full-screen, read-only terminal view of what runs, what waits on
//! the human, what is queued and what was done (DEC-0027).

mod app;
mod draw;
mod model;

#[cfg(test)]
mod screen_tests;
#[cfg(test)]
mod tests;

use std::io::{self, Write};
use std::time::Duration;

use anyhow::Result;
use crossterm::event::KeyEvent;
use minifactory_model::Timestamp;

use crate::failure::Failure;
use crate::output::Output;

use self::app::App;
use self::model::Snapshot;

/// How often the store is read again.
pub const REFRESH: Duration = Duration::from_secs(2);

/// What the loop waited for.
pub enum Next {
    Key(KeyEvent),
    /// The wait ran out with nothing pressed.
    Timeout,
    /// Something that is not a key, a resize for one: the screen is drawn again.
    Other,
}

/// Where the loop gets its keys.
pub trait Input {
    fn next(&mut self, wait: Duration) -> io::Result<Next>;
}

/// Enters raw mode and the alternate screen, runs `body`, and leaves them on every way
/// out: its result, its error and its panic.
pub fn scoped<W: Write, T>(
    _out: &mut W,
    _raw: bool,
    _body: impl FnOnce(&mut W) -> Result<T>,
) -> Result<T> {
    Err(Failure::new("view", "not built", None).into())
}

/// Writes what puts the terminal back as it was found.
pub fn leave<W: Write>(_out: &mut W) -> io::Result<()> {
    Ok(())
}

/// Reads the store, draws, and acts on keys until the human quits.
pub fn event_loop<B: ratatui::backend::Backend>(
    _terminal: &mut ratatui::Terminal<B>,
    _input: &mut impl Input,
    _read: &mut impl FnMut(Timestamp) -> Result<Snapshot, Failure>,
) -> Result<()> {
    Ok(())
}

pub fn run() -> Result<Output> {
    Ok(Output::new(Vec::new(), serde_json::json!({})))
}

#[expect(dead_code, reason = "the app is built by the loop of the next commit")]
fn _unused(_: App) {}
