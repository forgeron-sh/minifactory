//! The state of the screen and what each key does to it. No terminal here.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use minifactory_model::Timestamp;

use super::act::Act;
use super::model::{Selection, Snapshot, detail, items};

/// What a key asks for (DEC-0027). Nothing else is bound in this first version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Tab,
    Enter,
    Esc,
    Refresh,
    Quit,
}

/// The action a key asks for, if it asks for one.
pub fn action(key: KeyEvent) -> Option<Action> {
    // Some terminals send a release too: only the press acts.
    if key.kind == KeyEventKind::Release {
        return None;
    }
    // Raw mode turns Ctrl-C into a key, so it is read here and not as a signal.
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Up => Some(Action::Up),
        KeyCode::Down => Some(Action::Down),
        KeyCode::Tab => Some(Action::Tab),
        KeyCode::Enter => Some(Action::Enter),
        KeyCode::Esc => Some(Action::Esc),
        KeyCode::Char('r') => Some(Action::Refresh),
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Char('c') if ctrl => Some(Action::Quit),
        // Nothing else is bound in this first version: every other key does nothing.
        _ => None,
    }
}

/// What the loop does after a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flow {
    Continue,
    /// Read the store now.
    Reread,
    /// Carry this act out, then read the store.
    Carry(Act),
    Quit,
}

/// An open detail: the text of `board` or `show` for one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    pub id: String,
    pub text: String,
    pub scroll: u16,
}

pub struct App {
    pub snapshot: Snapshot,
    pub selection: Selection,
    pub detail: Option<Detail>,
    /// With it no act key is bound.
    pub read_only: bool,
    /// The line of the last act's result, until the next key.
    pub result: Option<String>,
}

impl App {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            snapshot,
            selection: Selection::first(),
            detail: None,
            read_only: false,
            result: None,
        }
    }

    /// The same app with no act key bound.
    #[must_use]
    pub fn read_only(self) -> Self {
        Self {
            read_only: true,
            ..self
        }
    }

    /// What a key does: moves, opens, or starts an act.
    pub fn press(&mut self, key: KeyEvent) -> Flow {
        action(key).map_or(Flow::Continue, |action| self.handle(action))
    }

    /// Shows the result of the act just carried out.
    pub fn finish(&mut self, line: String) {
        self.result = Some(line);
    }

    pub fn handle(&mut self, action: Action) -> Flow {
        match action {
            Action::Quit => return Flow::Quit,
            Action::Refresh => return Flow::Reread,
            Action::Up | Action::Down | Action::Tab | Action::Enter | Action::Esc => {}
        }
        if let Some(open) = &mut self.detail {
            match action {
                Action::Up => open.scroll = open.scroll.saturating_sub(1),
                Action::Down => open.scroll = open.scroll.saturating_add(1),
                Action::Esc => self.detail = None,
                Action::Tab | Action::Enter | Action::Quit | Action::Refresh => {}
            }
            return Flow::Continue;
        }
        match action {
            Action::Up => self.selection = self.selection.up(&self.snapshot),
            Action::Down => self.selection = self.selection.down(&self.snapshot),
            Action::Tab => self.selection = self.selection.tab(&self.snapshot),
            Action::Enter => self.open(),
            Action::Esc | Action::Quit | Action::Refresh => {}
        }
        Flow::Continue
    }

    /// The id of the selected item, if the selected section has one.
    fn selected(&self) -> Option<String> {
        items(&self.snapshot, self.selection.section, self.now())
            .into_iter()
            .nth(self.selection.row)
            .map(|item| item.id)
    }

    fn open(&mut self) {
        if let Some(id) = self.selected() {
            self.detail = Some(Detail {
                text: detail(&id),
                id,
                scroll: 0,
            });
        }
    }

    /// Takes a new reading, keeping the place and refreshing an open detail.
    pub fn refresh(&mut self, snapshot: Snapshot) {
        self.snapshot = snapshot;
        self.selection = self.selection.settle(&self.snapshot);
        if let Some(open) = &mut self.detail {
            open.text = detail(&open.id);
        }
    }

    /// The commands that act on what the open detail shows: the view only reads, so it
    /// names them (DEC-0027).
    pub fn acts(&self) -> Vec<String> {
        let Some(open) = &self.detail else {
            return Vec::new();
        };
        let id = &open.id;
        let state = self
            .snapshot
            .waiting
            .iter()
            .find(|waiting| waiting.row.id == *id)
            .map(|waiting| waiting.row.state_text());
        match state {
            Some("open") => vec![format!("minifactory question answer {id} \"<answer>\"")],
            Some("proposed") => vec![
                format!("minifactory decision accept {id}"),
                format!("minifactory decision reject {id}"),
            ],
            Some("draft") => vec![format!("minifactory mission ready {id}")],
            Some("held") => vec![format!("minifactory mission release {id}")],
            Some("problem") => vec![format!("minifactory mission resolve {id} done|abandoned")],
            // Anything else waits on nobody: there is no act to name.
            _ => Vec::new(),
        }
    }

    /// The clock the rows are drawn at: the time of the last reading.
    pub const fn now(&self) -> Timestamp {
        self.snapshot.read_at
    }
}
