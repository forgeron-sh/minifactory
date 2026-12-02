//! The state of the screen and what each key does to it. No terminal here.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use minifactory_model::Timestamp;

use minifactory_model::Resolution;

use super::act::{Act, release_command};
use super::model::{Panel, Section, Selection, Snapshot, detail, items, panel};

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

/// What an item is, for the acts its section offers (DEC-0028).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Question,
    Draft,
    Proposed,
    Held,
    Problem,
    /// A mission of the queue of `orchestrate`.
    Queued,
}

impl Kind {
    /// The keys of the acts of this kind, with what each one does.
    pub const fn keys(self) -> &'static [(char, &'static str)] {
        match self {
            Self::Question => &[('a', "answer")],
            Self::Draft => &[('v', "validate")],
            Self::Proposed => &[('v', "accept"), ('x', "reject")],
            Self::Held => &[('u', "release")],
            Self::Problem => &[('d', "resolve done"), ('x', "resolve abandoned")],
            Self::Queued => &[('h', "hold")],
        }
    }
}

/// What `a` and `h` ask a line of text for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Answer,
    Hold,
}

/// The input line: the text typed so far, for the act it will make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typing {
    pub ask: Ask,
    pub id: String,
    pub text: String,
    /// The answers the agent proposed, for the digits.
    pub proposed: Vec<String>,
}

impl Typing {
    fn act(&self) -> Act {
        match self.ask {
            Ask::Answer => Act::Answer {
                id: self.id.clone(),
                text: self.text.clone(),
            },
            Ask::Hold => Act::Hold {
                id: self.id.clone(),
                reason: self.text.clone(),
            },
        }
    }
}

/// What the keys mean right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Browse,
    /// The input line is open.
    Typing(Typing),
    /// The act is shown as the command it equals, and waits for `y`.
    Confirm(Act),
}

/// An open detail: the text of `show` for one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    pub id: String,
    /// The section the item was opened from.
    pub section: Section,
    pub text: String,
    pub scroll: u16,
}

pub struct App {
    pub snapshot: Snapshot,
    pub selection: Selection,
    pub detail: Option<Detail>,
    pub mode: Mode,
    /// With it no act key is bound.
    pub read_only: bool,
    /// The line of the last act's result, until the next key.
    pub result: Option<String>,
    /// What the right panel shows about the selected item.
    pub panel: Option<Panel>,
}

impl App {
    pub fn new(snapshot: Snapshot) -> Self {
        let selection = Selection::opening(&snapshot);
        let mut app = Self {
            snapshot,
            selection,
            detail: None,
            mode: Mode::Browse,
            read_only: false,
            result: None,
            panel: None,
        };
        app.sync_panel();
        app
    }

    /// Reads what the right panel shows about the selected item, again.
    fn sync_panel(&mut self) {
        let now = self.now();
        self.panel = items(&self.snapshot, self.selection.section, now)
            .get(self.selection.row)
            .and_then(|item| panel(&self.snapshot, item, now));
    }

    /// The same app with no act key bound.
    #[must_use]
    pub fn read_only(self) -> Self {
        Self {
            read_only: true,
            ..self
        }
    }

    /// What a key does: moves, opens, starts an act, or answers the line it asked.
    pub fn press(&mut self, key: KeyEvent) -> Flow {
        // Some terminals send a release too: only the press acts.
        if key.kind == KeyEventKind::Release {
            return Flow::Continue;
        }
        self.result = None;
        // Raw mode turns Ctrl-C into a key: it ends the view in every mode.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Flow::Quit;
        }
        match std::mem::replace(&mut self.mode, Mode::Browse) {
            Mode::Confirm(act) => {
                // Only `y` carries the act out; any other key cancels it.
                if key.code == KeyCode::Char('y') && key.modifiers.is_empty() {
                    Flow::Carry(act)
                } else {
                    Flow::Continue
                }
            }
            Mode::Typing(typing) => {
                self.type_into(typing, key);
                Flow::Continue
            }
            Mode::Browse => match self.begin(key) {
                Some(mode) => {
                    self.mode = mode;
                    Flow::Continue
                }
                None => action(key).map_or(Flow::Continue, |action| self.handle(action)),
            },
        }
    }

    /// One key into the input line: Enter asks for the confirmation, Esc drops the line.
    fn type_into(&mut self, mut typing: Typing, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                self.mode = Mode::Confirm(typing.act());
                return;
            }
            KeyCode::Esc => return,
            KeyCode::Backspace => {
                typing.text.pop();
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                // A digit takes the answer proposed at its number where the line is still
                // empty; anywhere else it is a character like another.
                let proposed = match (typing.ask, c.to_digit(10)) {
                    (Ask::Answer, Some(n @ 1..=9)) if typing.text.is_empty() => usize::try_from(n)
                        .ok()
                        .and_then(|n| typing.proposed.get(n - 1)),
                    (Ask::Answer | Ask::Hold, _) => None,
                };
                match proposed {
                    Some(answer) => typing.text.clone_from(answer),
                    None => typing.text.push(c),
                }
            }
            // Any other key does nothing to the line.
            _ => {}
        }
        self.mode = Mode::Typing(typing);
    }

    /// The mode an act key starts, when it is bound for the item it is pressed on.
    fn begin(&self, key: KeyEvent) -> Option<Mode> {
        if self.read_only || !key.modifiers.is_empty() {
            return None;
        }
        let KeyCode::Char(c) = key.code else {
            return None;
        };
        let (id, kind) = self.target()?;
        let ask = |ask| {
            Some(Mode::Typing(Typing {
                ask,
                id: id.clone(),
                text: String::new(),
                proposed: self
                    .snapshot
                    .proposals
                    .get(&id)
                    .cloned()
                    .unwrap_or_default(),
            }))
        };
        let confirm = |act| Some(Mode::Confirm(act));
        match (kind, c) {
            (Kind::Question, 'a') => ask(Ask::Answer),
            (Kind::Queued, 'h') => ask(Ask::Hold),
            (Kind::Draft, 'v') => confirm(Act::Ready { id }),
            (Kind::Proposed, 'v') => confirm(Act::Accept { id }),
            (Kind::Proposed, 'x') => confirm(Act::Reject { id }),
            (Kind::Held, 'u') => confirm(Act::Release { id }),
            (Kind::Problem, 'd') => confirm(Act::Resolve {
                id,
                resolution: Resolution::Done,
            }),
            (Kind::Problem, 'x') => confirm(Act::Resolve {
                id,
                resolution: Resolution::Abandoned,
            }),
            // A key this kind does not bind does nothing.
            _ => None,
        }
    }

    /// The item the acts are for, and what it is: the one the detail shows, else the
    /// selected one, in the section it is shown in.
    fn target(&self) -> Option<(String, Kind)> {
        let (id, section) = match &self.detail {
            Some(open) => (open.id.clone(), open.section),
            None => (self.selected()?, self.selection.section),
        };
        let kind = match section {
            Section::Waiting => self
                .snapshot
                .waiting
                .iter()
                .find(|waiting| waiting.row.id == id)
                // A draft initiative is a draft too, but an act on it is a later change
                // (DEC-0028): it must not be taken for a draft mission.
                .filter(|waiting| crate::ui::kind_word(&waiting.row.id) != "initiative")
                .and_then(|waiting| match waiting.row.state_text() {
                    "open" => Some(Kind::Question),
                    "proposed" => Some(Kind::Proposed),
                    "draft" => Some(Kind::Draft),
                    "held" => Some(Kind::Held),
                    "problem" => Some(Kind::Problem),
                    // Anything else waits on nobody: there is no act.
                    _ => None,
                })?,
            Section::Queued => self
                .snapshot
                .queued
                .iter()
                .any(|mission| mission.mission.id.to_string() == id)
                .then_some(Kind::Queued)?,
            // Nothing running or done waits on the human.
            Section::Running | Section::Done => return None,
        };
        Some((id, kind))
    }

    /// The keys bound for the item now selected, with what each does: none when read-only.
    pub fn keys(&self) -> Vec<(char, &'static str)> {
        if self.read_only {
            return Vec::new();
        }
        self.target()
            .map_or_else(Vec::new, |(_, kind)| kind.keys().to_vec())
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
        self.sync_panel();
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
                text: detail(&self.snapshot, &id),
                section: self.selection.section,
                id,
                scroll: 0,
            });
        }
    }

    /// Takes a new reading, keeping the place and refreshing an open detail.
    pub fn refresh(&mut self, snapshot: Snapshot) {
        self.snapshot = snapshot;
        self.selection = self.selection.settle(&self.snapshot);
        self.sync_panel();
        if let Some(open) = &mut self.detail {
            open.text = detail(&self.snapshot, &open.id);
        }
    }

    /// The acts of the item the detail shows, as the commands they equal, with the key of
    /// each. The text of an act that takes one is a placeholder.
    pub fn commands(&self) -> Vec<(char, String)> {
        let Some(open) = &self.detail else {
            return Vec::new();
        };
        let Some((id, kind)) = self.target() else {
            return Vec::new();
        };
        debug_assert_eq!(id, open.id);
        let id = &id;
        match kind {
            Kind::Question => vec![('a', format!("minifactory answer {id} \"<answer>\""))],
            Kind::Draft => vec![('v', format!("minifactory mission ready {id}"))],
            Kind::Proposed => vec![
                ('v', format!("minifactory decision accept {id}")),
                ('x', format!("minifactory decision reject {id}")),
            ],
            Kind::Held => vec![('u', release_command(id))],
            Kind::Problem => vec![
                ('d', format!("minifactory mission resolve {id} done")),
                ('x', format!("minifactory mission resolve {id} abandoned")),
            ],
            Kind::Queued => vec![(
                'h',
                format!(
                    "minifactory mission hold {id} \"<reason>\" --next \"{}\"",
                    release_command(id)
                ),
            )],
        }
    }

    /// The commands DEC-0028 keeps outside the view that fit the item the detail shows.
    pub fn outside(&self) -> Vec<String> {
        if self.detail.is_none() {
            return Vec::new();
        }
        match self.target() {
            Some((id, Kind::Queued)) => vec![
                format!("minifactory run {id}"),
                format!("minifactory run {id} --step"),
            ],
            // What waits on the human has no long-running command to name.
            Some(_) | None => Vec::new(),
        }
    }

    /// The clock the rows are drawn at: the time of the last reading.
    pub const fn now(&self) -> Timestamp {
        self.snapshot.read_at
    }
}
