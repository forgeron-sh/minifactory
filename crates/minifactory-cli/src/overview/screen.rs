//! The screen of the overview: one line per project, and the view of the one opened.

use std::time::Instant;

use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use minifactory_model::Timestamp;
use minifactory_store::Store;
use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use super::model::{Line, open, read_all};
use super::projects::Project;
use crate::failure::Failure;
use crate::output::Output;
use crate::session::Raised;
use crate::time::utc;
use crate::view::act::Act;
use crate::view::model::{Snapshot, read};
use crate::view::{Exit, Input, Next, REFRESH, World, event_loop, interrupts};

const CONFIRM: &str =
    "Quit minifactory view --all? Ctrl-C again or y to quit, any other key to stay.";
const KEYS: &str = "up/down move  Enter open  r read now  q quit  Ctrl-C quit (asks first)";

/// What the loop does after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Flow {
    Continue,
    /// Read every project now.
    Reread,
    /// Open the project at this index.
    Open(usize),
    Quit,
}

/// The state of the screen and what each key does to it. No terminal here.
pub(super) struct Screen {
    lines: Vec<Line>,
    selected: usize,
    read_at: Timestamp,
    /// The last error, until the next key.
    status: String,
    /// The quit confirmation is shown, and the next key answers it.
    confirming: bool,
}

impl Screen {
    pub(super) fn new(lines: Vec<Line>, read_at: Timestamp) -> Self {
        Self {
            lines,
            selected: 0,
            read_at,
            status: String::new(),
            confirming: false,
        }
    }

    fn refresh(&mut self, lines: Vec<Line>, read_at: Timestamp) {
        self.lines = lines;
        self.read_at = read_at;
        self.selected = self.selected.min(self.lines.len().saturating_sub(1));
    }

    pub(super) fn press(&mut self, key: KeyEvent) -> Flow {
        // Some terminals send a release too: only the press acts.
        if key.kind == KeyEventKind::Release {
            return Flow::Continue;
        }
        self.status.clear();
        if self.confirming {
            self.confirming = false;
            let yes = key.code == KeyCode::Char('y') && key.modifiers.is_empty();
            return if interrupts(key) || yes {
                Flow::Quit
            } else {
                Flow::Continue
            };
        }
        if interrupts(key) {
            self.confirming = true;
            return Flow::Continue;
        }
        let count = self.lines.len();
        match key.code {
            KeyCode::Up if count > 0 => self.selected = (self.selected + count - 1) % count,
            KeyCode::Down if count > 0 => self.selected = (self.selected + 1) % count,
            KeyCode::Char('r') => return Flow::Reread,
            KeyCode::Char('q') => return Flow::Quit,
            KeyCode::Enter => {
                if let Some(line) = self.lines.get(self.selected) {
                    return match &line.state {
                        Ok(_) => Flow::Open(self.selected),
                        Err(error) => {
                            self.status = format!("{}: {error}", line.name);
                            Flow::Continue
                        }
                    };
                }
            }
            // Nothing else is bound: the overview does not act.
            _ => {}
        }
        Flow::Continue
    }

    pub(super) fn draw(&self, frame: &mut Frame<'_>) {
        self.draw_with(frame, crate::form::reader().colour);
    }

    /// Draws the screen, with colour for the states when `colour` is on.
    pub(super) fn draw_with(&self, frame: &mut Frame<'_>, _colour: bool) {
        let [header, body, status, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let count = self.lines.len();
        let s = if count == 1 { "" } else { "s" };
        frame.render_widget(
            Paragraph::new(format!(
                "minifactory view --all  {count} project{s}  read {}",
                utc(self.read_at)
            ))
            .style(Style::new().add_modifier(Modifier::BOLD)),
            header,
        );
        let list = List::new(self.lines.iter().map(|line| ListItem::new(line.text())))
            .highlight_symbol("> ")
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(list, body, &mut state);
        let line = if self.confirming {
            CONFIRM
        } else {
            &self.status
        };
        frame.render_widget(Paragraph::new(line), status);
        frame.render_widget(Paragraph::new(KEYS), footer);
    }
}

/// What the opened project's screen reads and writes: its store, and no act.
struct Opened<'a> {
    store: Store,
    raised: &'a dyn Fn() -> Raised,
}

impl World for Opened<'_> {
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure> {
        read(&self.store, now)
    }

    fn carry(&mut self, _act: &Act) -> Result<Output> {
        // The view is read-only here, so no key asks for an act.
        Err(Failure::new("cannot act", "the overview only reads", None).into())
    }

    fn raised(&self) -> Raised {
        (self.raised)()
    }
}

/// The view of `project`, read-only, over its own store, until it returns.
fn open_project<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    project: &Project,
    raised: &dyn Fn() -> Raised,
) -> Result<Exit> {
    let store = open(project)?;
    event_loop(terminal, input, &mut Opened { store, raised }, true)
}

/// Draws the overview and acts on its keys until the human quits or a signal comes. Every
/// project is read again every [`REFRESH`] and on `r`.
pub fn overview_loop<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    projects: &[Project],
    raised: &dyn Fn() -> Raised,
) -> Result<Exit> {
    let now = crate::write::now();
    let mut screen = Screen::new(read_all(projects, now), now);
    let mut last = Instant::now();
    loop {
        if let Some(code) = raised().exit_code() {
            return Ok(Exit::Signal(code));
        }
        terminal
            .draw(|frame| screen.draw(frame))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        let next = input.next(REFRESH.saturating_sub(last.elapsed()))?;
        if let Some(code) = raised().exit_code() {
            return Ok(Exit::Signal(code));
        }
        let mut reread = matches!(next, Next::Timeout);
        if let Next::Key(key) = next {
            match screen.press(key) {
                Flow::Quit => return Ok(Exit::Quit),
                Flow::Reread => reread = true,
                Flow::Open(index) => {
                    if let Some(project) = projects.get(index) {
                        match open_project(terminal, input, project, raised) {
                            Ok(Exit::Quit) => {}
                            Ok(Exit::Interrupt) => screen.confirming = true,
                            Ok(Exit::Signal(code)) => return Ok(Exit::Signal(code)),
                            Err(err) => {
                                screen.status = Failure::from_error(&err).to_string();
                            }
                        }
                    }
                    reread = true;
                }
                Flow::Continue => {}
            }
        }
        if reread || last.elapsed() >= REFRESH {
            let now = crate::write::now();
            screen.refresh(read_all(projects, now), now);
            last = Instant::now();
        }
    }
}
