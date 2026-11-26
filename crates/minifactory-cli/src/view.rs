//! `minifactory view`: a full-screen, read-only terminal view of what runs, what waits on
//! the human, what is queued and what was done (DEC-0027).

mod app;
mod draw;
mod model;

#[cfg(test)]
mod screen_tests;
#[cfg(test)]
mod tests;

use std::io::{self, IsTerminal, Write};
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{self, Event, KeyEvent};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use minifactory_model::Timestamp;
use ratatui::Terminal;
use ratatui::backend::{Backend, CrosstermBackend};

use crate::failure::Failure;
use crate::output::Output;

use self::app::{App, Flow, action};
use self::draw::draw;
use self::model::Snapshot;

/// How often the store is read again (DEC-0027).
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

/// The keys of the terminal.
struct Keys;

impl Input for Keys {
    fn next(&mut self, wait: Duration) -> io::Result<Next> {
        if !event::poll(wait)? {
            return Ok(Next::Timeout);
        }
        Ok(match event::read()? {
            Event::Key(key) => Next::Key(key),
            // A resize, a paste, focus: nothing to do but draw again.
            _ => Next::Other,
        })
    }
}

/// Writes what puts the terminal back as it was found.
pub fn leave<W: Write>(out: &mut W) -> io::Result<()> {
    crossterm::execute!(out, LeaveAlternateScreen, crossterm::cursor::Show)
}

/// Takes the alternate screen, and raw mode when `raw`, runs `body`, and gives both back on
/// every way out: its result, its error and its panic, which then goes on. `raw` is off
/// only for a writer that is not a terminal.
pub fn scoped<W: Write, T>(
    out: &mut W,
    raw: bool,
    body: impl FnOnce(&mut W) -> Result<T>,
) -> Result<T> {
    let entered = if raw { enable_raw_mode() } else { Ok(()) }
        .and_then(|()| crossterm::execute!(out, EnterAlternateScreen));
    let result = match entered {
        Ok(()) => panic::catch_unwind(AssertUnwindSafe(|| body(out))),
        Err(err) => Ok(Err(Failure::new("cannot take the screen", err, None).into())),
    };
    let left = leave(out);
    if raw {
        disable_raw_mode().ok();
    }
    match result {
        Err(payload) => panic::resume_unwind(payload),
        Ok(Err(err)) => Err(err),
        Ok(Ok(value)) => left
            .map(|()| value)
            .map_err(|err| Failure::new("cannot restore the terminal", err, None).into()),
    }
}

/// Reads the store, draws, and acts on keys until the human quits. The store is read
/// again every [`REFRESH`] and on `r`; an error from the store ends the view.
pub fn event_loop<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    read: &mut impl FnMut(Timestamp) -> Result<Snapshot, Failure>,
) -> Result<()> {
    let mut app = App::new(read(crate::write::now())?);
    let mut last = Instant::now();
    loop {
        terminal
            .draw(|frame| draw(frame, &app))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        let next = input.next(REFRESH.saturating_sub(last.elapsed()))?;
        let mut reread = matches!(next, Next::Timeout);
        if let Next::Key(key) = next
            && let Some(action) = action(key)
        {
            match app.handle(action) {
                Flow::Quit => return Ok(()),
                Flow::Reread => reread = true,
                Flow::Continue => {}
            }
        }
        if reread || last.elapsed() >= REFRESH {
            app.refresh(read(crate::write::now())?);
            last = Instant::now();
        }
    }
}

pub fn run() -> Result<Output> {
    if !io::stdout().is_terminal() {
        return Err(Failure::new(
            "view needs a terminal",
            "stdout is not one",
            Some("use minifactory inbox or minifactory list missions".to_owned()),
        )
        .into());
    }
    let store = crate::init::open()?;
    // A panic puts the terminal back before its message is written, or the message is
    // lost in the alternate screen.
    let previous = Arc::new(panic::take_hook());
    let outer = Arc::clone(&previous);
    panic::set_hook(Box::new(move |info| {
        disable_raw_mode().ok();
        leave(&mut io::stdout()).ok();
        outer(info);
    }));
    let shown = scoped(&mut io::stdout(), true, |_| {
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        event_loop(&mut terminal, &mut Keys, &mut |now| {
            model::read(&store, now)
        })
    });
    panic::set_hook(Box::new(move |info| previous(info)));
    shown?;
    Ok(Output::new(Vec::new(), serde_json::json!({})))
}
