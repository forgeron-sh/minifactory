//! The screen of the overview: one line per project, and the view of the one opened.

use std::path::PathBuf;
use std::time::Instant;

use crate::state::Store;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use minifactory_model::Timestamp;
use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line as TextLine, Span};
use ratatui::widgets::Paragraph;

use super::model::{Line, open, open_live, read_all, read_with};
use super::projects::Project;
use crate::failure::Failure;
use crate::output::Output;
use crate::session::Raised;
use crate::time::utc;
use crate::view::act::Act;
use crate::view::live::{LIVE_SLICE, changes_of, shows};
use crate::view::model::{Snapshot, read};
use crate::view::project;
use crate::view::{Context, Exit, Input, Next, REFRESH, World, event_loop, interrupts};

const CONFIRM: &str =
    "Quit minifactory view --all? Ctrl-C again or y to quit, any other key to stay.";
const KEYS: [(&str, &str); 5] = [
    ("↑↓", "move"),
    ("⏎", "open"),
    ("r", "read now"),
    ("q", "quit"),
    ("Ctrl-C", "quit (asks first)"),
];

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
    pub(super) fn draw_with(&self, frame: &mut Frame<'_>, colour: bool) {
        let [header, body, status, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let count = self.lines.len();
        let s = if count == 1 { "" } else { "s" };
        let right = format!("{count} project{s}  read {}", utc(self.read_at));
        let [left, right_area] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(u16::try_from(right.chars().count()).unwrap_or(u16::MAX)),
        ])
        .areas(header);
        frame.render_widget(
            Paragraph::new("minifactory view --all")
                .style(Style::new().add_modifier(Modifier::BOLD)),
            left,
        );
        frame.render_widget(Paragraph::new(right), right_area);
        let width = usize::from(body.width);
        let rows: Vec<TextLine<'static>> = self
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| row_line(line, index == self.selected, width, colour))
            .collect();
        frame.render_widget(Paragraph::new(rows), body);
        let line = if self.confirming {
            CONFIRM
        } else {
            &self.status
        };
        frame.render_widget(Paragraph::new(line), status);
        let hints: Vec<(String, String)> = KEYS
            .iter()
            .map(|(key, what)| ((*key).to_owned(), (*what).to_owned()))
            .collect();
        frame.render_widget(
            Paragraph::new(TextLine::from(crate::ui::hints(colour, &hints))),
            footer,
        );
    }
}

/// One project's line: its pieces in their tones; the selected one in plain reverse video,
/// which needs no colour.
fn row_line(line: &Line, selected: bool, width: usize, colour: bool) -> TextLine<'static> {
    let mut spans = Vec::new();
    for (index, (text, tone)) in line.cells().into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        let style = tone.map_or_else(Style::new, |tone| crate::ui::style(colour, tone));
        spans.push(Span::styled(text, style));
    }
    if selected {
        let used: usize = spans.iter().map(|span| span.content.chars().count()).sum();
        let mut plain: Vec<Span<'static>> = spans
            .into_iter()
            .map(|span| Span::raw(span.content.into_owned()))
            .collect();
        plain.push(Span::raw(" ".repeat(width.saturating_sub(used))));
        return TextLine::from(plain).style(Style::new().add_modifier(Modifier::REVERSED));
    }
    TextLine::from(spans)
}

/// What the opened project's screen reads and writes: its store, and no act.
struct Opened<'a> {
    store: &'a Store,
    /// Where `agent.toml` is, as `run` reads it: the Project page judges the launches by it.
    agent: Result<PathBuf, String>,
    raised: &'a dyn Fn() -> Raised,
}

impl World for Opened<'_> {
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure> {
        crate::view::live::widen(self.store);
        let mut snapshot = read(self.store, now)?;
        let agent = self
            .agent
            .as_ref()
            .map(PathBuf::as_path)
            .map_err(|why| why.as_str());
        snapshot.project = Some(project::read(self.store, agent));
        Ok(snapshot)
    }

    fn carry(&mut self, _act: &Act) -> Result<Output> {
        // The view is read-only here, so no key asks for an act.
        Err(Failure::new("cannot act", "the overview only reads", None).into())
    }

    fn raised(&self) -> Raised {
        (self.raised)()
    }

    fn live(&self) -> bool {
        self.store.is_live()
    }

    fn changes(&mut self) -> minifactory_cli::client::Changes {
        crate::view::live::changes_of(self.store)
    }

    fn pending(&self) -> std::collections::BTreeSet<String> {
        crate::view::live::pending_of(self.store)
    }

    fn link(&self) -> crate::view::live::Link {
        crate::view::live::link_of(self.store)
    }

    fn refused(&mut self) -> Vec<String> {
        crate::view::live::refused_of(self.store)
    }

    /// A project of `view --all` has no selector, and `q` goes back (DEC-0060).
    fn context(&self) -> Context {
        Context {
            selector: false,
            back: true,
        }
    }
}

/// The view of `project`, read-only, over its own store, until it returns.
fn open_project<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    project: &Project,
    followed: Option<&Result<Store, Failure>>,
    agent: &Result<PathBuf, String>,
    raised: &dyn Fn() -> Raised,
) -> Result<Exit> {
    // The store the overview already follows, or one opened for this view alone.
    let own;
    let store = match followed {
        Some(Ok(store)) => store,
        Some(Err(failure)) => return Err(failure.clone().into()),
        None => {
            own = open(project)?;
            &own
        }
    };
    let agent = agent.clone();
    event_loop(
        terminal,
        input,
        &mut Opened {
            store,
            agent,
            raised,
        },
        true,
    )
}

/// Draws the overview and acts on its keys until the human quits or a signal comes. On a
/// server project the lines are read from each project's cache and read again when a delta
/// changes what they count; without a data directory every project is read again every
/// [`REFRESH`] and on `r`.
#[cfg(test)]
pub fn overview_loop<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    projects: &[Project],
    agent: &Result<PathBuf, String>,
    raised: &dyn Fn() -> Raised,
) -> Result<Exit> {
    overview_loop_on(terminal, input, projects, agent, raised, None)
}

/// [`overview_loop`], following the projects through caches under `data` when there is one.
pub fn overview_loop_on<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    projects: &[Project],
    agent: &Result<PathBuf, String>,
    raised: &dyn Fn() -> Raised,
    data: Option<&std::path::Path>,
) -> Result<Exit> {
    let followed = data.map(|data| open_live(projects, data));
    for store in followed.iter().flatten().flatten() {
        // What was applied before the first reading is in it.
        changes_of(store);
    }
    let lines_at = |now: Timestamp| match &followed {
        Some(stores) => read_with(projects, stores, now),
        None => read_all(projects, now),
    };
    let live = followed.is_some();
    let now = crate::write::now();
    let mut screen = Screen::new(lines_at(now), now);
    let mut last = Instant::now();
    loop {
        if let Some(code) = raised().exit_code() {
            return Ok(Exit::Signal(code));
        }
        terminal
            .draw(|frame| screen.draw(frame))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        let wait = if live {
            LIVE_SLICE
        } else {
            REFRESH.saturating_sub(last.elapsed())
        };
        let next = input.next(wait)?;
        if let Some(code) = raised().exit_code() {
            return Ok(Exit::Signal(code));
        }
        if matches!(next, Next::Hangup) {
            return Ok(Exit::Hangup);
        }
        let mut reread = matches!(next, Next::Timeout) && !live;
        if let Some(stores) = &followed {
            for store in stores.iter().flatten() {
                reread |= shows(&changes_of(store));
            }
        }
        if let Next::Key(key) = next {
            match screen.press(key) {
                Flow::Quit => return Ok(Exit::Quit),
                Flow::Reread => reread = true,
                Flow::Open(index) => {
                    if let Some(project) = projects.get(index) {
                        let store = followed.as_ref().and_then(|stores| stores.get(index));
                        match open_project(terminal, input, project, store, agent, raised) {
                            Ok(Exit::Quit) => {}
                            Ok(Exit::Interrupt) => screen.confirming = true,
                            Ok(Exit::Signal(code)) => return Ok(Exit::Signal(code)),
                            Ok(Exit::Hangup) => return Ok(Exit::Hangup),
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
        if reread || (!live && last.elapsed() >= REFRESH) {
            let now = crate::write::now();
            screen.refresh(lines_at(now), now);
            last = Instant::now();
        }
    }
}
