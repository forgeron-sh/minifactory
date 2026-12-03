//! The state of the shell and what each key does to it. No terminal here.

use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use minifactory_model::{
    DecisionStatus, InitiativeStatus, MissionState, NumberedId, Resolution, SessionState, Timestamp,
};

use super::Context;
use super::act::Act;
use super::editor::{Done, Editor};
use super::ledger::{
    DecisionRow, DriveRow, InitiativeRow, NoteRow, QuestionRow, decisions, drives, initiatives,
    notes, questions,
};
use super::look::Look;
use super::model::Snapshot;
use super::pages::{Layout, MissionCard, Page, SessionCard, inbox, missions, sessions};
use super::saved::SavedViews;
use super::selector::{Choice, ProjectList};
use super::settings::{Refusal, Settings, Values};
use super::theme::{Depth, Theme};
use super::ticket::{Kind as TicketKind, Ticket};
use super::views::{
    View, ViewPage, defaults, filter_decisions, filter_drives, filter_initiatives, filter_missions,
    filter_notes, filter_questions, filter_sessions,
};

/// What a key asks for (DEC-0060).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Tab,
    BackTab,
    Enter,
    Esc,
    Refresh,
    Layout,
    Help,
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
        KeyCode::Up | KeyCode::Char('k') if !ctrl => Some(Action::Up),
        KeyCode::Down | KeyCode::Char('j') if !ctrl => Some(Action::Down),
        KeyCode::Left => Some(Action::Left),
        KeyCode::Right => Some(Action::Right),
        KeyCode::Tab => Some(Action::Tab),
        KeyCode::BackTab => Some(Action::BackTab),
        KeyCode::Enter => Some(Action::Enter),
        KeyCode::Esc => Some(Action::Esc),
        KeyCode::Char('r') if !ctrl => Some(Action::Refresh),
        KeyCode::Char('t') if !ctrl => Some(Action::Layout),
        KeyCode::Char('?') => Some(Action::Help),
        KeyCode::Char('q') if !ctrl => Some(Action::Quit),
        KeyCode::Char('c') if ctrl => Some(Action::Quit),
        // Every other key does nothing: the act keys are read before this.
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
    /// Ask the world for the projects the selector lists.
    Projects,
    /// Open this project of the list, or return to the starting repository.
    Switch(Choice),
    Quit,
}

/// What an item is, for the acts DEC-0028 offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Question,
    Draft,
    Proposed,
    Held,
    Problem,
    /// A done mission whose merge is still to do: the queue of `orchestrate` takes it, and
    /// it can be held but not abandoned.
    Queued,
    /// A ready, running or review mission: held or abandoned.
    Underway,
    DraftInitiative,
    ActiveInitiative,
    RaisedAlert,
    AcknowledgedAlert,
    OpenRisk,
}

impl Kind {
    /// The keys of the acts of this kind, with what each one does.
    pub const fn keys(self) -> &'static [(char, &'static str)] {
        match self {
            Self::Question => &[('a', "answer")],
            Self::Draft => &[('v', "validate"), ('x', "abandon")],
            Self::Proposed => &[('v', "accept"), ('x', "reject")],
            Self::Held => &[('u', "release"), ('x', "abandon")],
            Self::Problem => &[('d', "done"), ('x', "abandoned")],
            Self::Queued => &[('h', "hold")],
            Self::Underway => &[('h', "hold"), ('x', "abandon")],
            Self::DraftInitiative => &[('v', "activate"), ('x', "abandon")],
            Self::ActiveInitiative => &[('d', "done"), ('x', "abandon")],
            Self::RaisedAlert => &[('v', "acknowledge")],
            // A raised alert cannot be closed: the model refuses it.
            Self::AcknowledgedAlert => &[('x', "close")],
            Self::OpenRisk => &[('v', "accept")],
        }
    }
}

/// The result of an act: its command, and every line of what the command said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub title: String,
    pub lines: Vec<String>,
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

/// Where the sidebar and the content take their keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// The project's name at the top of the sidebar: the selector's row.
    Project,
    Sidebar,
    Content,
}

/// The selector's list, open over the page, and the line under the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chooser {
    pub list: ProjectList,
    pub at: usize,
}

/// The place a record was picked from, which decides the acts it offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// A row of the Inbox or of Home's card: what `status` lists.
    Inbox,
    /// A row or a card of Missions.
    Mission,
    /// A row or a card of Sessions: nothing there is an item of DEC-0028.
    Session,
    /// A row of Decisions: a proposed one is accepted or rejected.
    Decision,
    /// A row of Questions: an open one is answered.
    Question,
    /// A row of Initiatives, Drives or Notes: an initiative, an alert and a risk have acts
    /// (DEC-0068), a drive and the other notes none.
    Record,
}

/// The selection of a page: the column and a row in each column of a board, and the row of
/// a list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cursor {
    pub col: usize,
    pub rows: [usize; 5],
    pub list: usize,
}

/// The shape of what a page shows now, to move in it.
enum Shape {
    List(usize),
    Board(Vec<usize>),
}

/// The selected record.
struct Picked {
    id: String,
    origin: Origin,
}

pub struct App {
    pub snapshot: Snapshot,
    pub page: Page,
    pub focus: Focus,
    pub home: Cursor,
    pub inbox: Cursor,
    pub initiatives: Cursor,
    pub missions: Cursor,
    pub sessions: Cursor,
    pub drives: Cursor,
    pub notes: Cursor,
    pub decisions: Cursor,
    pub questions: Cursor,
    pub settings_page: Cursor,
    /// The Project page scrolls: its cursor is the first line shown.
    pub project_page: Cursor,
    /// The lines the Project page had room for when it was last drawn, to stop the scroll
    /// at the last line.
    pub project_room: std::cell::Cell<usize>,
    pub missions_layout: Layout,
    pub sessions_layout: Layout,
    /// The open tickets, the one on top last (DEC-0060).
    pub tickets: Vec<Ticket>,
    pub mode: Mode,
    /// The help is shown until the next key.
    pub help: bool,
    /// With it no act key is bound.
    pub read_only: bool,
    /// The line of the last message that is not an act's result, until the next key.
    pub result: Option<String>,
    /// The whole result of the last act, until the next key.
    pub panel: Option<Panel>,
    /// Where the view runs: with a selector, or inside the overview.
    pub context: Context,
    /// The selector's list, when it is open.
    pub chooser: Option<Chooser>,
    /// The project of the selector that is shown instead of the starting repository.
    pub viewing: Option<String>,
    /// The human's own views, kept in `views.toml`.
    pub saved: SavedViews,
    /// The view each page shows now, by its place among the page's views.
    current: [usize; 7],
    /// The view editor, when its card is open.
    pub editor: Option<Editor>,
    /// Whether the view was started with `--read-only`, which a return home restores.
    own_read_only: bool,
    /// How many colours the terminal shows.
    pub depth: Depth,
    /// The theme, the icon set and the switches of the Settings page.
    pub look: Look,
    /// Where they are kept, in `view.toml`, with the layout of each page.
    pub settings: Settings,
    /// The time since the view started, which the spinner turns with.
    pub clock: Duration,
}

/// Where a record opened as a ticket stands for the acts: what a page would say of it.
const fn origin_of(kind: TicketKind) -> Origin {
    match kind {
        TicketKind::Mission => Origin::Mission,
        TicketKind::Session => Origin::Session,
        TicketKind::Decision => Origin::Decision,
        TicketKind::Question => Origin::Question,
        TicketKind::Drive | TicketKind::Initiative | TicketKind::Note | TicketKind::Other => {
            Origin::Record
        }
    }
}

fn picked(id: &str, origin: Origin) -> Picked {
    Picked {
        id: id.to_owned(),
        origin,
    }
}

fn step(at: usize, len: usize, down: bool) -> usize {
    if len == 0 {
        0
    } else if down {
        (at + 1).min(len - 1)
    } else {
        at.saturating_sub(1)
    }
}

impl App {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            snapshot,
            page: Page::Home,
            focus: Focus::Content,
            home: Cursor::default(),
            inbox: Cursor::default(),
            initiatives: Cursor::default(),
            missions: Cursor::default(),
            sessions: Cursor::default(),
            drives: Cursor::default(),
            notes: Cursor::default(),
            decisions: Cursor::default(),
            questions: Cursor::default(),
            settings_page: Cursor::default(),
            project_page: Cursor::default(),
            project_room: std::cell::Cell::new(usize::MAX),
            missions_layout: Layout::Board,
            sessions_layout: Layout::Board,
            tickets: Vec::new(),
            mode: Mode::Browse,
            help: false,
            read_only: false,
            result: None,
            panel: None,
            context: Context::default(),
            chooser: None,
            viewing: None,
            saved: SavedViews::none(),
            current: [0; 7],
            editor: None,
            own_read_only: false,
            depth: Depth::Rich,
            look: Look::default(),
            settings: Settings::none(),
            clock: Duration::ZERO,
        }
    }

    /// The clock in tenths of a second, which every motion follows.
    pub fn tick(&self) -> u64 {
        u64::try_from(self.clock.as_millis() / 100).unwrap_or(u64::MAX)
    }

    /// How long the loop waits between two frames: a thirtieth of a second on Home with no
    /// ticket open, a twelfth elsewhere for the spinners, and none without motion, which
    /// draws only on a key and on a reading (DEC-0062).
    pub fn frame_interval(&self) -> Option<Duration> {
        if !self.look.motion {
            None
        } else if self.page == Page::Home && self.tickets.is_empty() {
            Some(Duration::from_nanos(1_000_000_000_u64.div_ceil(30)))
        } else {
            Some(Duration::from_nanos(1_000_000_000_u64.div_ceil(12)))
        }
    }

    /// The same app, drawn with `look`.
    #[cfg(test)]
    #[must_use]
    pub fn with_look(self, look: Look) -> Self {
        Self { look, ..self }
    }

    /// The same app, with the choices that `settings` holds: the look and the layout of
    /// each page.
    #[must_use]
    pub fn with_settings(self, settings: Settings) -> Self {
        let values = settings.values();
        Self {
            look: values.look,
            missions_layout: values.missions,
            sessions_layout: values.sessions,
            settings,
            ..self
        }
    }

    /// The same app, on a terminal with `depth` colours.
    #[must_use]
    pub fn with_depth(self, depth: Depth) -> Self {
        Self { depth, ..self }
    }

    /// The same app, with the views of the human's that `saved` holds.
    #[must_use]
    pub fn with_saved(self, saved: SavedViews) -> Self {
        Self { saved, ..self }
    }

    /// The views of `page`: the defaults, then the human's own.
    pub fn views_of(&self, page: ViewPage) -> Vec<View> {
        let mut views = defaults(page);
        views.extend(self.saved.own(page).iter().cloned());
        views
    }

    /// The place of the view `page` shows now among its views: the first when the view
    /// that was shown is gone.
    pub fn current_index(&self, page: ViewPage) -> usize {
        let at = self.current.get(page.index()).copied().unwrap_or(0);
        if at < self.views_of(page).len() {
            at
        } else {
            0
        }
    }

    /// The view `page` shows now.
    fn current_view(&self, page: ViewPage) -> View {
        let mut views = self.views_of(page);
        let at = self.current_index(page);
        if at < views.len() {
            views.swap_remove(at)
        } else {
            views.swap_remove(0)
        }
    }

    /// How many rows `view` keeps on `page`: the cards of every column of a board.
    pub fn view_count(&self, page: ViewPage, view: &View) -> usize {
        let now = self.now();
        match page {
            ViewPage::Initiatives => filter_initiatives(initiatives(&self.snapshot), view).len(),
            ViewPage::Missions => {
                filter_missions(missions(&self.snapshot, now), view, &self.snapshot)
                    .iter()
                    .map(Vec::len)
                    .sum()
            }
            ViewPage::Sessions => filter_sessions(sessions(&self.snapshot, now), view)
                .iter()
                .map(Vec::len)
                .sum(),
            ViewPage::Drives => filter_drives(drives(&self.snapshot, now), view).len(),
            ViewPage::Notes => filter_notes(notes(&self.snapshot, now), view).len(),
            ViewPage::Decisions => filter_decisions(decisions(&self.snapshot), view).len(),
            ViewPage::Questions => filter_questions(questions(&self.snapshot, now), view).len(),
        }
    }

    /// The missions of each column that the current view keeps.
    pub fn missions_shown(&self) -> Vec<Vec<MissionCard>> {
        filter_missions(
            missions(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Missions),
            &self.snapshot,
        )
    }

    /// The sessions of each column that the current view keeps.
    pub fn sessions_shown(&self) -> Vec<Vec<SessionCard>> {
        filter_sessions(
            sessions(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Sessions),
        )
    }

    pub fn initiatives_shown(&self) -> Vec<InitiativeRow> {
        filter_initiatives(
            initiatives(&self.snapshot),
            &self.current_view(ViewPage::Initiatives),
        )
    }

    pub fn drives_shown(&self) -> Vec<DriveRow> {
        filter_drives(
            drives(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Drives),
        )
    }

    pub fn notes_shown(&self) -> Vec<NoteRow> {
        filter_notes(
            notes(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Notes),
        )
    }

    pub fn decisions_shown(&self) -> Vec<DecisionRow> {
        filter_decisions(
            decisions(&self.snapshot),
            &self.current_view(ViewPage::Decisions),
        )
    }

    pub fn questions_shown(&self) -> Vec<QuestionRow> {
        filter_questions(
            questions(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Questions),
        )
    }

    /// Whether `d` is DEC-0028's act now, and so not the deletion of a view.
    pub fn d_acts(&self) -> bool {
        !self.read_only
            && self.tickets.is_empty()
            && self
                .target()
                .is_some_and(|(id, kind)| self.bound(&id, kind).iter().any(|(key, _)| *key == 'd'))
    }

    /// The same app, run where `context` says.
    #[must_use]
    pub fn with_context(self, context: Context) -> Self {
        Self { context, ..self }
    }

    /// The same app with no act key bound.
    #[must_use]
    pub fn read_only(self) -> Self {
        Self {
            read_only: true,
            own_read_only: true,
            ..self
        }
    }

    /// The name of the project shown: the one of the selector, else the repository's.
    pub fn project_name(&self) -> &str {
        self.viewing.as_deref().unwrap_or(&self.snapshot.repo)
    }

    /// Opens the selector's list, the cursor on the project shown.
    pub fn list_projects(&mut self, list: ProjectList) {
        let at = self
            .viewing
            .as_ref()
            .and_then(|name| {
                list.choices
                    .iter()
                    .position(|choice| !choice.home && &choice.name == name)
            })
            .unwrap_or(0);
        self.chooser = Some(Chooser { list, at });
    }

    /// Shows `snapshot`, the reading of the project `to`, from its Home: the starting
    /// repository again has its acts back, another project has none.
    pub fn switched(&mut self, snapshot: Snapshot, to: &Choice) {
        self.snapshot = snapshot;
        self.viewing = (!to.home).then(|| to.name.clone());
        self.read_only = self.own_read_only || self.viewing.is_some();
        self.chooser = None;
        self.editor = None;
        self.tickets.clear();
        self.mode = Mode::Browse;
        self.page = Page::Home;
        self.focus = Focus::Content;
        for page in Page::ALL {
            *self.cursor_mut(page) = Cursor::default();
        }
        self.clamp();
    }

    /// The clock the rows are drawn at: the time of the last reading.
    pub const fn now(&self) -> Timestamp {
        self.snapshot.read_at
    }

    pub const fn cursor_of(&self, page: Page) -> &Cursor {
        match page {
            Page::Home => &self.home,
            Page::Inbox => &self.inbox,
            Page::Initiatives => &self.initiatives,
            Page::Missions => &self.missions,
            Page::Sessions => &self.sessions,
            Page::Drives => &self.drives,
            Page::Notes => &self.notes,
            Page::Decisions => &self.decisions,
            Page::Questions => &self.questions,
            Page::Project => &self.project_page,
            Page::Settings => &self.settings_page,
        }
    }

    const fn cursor_mut(&mut self, page: Page) -> &mut Cursor {
        match page {
            Page::Home => &mut self.home,
            Page::Inbox => &mut self.inbox,
            Page::Initiatives => &mut self.initiatives,
            Page::Missions => &mut self.missions,
            Page::Sessions => &mut self.sessions,
            Page::Drives => &mut self.drives,
            Page::Notes => &mut self.notes,
            Page::Decisions => &mut self.decisions,
            Page::Questions => &mut self.questions,
            Page::Project => &mut self.project_page,
            Page::Settings => &mut self.settings_page,
        }
    }

    pub const fn cursor(&self) -> &Cursor {
        self.cursor_of(self.page)
    }

    fn shape(&self, page: Page) -> Shape {
        let now = self.now();
        let columns = |lens: Vec<usize>, layout: Layout| match layout {
            Layout::Board => Shape::Board(lens),
            Layout::List => Shape::List(lens.iter().sum()),
        };
        match page {
            // Home's selection runs through "Needs you", then "Running now".
            Page::Home => {
                Shape::List(inbox(&self.snapshot, now).len() + self.snapshot.running.len())
            }
            Page::Inbox => Shape::List(inbox(&self.snapshot, now).len()),
            Page::Missions => columns(
                self.missions_shown().iter().map(Vec::len).collect(),
                self.missions_layout,
            ),
            Page::Sessions => columns(
                self.sessions_shown().iter().map(Vec::len).collect(),
                self.sessions_layout,
            ),
            Page::Initiatives => Shape::List(self.initiatives_shown().len()),
            Page::Drives => Shape::List(self.drives_shown().len()),
            Page::Notes => Shape::List(self.notes_shown().len()),
            Page::Decisions => Shape::List(self.decisions_shown().len()),
            Page::Questions => Shape::List(self.questions_shown().len()),
            Page::Project => {
                let lines = self
                    .snapshot
                    .project
                    .as_ref()
                    .map_or(0, |project| project.lines().len());
                // The first line shown runs from 0 to the one that leaves the window full.
                Shape::List(
                    lines
                        .saturating_sub(self.project_room.get())
                        .saturating_add(1),
                )
            }
            Page::Settings => Shape::List(super::settings_draw::ROWS),
        }
    }

    /// The record under the selection of the current page.
    fn picked(&self) -> Option<Picked> {
        let now = self.now();
        let cursor = self.cursor();
        let at = |lens: &[usize]| -> Option<usize> {
            // The position in the flattened order: the columns one after the other.
            let row = *cursor.rows.get(cursor.col)?;
            (row < *lens.get(cursor.col)?)
                .then(|| lens.iter().take(cursor.col).sum::<usize>() + row)
        };
        match self.page {
            Page::Home => {
                let rows = inbox(&self.snapshot, now);
                match rows.get(cursor.list) {
                    Some(row) => Some(picked(&row.id, Origin::Inbox)),
                    // A live session: its ticket opens, and none of the acts of DEC-0028
                    // is for it.
                    None => cursor
                        .list
                        .checked_sub(rows.len())
                        .and_then(|at| self.snapshot.running.get(at))
                        .map(|session| picked(&session.id.to_string(), Origin::Session)),
                }
            }
            Page::Inbox => {
                let rows = inbox(&self.snapshot, now);
                rows.get(cursor.list).map(|row| Picked {
                    id: row.id.clone(),
                    origin: Origin::Inbox,
                })
            }
            Page::Missions => {
                let columns = self.missions_shown();
                let flat: Vec<_> = columns.iter().flatten().collect();
                let index = match self.missions_layout {
                    Layout::Board => at(&columns.iter().map(Vec::len).collect::<Vec<_>>())?,
                    Layout::List => cursor.list,
                };
                flat.get(index).map(|card| Picked {
                    id: card.id.clone(),
                    origin: Origin::Mission,
                })
            }
            Page::Sessions => {
                let columns = self.sessions_shown();
                let flat: Vec<_> = columns.iter().flatten().collect();
                let index = match self.sessions_layout {
                    Layout::Board => at(&columns.iter().map(Vec::len).collect::<Vec<_>>())?,
                    Layout::List => cursor.list,
                };
                flat.get(index).map(|card| Picked {
                    id: card.id.clone(),
                    origin: Origin::Session,
                })
            }
            Page::Initiatives => self
                .initiatives_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Record)),
            Page::Drives => self
                .drives_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Record)),
            Page::Notes => self
                .notes_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Record)),
            Page::Decisions => self
                .decisions_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Decision)),
            Page::Questions => self
                .questions_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Question)),
            Page::Project | Page::Settings => None,
        }
    }

    /// The id of the selected record.
    #[cfg(test)]
    pub fn selected(&self) -> Option<String> {
        self.picked().map(|picked| picked.id)
    }

    /// What a key does: moves, opens, starts an act, or answers the line it asked.
    pub fn press(&mut self, key: KeyEvent) -> Flow {
        // Some terminals send a release too: only the press acts.
        if key.kind == KeyEventKind::Release {
            return Flow::Continue;
        }
        self.result = None;
        self.panel = None;
        // Raw mode turns Ctrl-C into a key: it ends the view in every mode.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Flow::Quit;
        }
        if self.editor.is_some() {
            self.editor_key(key);
            return Flow::Continue;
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
            Mode::Browse => {
                if std::mem::take(&mut self.help) {
                    // The help closes on any key, which does nothing else.
                    return Flow::Continue;
                }
                if self.chooser.is_some() {
                    return self.chooser_key(key);
                }
                if let Some(mode) = self.begin(key) {
                    self.mode = mode;
                    return Flow::Continue;
                }
                // After the acts: `d` is DEC-0028's act on a mission in `Problem`, and
                // a view's deletion anywhere else (DEC-0061).
                if self.view_key(key) {
                    return Flow::Continue;
                }
                if self.page_key(key) {
                    return Flow::Continue;
                }
                action(key).map_or(Flow::Continue, |action| self.handle(action))
            }
        }
    }

    /// A key with the selector's list open: it moves, chooses or closes it, and nothing
    /// else is bound.
    fn chooser_key(&mut self, key: KeyEvent) -> Flow {
        let Some(chooser) = &mut self.chooser else {
            return Flow::Continue;
        };
        let last = chooser.list.choices.len().saturating_sub(1);
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => chooser.at = chooser.at.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => chooser.at = (chooser.at + 1).min(last),
            KeyCode::Esc => self.chooser = None,
            KeyCode::Char('q') if key.modifiers.is_empty() => return Flow::Quit,
            KeyCode::Enter => {
                let Some(choice) = chooser.list.choices.get(chooser.at).cloned() else {
                    self.chooser = None;
                    return Flow::Continue;
                };
                if let Some(error) = &choice.error {
                    // It does not open: the list stays, and the line says why.
                    self.result = Some(format!("{}: unreadable: {error}", choice.name));
                    return Flow::Continue;
                }
                let shown = if choice.home {
                    self.viewing.is_none()
                } else {
                    self.viewing.as_ref() == Some(&choice.name)
                };
                if shown {
                    self.chooser = None;
                } else {
                    return Flow::Switch(choice);
                }
            }
            // Any other key does nothing.
            _ => {}
        }
        Flow::Continue
    }

    /// A key of the saved views, on a page that has them: `]` and `f` show the next view,
    /// `[` the previous one, `n` makes a view, `e` edits one and `d` deletes it (DEC-0061).
    /// Nothing under an open ticket, and nothing from the sidebar.
    fn view_key(&mut self, key: KeyEvent) -> bool {
        if !self.tickets.is_empty() || self.focus != Focus::Content {
            return false;
        }
        let Some(page) = ViewPage::of(self.page) else {
            return false;
        };
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return false;
        }
        let KeyCode::Char(c) = key.code else {
            return false;
        };
        match c {
            ']' | 'f' => self.step_view(page, true),
            '[' => self.step_view(page, false),
            'n' => self.start_editor(page, None),
            'e' => self.start_editor(page, Some(())),
            'd' => self.delete_view(page),
            _ => return false,
        }
        true
    }

    /// Shows the next or the previous view of `page`, around, from its first row.
    fn step_view(&mut self, page: ViewPage, next: bool) {
        let count = self.views_of(page).len();
        let at = self.current_index(page);
        let to = if next {
            (at + 1) % count
        } else {
            (at + count - 1) % count
        };
        self.show_view(page, to);
    }

    /// Shows view number `to` of `page`, the selection on its first row.
    fn show_view(&mut self, page: ViewPage, to: usize) {
        if let Some(current) = self.current.get_mut(page.index()) {
            *current = to;
        }
        let cursor = self.cursor_mut(self.page);
        cursor.list = 0;
        cursor.rows = [0; 5];
        self.clamp();
    }

    /// Why a view cannot be changed now, when that is so: one line.
    fn view_refusal(&self) -> Option<String> {
        if self.viewing.is_some() {
            Some("cannot change views: a project opened from the selector is only read".to_owned())
        } else if self.read_only && self.context.back {
            Some("cannot change views: a project opened from view --all is only read".to_owned())
        } else if self.read_only {
            Some("cannot change views: --read-only".to_owned())
        } else {
            self.saved.refusal().map(str::to_owned)
        }
    }

    /// `n` opens an editor over a new view; `e`, with `edit`, over the current one, which
    /// is its own when the human made it and a copy named `<name> copy` when it is a default.
    fn start_editor(&mut self, page: ViewPage, edit: Option<()>) {
        if let Some(line) = self.view_refusal() {
            self.result = Some(line);
            return;
        }
        self.editor = Some(match edit {
            None => Editor::new(page),
            Some(()) => {
                let view = self.current_view(page);
                if view.own {
                    let own = self
                        .current_index(page)
                        .saturating_sub(defaults(page).len());
                    Editor::of(page, &view, view.name.clone(), Some(own))
                } else {
                    let name = format!("{} copy", view.name);
                    Editor::of(page, &view, name, None)
                }
            }
        });
    }

    /// `d` on a view: one of the human's is deleted at once, with no confirmation.
    fn delete_view(&mut self, page: ViewPage) {
        if let Some(line) = self.view_refusal() {
            self.result = Some(line);
            return;
        }
        let view = self.current_view(page);
        if !view.own {
            self.result =
                Some("a default view cannot be deleted: e makes an editable copy".to_owned());
            return;
        }
        let own = self
            .current_index(page)
            .saturating_sub(defaults(page).len());
        match self.saved.delete(page, own) {
            Ok(()) => {
                self.show_view(page, 0);
                self.result = Some(format!("view {} deleted", view.name));
            }
            Err(why) => self.result = Some(why),
        }
    }

    /// One key into the editor card. Enter checks the name against the other views of the
    /// page and keeps the view, or says on the card's last line why not.
    fn editor_key(&mut self, key: KeyEvent) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        match editor.key(key) {
            Done::Open => self.editor = Some(editor),
            Done::Cancel => {}
            Done::Save => {
                let page = editor.page;
                let view = editor.view();
                let kept = defaults(page).len();
                // The view being edited does not clash with its own name.
                let taken = self.views_of(page).iter().enumerate().any(|(at, other)| {
                    other.name == view.name
                        && !(editor.editing.is_some() && at.checked_sub(kept) == editor.editing)
                });
                let refused = if view.name.is_empty() {
                    Some("a view needs a name".to_owned())
                } else if taken {
                    Some(format!(
                        "a view of this page is named {} already",
                        view.name
                    ))
                } else {
                    None
                };
                let saved = match refused {
                    Some(line) => Err(line),
                    None => self.saved.save(page, editor.editing, view.clone()),
                };
                match saved {
                    Ok(at) => {
                        if editor.editing.is_none() || self.current_index(page) != kept + at {
                            self.show_view(page, kept + at);
                        }
                        self.result = Some(format!("view {} saved", view.name));
                    }
                    Err(line) => {
                        editor.error = Some(line);
                        self.editor = Some(editor);
                    }
                }
            }
        }
    }

    /// A page key in browsing, a digit or `,`: it closes every open ticket and shows the
    /// page it names, Project on `0`.
    fn page_key(&mut self, key: KeyEvent) -> bool {
        let KeyCode::Char(c) = key.code else {
            return false;
        };
        if !(c.is_ascii_digit() || c == ',') || !key.modifiers.is_empty() {
            return false;
        }
        if let Some(page) = Page::from_key(c) {
            self.tickets.clear();
            self.page = page;
            self.focus = Focus::Content;
        }
        true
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
        // On a mission's ticket `a` answers the mission's oldest open question, whatever
        // else the mission is for the acts.
        let (id, kind) = match (c, self.oldest_open_question()) {
            ('a', Some(question)) => (question, Kind::Question),
            _ => self.target()?,
        };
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
        if !self.bound(&id, kind).iter().any(|(key, _)| *key == c) {
            return None;
        }
        match (kind, c) {
            (Kind::Question, 'a') => ask(Ask::Answer),
            (Kind::Queued | Kind::Underway, 'h') => ask(Ask::Hold),
            (Kind::Draft, 'v') => confirm(Act::Ready { id }),
            (Kind::Proposed, 'v') => confirm(Act::Accept { id }),
            (Kind::Proposed, 'x') => confirm(Act::Reject { id }),
            (Kind::Held, 'u') => confirm(Act::Release { id }),
            (Kind::Draft | Kind::Held | Kind::Underway, 'x') => confirm(Act::AbandonMission { id }),
            (Kind::Problem, 'd') => confirm(Act::Resolve {
                id,
                resolution: Resolution::Done,
            }),
            (Kind::Problem, 'x') => confirm(Act::Resolve {
                id,
                resolution: Resolution::Abandoned,
            }),
            (Kind::DraftInitiative, 'v') => confirm(Act::Activate { id }),
            (Kind::ActiveInitiative, 'd') => confirm(Act::Finish { id }),
            (Kind::DraftInitiative | Kind::ActiveInitiative, 'x') => {
                confirm(Act::AbandonInitiative { id })
            }
            (Kind::RaisedAlert, 'v') => confirm(Act::Acknowledge { id }),
            (Kind::AcknowledgedAlert, 'x') => confirm(Act::Close { id }),
            (Kind::OpenRisk, 'v') => confirm(Act::AcceptRisk { id }),
            // A key this kind does not bind does nothing.
            _ => None,
        }
    }

    /// The keys bound for `id` of `kind`: the kind's own, less `x abandon` of a mission
    /// that a live session works on, as the command refuses it (`mission::live_session`),
    /// judged at the time of the last reading.
    fn bound(&self, id: &str, kind: Kind) -> Vec<(char, &'static str)> {
        let mut keys = kind.keys().to_vec();
        // Only these kinds abandon a mission through the command that checks the session;
        // any other kind, present or future, keeps its keys.
        if matches!(kind, Kind::Draft | Kind::Held | Kind::Underway) && self.live_session(id) {
            keys.retain(|(key, _)| *key != 'x');
        }
        keys
    }

    /// Whether a session of mission `id` is `Running` at the time of the last reading.
    fn live_session(&self, id: &str) -> bool {
        self.snapshot.sessions.iter().any(|session| {
            session
                .mission
                .map(|mission| mission.to_string())
                .as_deref()
                == Some(id)
                && match session.state(self.now()) {
                    SessionState::Running => true,
                    SessionState::Stale | SessionState::Ended | SessionState::Lost => false,
                }
        })
    }

    /// The kind a mission is for the acts, from its state: the same wherever it is picked.
    fn mission_kind(&self, id: &str) -> Option<Kind> {
        let mission = self.snapshot.missions.get(id)?;
        match mission.state {
            MissionState::Draft => Some(Kind::Draft),
            MissionState::Held => Some(Kind::Held),
            MissionState::Problem => Some(Kind::Problem),
            MissionState::Ready | MissionState::Running | MissionState::Review => {
                Some(Kind::Underway)
            }
            // Held while its merge is still to do, which is when the queue takes it.
            MissionState::Done => self
                .snapshot
                .queued
                .iter()
                .any(|queued| queued.mission.id.to_string() == id)
                .then_some(Kind::Queued),
            MissionState::Abandoned => None,
        }
    }

    fn initiative_kind(&self, id: &str) -> Option<Kind> {
        let initiative = self
            .snapshot
            .ledger
            .initiatives
            .iter()
            .find(|initiative| initiative.id.to_string() == id)?;
        match initiative.status {
            InitiativeStatus::Draft => Some(Kind::DraftInitiative),
            InitiativeStatus::Active => Some(Kind::ActiveInitiative),
            InitiativeStatus::Done | InitiativeStatus::Abandoned => None,
        }
    }

    /// The kind of an alert or a risk that waits on the human; the other notes have no act.
    fn note_kind(&self, id: &str) -> Option<Kind> {
        let note = self
            .snapshot
            .ledger
            .notes
            .iter()
            .find(|note| note.id == id)?;
        match (note.word, note.status) {
            ("alert", "raised") => Some(Kind::RaisedAlert),
            ("alert", "acknowledged") => Some(Kind::AcknowledgedAlert),
            ("risk", "open") => Some(Kind::OpenRisk),
            _ => None,
        }
    }

    /// The kind of a mission, an initiative, an alert or a risk, from what the record is.
    fn record_kind(&self, id: &str) -> Option<Kind> {
        match crate::ui::kind_word(id) {
            "mission" => self.mission_kind(id),
            "initiative" => self.initiative_kind(id),
            "alert" | "risk" => self.note_kind(id),
            _ => None,
        }
    }

    /// The item the acts are for, and what it is: the one the open ticket shows, else the
    /// selected one of the content.
    fn target(&self) -> Option<(String, Kind)> {
        let (id, origin) = match self.tickets.last() {
            Some(open) => (open.id.clone(), origin_of(open.kind)),
            None if self.focus == Focus::Content => {
                let picked = self.picked()?;
                (picked.id, picked.origin)
            }
            None => return None,
        };
        let kind = match origin {
            Origin::Inbox => match self.record_kind(&id) {
                Some(kind) => kind,
                None => self
                    .snapshot
                    .waiting
                    .iter()
                    .find(|waiting| waiting.row.id == id)
                    .and_then(|waiting| match waiting.row.state_text() {
                        "open" => Some(Kind::Question),
                        "proposed" => Some(Kind::Proposed),
                        // Anything else waits on nobody: there is no act.
                        _ => None,
                    })?,
            },
            Origin::Mission => self.mission_kind(&id)?,
            Origin::Decision => self
                .snapshot
                .ledger
                .decisions
                .iter()
                .find(|decision| decision.id.to_string() == id)
                .filter(|decision| decision.status == DecisionStatus::Proposed)
                .map(|_| Kind::Proposed)?,
            Origin::Question => self
                .snapshot
                .ledger
                .questions
                .iter()
                .find(|question| question.id.to_string() == id)
                .filter(|question| question.answer.is_none())
                .map(|_| Kind::Question)?,
            Origin::Record => self.record_kind(&id)?,
            Origin::Session => return None,
        };
        Some((id, kind))
    }

    /// The keys bound for the item now selected, with what each does: none when read-only.
    pub fn keys(&self) -> Vec<(char, &'static str)> {
        if self.read_only {
            return Vec::new();
        }
        let mut keys = self
            .target()
            .map_or_else(Vec::new, |(id, kind)| self.bound(&id, kind));
        if self.oldest_open_question().is_some() && !keys.iter().any(|(key, _)| *key == 'a') {
            keys.insert(0, ('a', "answer"));
        }
        keys
    }

    /// The command that settles the record the acts are for, as `status` prints it: the one
    /// the open ticket shows, else the selected one of the content. It runs nothing, so
    /// read-only has it too.
    pub fn next_command(&self) -> Option<String> {
        let id = match self.tickets.last() {
            Some(open) => open.id.clone(),
            None if self.focus == Focus::Content => self.picked()?.id,
            None => return None,
        };
        self.snapshot.next_command(&id)
    }

    /// The open question `a` answers on the ticket of a mission: the oldest asked on it,
    /// the lower identifier when two were asked together.
    fn oldest_open_question(&self) -> Option<String> {
        let ticket = self
            .tickets
            .last()
            .filter(|ticket| ticket.kind == TicketKind::Mission)?;
        self.snapshot
            .ledger
            .questions
            .iter()
            .filter(|question| {
                question.answer.is_none()
                    && question
                        .mission
                        .map(|mission| mission.to_string())
                        .as_deref()
                        == Some(ticket.id.as_str())
            })
            .min_by_key(|question| (question.asked_at, question.id.to_number()))
            .map(|question| question.id.to_string())
    }

    /// Shows a one-line message until the next key.
    pub fn finish(&mut self, line: String) {
        self.result = Some(line);
    }

    /// Shows the result of the act just carried out, whole, under the act's command.
    pub fn show_panel(&mut self, title: String, lines: Vec<String>) {
        self.panel = Some(Panel { title, lines });
    }

    pub fn handle(&mut self, action: Action) -> Flow {
        match action {
            Action::Quit => return Flow::Quit,
            Action::Refresh => return Flow::Reread,
            Action::Help => {
                self.help = true;
                return Flow::Continue;
            }
            Action::Up
            | Action::Down
            | Action::Left
            | Action::Right
            | Action::Tab
            | Action::BackTab
            | Action::Enter
            | Action::Esc
            | Action::Layout => {}
        }
        if !self.tickets.is_empty() {
            self.handle_ticket(action);
            return Flow::Continue;
        }
        match self.focus {
            Focus::Project => return self.handle_project(action),
            Focus::Sidebar => self.handle_sidebar(action),
            Focus::Content => self.handle_content(action),
        }
        Flow::Continue
    }

    /// The project's row: Enter lists the projects, Down goes to the first page, Tab to
    /// the content.
    fn handle_project(&mut self, action: Action) -> Flow {
        match action {
            Action::Enter => return Flow::Projects,
            Action::Down => {
                self.page = Page::ALL.first().copied().unwrap_or(self.page);
                self.focus = Focus::Sidebar;
            }
            Action::Tab => self.focus = Focus::Content,
            Action::Up
            | Action::Left
            | Action::Right
            | Action::BackTab
            | Action::Esc
            | Action::Layout
            | Action::Quit
            | Action::Refresh
            | Action::Help => {}
        }
        Flow::Continue
    }

    fn handle_sidebar(&mut self, action: Action) {
        let at = self.page.index();
        let shown = |index: usize| Page::ALL.get(index).copied().unwrap_or(self.page);
        match action {
            // Up from the first entry reaches the project's row, where the view has one.
            Action::Up if at == 0 && self.context.selector => self.focus = Focus::Project,
            Action::Up => self.page = shown(at.saturating_sub(1)),
            Action::Down => self.page = shown(at + 1),
            Action::Tab | Action::Enter | Action::Right => self.focus = Focus::Content,
            Action::Left
            | Action::BackTab
            | Action::Esc
            | Action::Layout
            | Action::Quit
            | Action::Refresh
            | Action::Help => {}
        }
    }

    fn handle_content(&mut self, action: Action) {
        match action {
            Action::Up => self.move_row(false),
            Action::Down => self.move_row(true),
            Action::Left => self.move_col(false),
            Action::Right => self.move_col(true),
            Action::Tab => self.focus = Focus::Sidebar,
            Action::Enter if self.page == Page::Settings => self.apply_row(),
            Action::Enter => self.open(),
            Action::Layout => match self.page {
                Page::Missions | Page::Sessions => self.switch_layout(),
                Page::Home
                | Page::Inbox
                | Page::Initiatives
                | Page::Drives
                | Page::Notes
                | Page::Decisions
                | Page::Questions
                | Page::Project
                | Page::Settings => {}
            },
            Action::BackTab | Action::Esc | Action::Quit | Action::Refresh | Action::Help => {}
        }
        self.clamp();
    }

    /// What `view.toml` holds as the app stands now.
    const fn values(&self) -> Values {
        Values {
            look: self.look,
            missions: self.missions_layout,
            sessions: self.sessions_layout,
        }
    }

    /// Why a setting cannot be changed now, when that is so: one line.
    fn settings_refusal(&self) -> Option<String> {
        if self.viewing.is_some() {
            Some(
                "cannot change settings: a project opened from the selector is only read"
                    .to_owned(),
            )
        } else if self.read_only && self.context.back {
            Some("cannot change settings: a project opened from view --all is only read".to_owned())
        } else if self.read_only {
            Some("cannot change settings: the view is read-only".to_owned())
        } else {
            self.settings
                .refusal()
                .map(|refusal| refusal.line().to_owned())
        }
    }

    /// `t`: the other layout of the current page, kept in `view.toml` unless nothing may be
    /// written, and then for the session only. A file that was refused refuses the change
    /// too, so it is never overwritten.
    fn switch_layout(&mut self) {
        if let Some(Refusal::File(line)) = self.settings.refusal() {
            self.result = Some(line.clone());
            return;
        }
        let before = self.values();
        match self.page {
            Page::Missions => self.missions_layout = self.missions_layout.other(),
            Page::Sessions => self.sessions_layout = self.sessions_layout.other(),
            Page::Home
            | Page::Inbox
            | Page::Initiatives
            | Page::Drives
            | Page::Notes
            | Page::Decisions
            | Page::Questions
            | Page::Project
            | Page::Settings => return,
        }
        if self.read_only || self.settings.refusal().is_some() {
            return;
        }
        if let Err(why) = self.settings.save(self.values()) {
            self.missions_layout = before.missions;
            self.sessions_layout = before.sessions;
            self.result = Some(why);
        }
    }

    /// Enter on a row of the Settings page: a theme applies at once, a switch toggles and
    /// Icons cycles. The change is kept in `view.toml`, or refused with one line.
    fn apply_row(&mut self) {
        if let Some(line) = self.settings_refusal() {
            self.result = Some(line);
            return;
        }
        let mut look = self.look;
        let said = match self.cursor_of(Page::Settings).list {
            at @ 0..=5 => {
                let Some(theme) = Theme::ALL.get(at).copied() else {
                    return;
                };
                look.theme = theme;
                format!("theme {}", theme.name())
            }
            6 => {
                look.motion = !look.motion;
                format!("motion {}", on_off(look.motion))
            }
            7 => {
                look.backdrop = !look.backdrop;
                format!("forge background {}", on_off(look.backdrop))
            }
            8 => {
                look.icons = look.icons.next();
                format!("icons {}", look.icons.label())
            }
            _ => return,
        };
        let values = Values {
            look,
            ..self.values()
        };
        match self.settings.save(values) {
            Ok(()) => {
                self.look = look;
                self.result = Some(said);
            }
            Err(why) => self.result = Some(why),
        }
    }

    fn move_row(&mut self, down: bool) {
        let page = self.page;
        let shape = self.shape(page);
        let cursor = self.cursor_mut(page);
        match shape {
            Shape::List(len) => cursor.list = step(cursor.list, len, down),
            Shape::Board(lens) => {
                if let (Some(row), Some(len)) =
                    (cursor.rows.get_mut(cursor.col), lens.get(cursor.col))
                {
                    *row = step(*row, *len, down);
                }
            }
        }
    }

    fn move_col(&mut self, right: bool) {
        let page = self.page;
        if let Shape::Board(lens) = self.shape(page) {
            let cursor = self.cursor_mut(page);
            cursor.col = if right {
                (cursor.col + 1).min(lens.len().saturating_sub(1))
            } else {
                cursor.col.saturating_sub(1)
            };
        }
    }

    /// Keeps every selection on a row that exists.
    fn clamp(&mut self) {
        for page in Page::ALL {
            let shape = self.shape(page);
            let cursor = self.cursor_mut(page);
            match shape {
                Shape::List(len) => cursor.list = cursor.list.min(len.saturating_sub(1)),
                Shape::Board(lens) => {
                    cursor.col = cursor.col.min(lens.len().saturating_sub(1));
                    for (row, len) in cursor.rows.iter_mut().zip(&lens) {
                        *row = (*row).min(len.saturating_sub(1));
                    }
                }
            }
        }
    }

    /// Opens the ticket of the selected record over the page.
    fn open(&mut self) {
        if let Some(picked) = self.picked()
            && let Some(ticket) = Ticket::open(&self.snapshot, &picked.id)
        {
            self.tickets.push(ticket);
        }
    }

    /// What a key does inside the open ticket (DEC-0060).
    fn handle_ticket(&mut self, action: Action) {
        let Some(ticket) = self.tickets.last_mut() else {
            return;
        };
        match action {
            // A file shown from a tree goes back to the tree first.
            Action::Esc => {
                if ticket.file.take().is_none() {
                    self.tickets.pop();
                }
            }
            Action::Tab => ticket.next_tab(),
            Action::BackTab => ticket.previous_tab(),
            Action::Up => ticket.up(),
            Action::Down => ticket.down(&self.snapshot),
            // Another record opens over this ticket, which stays under it.
            Action::Enter => {
                if let Some(id) = ticket.enter(&self.snapshot)
                    && let Some(next) = Ticket::open(&self.snapshot, &id)
                {
                    self.tickets.push(next);
                }
            }
            Action::Left => ticket.left(),
            Action::Right => ticket.right(),
            Action::Layout | Action::Quit | Action::Refresh | Action::Help => {}
        }
    }

    /// Takes a new reading, keeping the place and refreshing every open ticket.
    pub fn refresh(&mut self, snapshot: Snapshot) {
        self.snapshot = snapshot;
        self.clamp();
        for ticket in &mut self.tickets {
            ticket.reread(&self.snapshot);
        }
    }
}

const fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}
