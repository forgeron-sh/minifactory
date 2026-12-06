//! The state of the shell and what each key does to it. No terminal here.

use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use minifactory_model::{
    MissionState, NumberedId, Resolution, SessionState, TicketStatus, Timestamp,
};

use super::Context;
use super::act::{Act, Record, acts_on, is_act_key};
use super::checks::{Fetched, RunView, Wanted};
use super::editor::{Done, Editor};
use super::ledger::{
    DecisionRow, DeliveryRow, DriveRow, PRODUCT_TABS, ProductRow, decisions, deliveries, drives,
    product_rows,
};
use super::look::Look;
use super::model::Snapshot;
use super::pages::{
    Layout, MissionCard, MissionColumn, Page, SessionCard, inbox, missions, sessions,
};
use super::saved::SavedViews;
use super::selector::{Choice, ProjectList};
use super::settings::{Refusal, Settings, Values};
use super::theme::{Depth, Theme};
use super::ticket::{Kind as TicketKind, Ticket};
use super::tickets::{TicketColumn, TicketRow, tickets};
use super::views::{
    View, ViewPage, defaults, filter_decisions, filter_deliveries, filter_drives, filter_missions,
    filter_sessions, filter_tickets,
};

/// What a key asks for while browsing (DEC-0082).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `<`: the focus moves between the sidebar and the content.
    Focus,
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
        // A terminal may send `<` with Shift: the character is what counts.
        KeyCode::Char('<') if !ctrl => Some(Action::Focus),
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

/// The record the act keys are for: what it is, and its state as the act table names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub id: String,
    pub record: Record,
    pub state: &'static str,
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
    WontDo,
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
            Ask::WontDo => Act::WontDoTicket {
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
    /// An open question, opened over the page: it is answered.
    Question,
    /// A row of Deliveries or Drives, or a note opened over the page: an delivery, an
    /// alert and a risk have acts (DEC-0098), a drive and the other notes none.
    Record,
}

/// The selections of the seven Tickets pages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TicketPages {
    pub all: Cursor,
    pub bugs: Cursor,
    pub incidents: Cursor,
    pub risks: Cursor,
    pub debt: Cursor,
    pub tasks: Cursor,
    pub requests: Cursor,
}

/// The selection of a page: the column and a row in each column of a board, and the row of
/// a list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cursor {
    pub col: usize,
    pub rows: [usize; 7],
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
    pub deliveries: Cursor,
    pub missions: Cursor,
    pub checks: Cursor,
    pub sessions: Cursor,
    /// One selection for each of the seven Tickets pages.
    pub ticket_pages: TicketPages,
    pub drives: Cursor,
    pub decisions: Cursor,
    pub product: Cursor,
    /// The section of the Product page: Features, Glossary or Identity.
    pub product_tab: usize,
    pub factory: Cursor,
    pub preferences: Cursor,
    pub missions_layout: Layout,
    pub sessions_layout: Layout,
    pub tickets_layout: Layout,
    /// The open tickets, the one on top last (DEC-0060).
    pub tickets: Vec<Ticket>,
    /// The run opened over the Checks page, or over a mission's Checks tab.
    pub run: Option<RunView>,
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
    current: [usize; ViewPage::ALL.len()],
    /// The view editor, when its card is open.
    pub editor: Option<Editor>,
    /// Whether the view was started with `--read-only`, which a return home restores.
    own_read_only: bool,
    /// How many colours the terminal shows.
    pub depth: Depth,
    /// The theme, the icon set and the switches of the Preferences page.
    pub look: Look,
    /// Where they are kept, in `view.toml`, with the layout of each page.
    pub settings: Settings,
    /// The time since the view started, which the spinner turns with.
    pub clock: Duration,
    /// The records with an action the server has not confirmed, shown as pending.
    pub pending: std::collections::BTreeSet<String>,
    /// Whether the server is reached, for the status line.
    pub link: super::live::Link,
}

/// Where a record opened as a ticket stands for the acts: what a page would say of it.
const fn origin_of(kind: TicketKind) -> Origin {
    match kind {
        TicketKind::Mission => Origin::Mission,
        TicketKind::Session => Origin::Session,
        TicketKind::Decision => Origin::Decision,
        TicketKind::Question => Origin::Question,
        TicketKind::Drive | TicketKind::Delivery | TicketKind::Note | TicketKind::Other => {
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
            deliveries: Cursor::default(),
            missions: Cursor::default(),
            checks: Cursor::default(),
            sessions: Cursor::default(),
            ticket_pages: TicketPages::default(),
            drives: Cursor::default(),
            decisions: Cursor::default(),
            product: Cursor::default(),
            product_tab: 0,
            factory: Cursor::default(),
            preferences: Cursor::default(),
            missions_layout: Layout::Board,
            sessions_layout: Layout::Board,
            tickets_layout: Layout::Board,
            tickets: Vec::new(),
            run: None,
            mode: Mode::Browse,
            help: false,
            read_only: false,
            result: None,
            panel: None,
            context: Context::default(),
            chooser: None,
            viewing: None,
            saved: SavedViews::none(),
            current: [0; ViewPage::ALL.len()],
            editor: None,
            own_read_only: false,
            depth: Depth::Rich,
            look: Look::default(),
            settings: Settings::none(),
            clock: Duration::ZERO,
            pending: std::collections::BTreeSet::new(),
            link: super::live::Link::Online,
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
            tickets_layout: values.tickets,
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
            ViewPage::Deliveries => filter_deliveries(deliveries(&self.snapshot), view).len(),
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
            ViewPage::Decisions => filter_decisions(decisions(&self.snapshot), view).len(),
            ViewPage::Tickets
            | ViewPage::Bugs
            | ViewPage::Incidents
            | ViewPage::Risks
            | ViewPage::Debt
            | ViewPage::Tasks
            | ViewPage::Requests => page.ticket_scope().map_or(0, |scope| {
                filter_tickets(tickets(&self.snapshot, scope), view)
                    .iter()
                    .map(Vec::len)
                    .sum()
            }),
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

    /// How Missions shows its current view: as the human chose, but as a list when a
    /// mission it keeps is off the board (DEC-0081).
    pub fn missions_layout_shown(&self) -> Layout {
        let off_board = self
            .missions_shown()
            .get(MissionColumn::ALL.len())
            .is_some_and(|cards| !cards.is_empty());
        if off_board {
            Layout::List
        } else {
            self.missions_layout
        }
    }

    /// The sessions of each column that the current view keeps.
    pub fn sessions_shown(&self) -> Vec<Vec<SessionCard>> {
        filter_sessions(
            sessions(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Sessions),
        )
    }

    /// The tickets of each column of `page` that its current view keeps, and last what is
    /// off the board.
    pub fn tickets_shown(&self, page: Page) -> Vec<Vec<TicketRow>> {
        let (Some(scope), Some(view)) = (page.ticket_scope(), ViewPage::of(page)) else {
            return Vec::new();
        };
        filter_tickets(tickets(&self.snapshot, scope), &self.current_view(view))
    }

    /// How a Tickets page shows its current view: as the human chose, but as a list when a
    /// ticket it keeps is off the board (DEC-0081).
    pub fn tickets_layout_shown(&self, page: Page) -> Layout {
        let off_board = self
            .tickets_shown(page)
            .get(TicketColumn::ALL.len())
            .is_some_and(|rows| !rows.is_empty());
        if off_board {
            Layout::List
        } else {
            self.tickets_layout
        }
    }

    pub fn deliveries_shown(&self) -> Vec<DeliveryRow> {
        filter_deliveries(
            deliveries(&self.snapshot),
            &self.current_view(ViewPage::Deliveries),
        )
    }

    pub fn drives_shown(&self) -> Vec<DriveRow> {
        filter_drives(
            drives(&self.snapshot, self.now()),
            &self.current_view(ViewPage::Drives),
        )
    }

    pub fn decisions_shown(&self) -> Vec<DecisionRow> {
        filter_decisions(
            decisions(&self.snapshot),
            &self.current_view(ViewPage::Decisions),
        )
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

    /// The rows of the section of the Product page that is open.
    pub fn product_shown(&self) -> Vec<ProductRow> {
        product_rows(&self.snapshot, self.product_tab)
    }

    /// Tab and Shift-Tab on the Product page: the next or previous section, from the top.
    fn step_product(&mut self, forward: bool) {
        let count = PRODUCT_TABS.len();
        self.product_tab = if forward {
            (self.product_tab + 1) % count
        } else {
            (self.product_tab + count - 1) % count
        };
        self.product = Cursor::default();
    }

    /// The clock the rows are drawn at: the time of the last reading.
    pub const fn now(&self) -> Timestamp {
        self.snapshot.read_at
    }

    pub const fn cursor_of(&self, page: Page) -> &Cursor {
        match page {
            Page::Home => &self.home,
            Page::Inbox => &self.inbox,
            Page::Deliveries => &self.deliveries,
            Page::Missions => &self.missions,
            Page::Checks => &self.checks,
            Page::Sessions => &self.sessions,
            Page::Tickets => &self.ticket_pages.all,
            Page::Bugs => &self.ticket_pages.bugs,
            Page::Incidents => &self.ticket_pages.incidents,
            Page::Risks => &self.ticket_pages.risks,
            Page::Debt => &self.ticket_pages.debt,
            Page::Tasks => &self.ticket_pages.tasks,
            Page::Requests => &self.ticket_pages.requests,
            Page::Drives => &self.drives,
            Page::Decisions => &self.decisions,
            Page::Product => &self.product,
            Page::Settings => &self.factory,
            Page::Preferences => &self.preferences,
        }
    }

    const fn cursor_mut(&mut self, page: Page) -> &mut Cursor {
        match page {
            Page::Home => &mut self.home,
            Page::Inbox => &mut self.inbox,
            Page::Deliveries => &mut self.deliveries,
            Page::Missions => &mut self.missions,
            Page::Checks => &mut self.checks,
            Page::Sessions => &mut self.sessions,
            Page::Tickets => &mut self.ticket_pages.all,
            Page::Bugs => &mut self.ticket_pages.bugs,
            Page::Incidents => &mut self.ticket_pages.incidents,
            Page::Risks => &mut self.ticket_pages.risks,
            Page::Debt => &mut self.ticket_pages.debt,
            Page::Tasks => &mut self.ticket_pages.tasks,
            Page::Requests => &mut self.ticket_pages.requests,
            Page::Drives => &mut self.drives,
            Page::Decisions => &mut self.decisions,
            Page::Product => &mut self.product,
            Page::Settings => &mut self.factory,
            Page::Preferences => &mut self.preferences,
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
            Page::Missions => {
                let layout = self.missions_layout_shown();
                let shown = self.missions_shown();
                let lens = shown.iter().map(Vec::len);
                // The board has a column per state; a list holds the cards off the board too.
                let lens = match layout {
                    Layout::Board => lens.take(MissionColumn::ALL.len()).collect(),
                    Layout::List => lens.collect(),
                };
                columns(lens, layout)
            }
            Page::Sessions => columns(
                self.sessions_shown().iter().map(Vec::len).collect(),
                self.sessions_layout,
            ),
            Page::Tickets
            | Page::Bugs
            | Page::Incidents
            | Page::Risks
            | Page::Debt
            | Page::Tasks
            | Page::Requests => {
                let layout = self.tickets_layout_shown(page);
                let shown = self.tickets_shown(page);
                let lens = shown.iter().map(Vec::len);
                let lens = match layout {
                    Layout::Board => lens.take(TicketColumn::ALL.len()).collect(),
                    Layout::List => lens.collect(),
                };
                columns(lens, layout)
            }
            Page::Checks => Shape::List(self.snapshot.runs.len()),
            Page::Deliveries => Shape::List(self.deliveries_shown().len()),
            Page::Drives => Shape::List(self.drives_shown().len()),
            Page::Decisions => Shape::List(self.decisions_shown().len()),
            Page::Product => Shape::List(self.product_shown().len()),
            Page::Settings => Shape::List(self.factory_rows().len()),
            Page::Preferences => Shape::List(super::preferences_draw::ROWS),
        }
    }

    /// The rows of the Settings page.
    pub fn factory_rows(&self) -> Vec<super::factory::Row> {
        self.snapshot
            .settings
            .as_ref()
            .map(|settings| super::factory::rows(settings, &self.snapshot.pools))
            .unwrap_or_default()
    }

    /// Enter on a row of the Settings page: the next policy or model is written by the
    /// server, a row that cannot change says why.
    fn change_setting(&mut self) -> Flow {
        if let Some(line) = self.settings_refusal_of_store() {
            self.result = Some(line);
            return Flow::Continue;
        }
        let at = self.cursor_of(Page::Settings).list;
        let Some(row) = self.factory_rows().into_iter().nth(at) else {
            return Flow::Continue;
        };
        match row.enter {
            super::factory::Enter::Set(setting) => Flow::Carry(Act::ChangeSetting { setting }),
            enter @ (super::factory::Enter::Fixed(_) | super::factory::Enter::Shown) => {
                self.result = super::factory::unchanged(&enter);
                Flow::Continue
            }
        }
    }

    /// Why the store cannot be written now, when that is so: the part of
    /// [`Self::settings_refusal`] that does not concern `view.toml`.
    fn settings_refusal_of_store(&self) -> Option<String> {
        if self.viewing.is_some() {
            Some(
                "cannot change settings: a project opened from the selector is only read"
                    .to_owned(),
            )
        } else if self.read_only {
            Some("cannot change settings: the view is read-only".to_owned())
        } else {
            None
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
                let index = match self.missions_layout_shown() {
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
            Page::Tickets
            | Page::Bugs
            | Page::Incidents
            | Page::Risks
            | Page::Debt
            | Page::Tasks
            | Page::Requests => {
                let columns = self.tickets_shown(self.page);
                let flat: Vec<_> = columns.iter().flatten().collect();
                let index = match self.tickets_layout_shown(self.page) {
                    Layout::Board => at(&columns
                        .iter()
                        .take(TicketColumn::ALL.len())
                        .map(Vec::len)
                        .collect::<Vec<_>>())?,
                    Layout::List => cursor.list,
                };
                flat.get(index).map(|row| Picked {
                    id: row.id.clone(),
                    origin: Origin::Record,
                })
            }
            Page::Deliveries => self
                .deliveries_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Record)),
            Page::Drives => self
                .drives_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Record)),
            Page::Decisions => self
                .decisions_shown()
                .get(cursor.list)
                .map(|row| picked(&row.id, Origin::Decision)),
            Page::Checks | Page::Product | Page::Settings | Page::Preferences => None,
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
                if self.run.is_some() {
                    return self.run_key(key);
                }
                if self.page == Page::Checks
                    && self.tickets.is_empty()
                    && self.focus == Focus::Content
                    && key.code == KeyCode::Char('r')
                    && key.modifiers.is_empty()
                    && let Some(flow) = self.rerun_selected()
                {
                    return flow;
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
                match action(key) {
                    Some(action) => self.handle(action),
                    None => {
                        // A letter nothing took: the key line says why it did nothing.
                        if let KeyCode::Char(c) = key.code
                            && c.is_ascii_alphabetic()
                            && !key
                                .modifiers
                                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                        {
                            self.result = Some(self.unbound(c));
                        }
                        Flow::Continue
                    }
                }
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

    /// A key of the saved views, on a page that has them: `n` makes a view, `e` edits one
    /// and `d` deletes it (DEC-0061). Tab and Shift-Tab move between them (DEC-0082).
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
        cursor.rows = [0; 7];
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

    /// A digit in browsing: it closes every open ticket and shows the page it names
    /// (DEC-0076). A page not built yet opens nothing, and the key line says so.
    fn page_key(&mut self, key: KeyEvent) -> bool {
        let KeyCode::Char(c) = key.code else {
            return false;
        };
        if !c.is_ascii_digit() || !key.modifiers.is_empty() {
            return false;
        }
        match super::pages::slot_of_key(c).map(|slot| (slot.name, slot.page)) {
            Some((_, Some(page))) => {
                self.tickets.clear();
                self.page = page;
                self.focus = Focus::Content;
            }
            Some((name, None)) => self.result = Some(format!("{c} {name}: not built yet")),
            None => self.result = Some(format!("{c} opens no page")),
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
                    (Ask::Answer | Ask::Hold | Ask::WontDo, _) => None,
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

    /// The mode an act key starts, when the act table binds it for the record it is
    /// pressed on.
    fn begin(&self, key: KeyEvent) -> Option<Mode> {
        if self.read_only || !key.modifiers.is_empty() {
            return None;
        }
        let KeyCode::Char(c) = key.code else {
            return None;
        };
        // On a mission's ticket `a` answers the mission's oldest open question, whatever
        // else the mission is for the acts.
        let target = match (c, self.oldest_open_question()) {
            ('a', Some(question)) => Target {
                id: question,
                record: Record::Question,
                state: "open",
            },
            _ => self.target()?,
        };
        if !self.bound(&target).iter().any(|(key, _)| *key == c) {
            return None;
        }
        let Target { id, record, state } = target;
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
        match (record, c) {
            (Record::Question, 'a') => ask(Ask::Answer),
            (Record::Mission, 'h') => ask(Ask::Hold),
            (Record::Mission, 'v') if state == "problem" => confirm(Act::Resolve {
                id,
                resolution: Resolution::Done,
            }),
            (Record::Mission, 'v') => confirm(Act::Ready { id }),
            (Record::Mission, 'u') => confirm(Act::Release { id }),
            (Record::Mission, 'x') if state == "problem" => confirm(Act::Resolve {
                id,
                resolution: Resolution::Abandoned,
            }),
            (Record::Mission, 'x') => confirm(Act::AbandonMission { id }),
            (Record::Decision, 'v') => confirm(Act::Accept { id }),
            (Record::Decision, 'x') => confirm(Act::Reject { id }),
            (Record::Ticket, 'v') => confirm(Act::AcceptTicket { id }),
            (Record::Ticket, 'y') => {
                let advice = self.recommended(&id)?;
                confirm(Act::ConfirmRecommendation { id, advice })
            }
            (Record::Ticket, 'n') => confirm(Act::RefuseRecommendation { id }),
            (Record::Ticket, 'l') => confirm(Act::WriteMission { ticket: id }),
            (Record::Ticket, 'x') => ask(Ask::WontDo),
            // A row of the table with no act here would be a fault of the table: nothing.
            _ => None,
        }
    }

    /// What the key line says of a letter that nothing took: the act table does not bind
    /// it on this record in this state, or binds no act at all here.
    fn unbound(&self, c: char) -> String {
        if self.read_only && is_act_key(c) {
            return format!("{c} does nothing: the view is read-only");
        }
        let Some(target) = self.target() else {
            return format!("{c} does nothing here");
        };
        let states: Vec<&str> = super::act::ACTS
            .iter()
            .filter(|act| act.record == target.record && act.key == c)
            .flat_map(|act| act.states.iter().copied())
            .collect();
        if states.is_empty() {
            format!("{c} does nothing on {}", target.id)
        } else if target.record == Record::Mission
            && c == 'x'
            && states.contains(&target.state)
            && self.live_session(&target.id)
        {
            format!("x does nothing on {}: a session works on it", target.id)
        } else {
            format!(
                "{c} does nothing on {}, which is {}: it acts when {}",
                target.id,
                target.state,
                states.join(", ")
            )
        }
    }

    /// The keys bound for `target`: its rows of the act table, less `x abandon` of a
    /// mission that a live session works on, as the command refuses it
    /// (`mission::live_session`), judged at the time of the last reading.
    fn bound(&self, target: &Target) -> Vec<(char, &'static str)> {
        let mut keys: Vec<(char, &'static str)> = acts_on(target.record, target.state)
            .map(|act| (act.key, act.label))
            .collect();
        if target.record == Record::Mission
            && target.state != "problem"
            && self.live_session(&target.id)
        {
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

    /// A mission's state as the act table names it: its own, or `queued` when it is done
    /// and its merge is still to do, which is when the queue takes it.
    fn mission_state(&self, id: &str) -> Option<&'static str> {
        let mission = self.snapshot.missions.get(id)?;
        let queued = || {
            self.snapshot
                .queued
                .iter()
                .any(|queued| queued.mission.id.to_string() == id)
        };
        Some(match mission.state {
            MissionState::Done if queued() => "queued",
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Done
            | MissionState::Problem
            | MissionState::Held
            | MissionState::Abandoned => mission.state.as_str(),
        })
    }

    /// The advice now on the ticket `id`, as the last reading holds it.
    fn recommended(&self, id: &str) -> Option<minifactory_model::Advice> {
        self.snapshot
            .ledger
            .tickets
            .iter()
            .find(|ticket| ticket.id.to_string() == id)?
            .recommendation
            .as_ref()
            .map(|recommendation| recommendation.advice.clone())
    }

    /// What `id` is for the act table, and its state, from the record itself.
    fn record_of(&self, id: &str) -> Option<(Record, &'static str)> {
        let ledger = &self.snapshot.ledger;
        match crate::ui::kind_word(id) {
            "mission" => Some((Record::Mission, self.mission_state(id)?)),
            "decision" => ledger
                .decisions
                .iter()
                .find(|decision| decision.id.to_string() == id)
                .map(|decision| (Record::Decision, decision.status.as_str())),
            "question" => ledger
                .questions
                .iter()
                .find(|question| question.id.to_string() == id)
                .map(|question| {
                    let state = if question.answer.is_none() {
                        "open"
                    } else {
                        "answered"
                    };
                    (Record::Question, state)
                }),
            "defect" | "alert" | "risk" | "debt" | "task" | "request" => ledger
                .tickets
                .iter()
                .find(|ticket| ticket.id.to_string() == id)
                .map(|ticket| {
                    // A ticket in triage with advice on it has keys of its own.
                    let state = match (&ticket.recommendation, ticket.status) {
                        (Some(_), TicketStatus::Triage) => "recommended",
                        (_, status) => status.as_str(),
                    };
                    (Record::Ticket, state)
                }),
            // Any other record has no act.
            _ => None,
        }
    }

    /// The record the acts are for: the one the open ticket shows, else the selected one
    /// of the content. A session has no act.
    pub(super) fn target(&self) -> Option<Target> {
        let (id, origin) = match self.tickets.last() {
            Some(open) => (open.id.clone(), origin_of(open.kind)),
            None if self.focus == Focus::Content => {
                let picked = self.picked()?;
                (picked.id, picked.origin)
            }
            None => return None,
        };
        match origin {
            Origin::Session => None,
            Origin::Inbox
            | Origin::Mission
            | Origin::Decision
            | Origin::Question
            | Origin::Record => {
                let (record, state) = self.record_of(&id)?;
                Some(Target { id, record, state })
            }
        }
    }

    /// The keys bound for the item now selected, with what each does: none when read-only.
    pub fn keys(&self) -> Vec<(char, &'static str)> {
        if self.read_only {
            return Vec::new();
        }
        let mut keys = self
            .target()
            .map_or_else(Vec::new, |target| self.bound(&target));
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
            Action::Focus
            | Action::Up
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
            Focus::Content if action == Action::Enter && self.page == Page::Settings => {
                return self.change_setting();
            }
            Focus::Content => self.handle_content(action),
        }
        Flow::Continue
    }

    /// The project's row: Enter or Right lists the projects, Down goes to the first page,
    /// `<` to the content.
    fn handle_project(&mut self, action: Action) -> Flow {
        match action {
            Action::Enter | Action::Right => return Flow::Projects,
            Action::Down => {
                self.page = Page::ALL.first().copied().unwrap_or(self.page);
                self.focus = Focus::Sidebar;
            }
            Action::Focus => self.focus = Focus::Content,
            Action::Up
            | Action::Left
            | Action::Tab
            | Action::BackTab
            | Action::Esc
            | Action::Layout
            | Action::Quit
            | Action::Refresh
            | Action::Help => {}
        }
        Flow::Continue
    }

    /// The sidebar: Up and Down move, the page shown as the selection moves; Right, Enter
    /// and `<` give the focus to the content.
    fn handle_sidebar(&mut self, action: Action) {
        let pages = super::pages::sidebar(&self.snapshot, self.page).pages();
        let at = pages
            .iter()
            .position(|page| *page == self.page)
            .unwrap_or(0);
        let shown = |index: usize| pages.get(index).copied().unwrap_or(self.page);
        match action {
            // Up from the first entry reaches the project's row, where the view has one.
            Action::Up if at == 0 && self.context.selector => self.focus = Focus::Project,
            Action::Up => self.page = shown(at.saturating_sub(1)),
            Action::Down => self.page = shown(at + 1),
            Action::Focus | Action::Enter | Action::Right => self.focus = Focus::Content,
            Action::Left
            | Action::Tab
            | Action::BackTab
            | Action::Esc
            | Action::Layout
            | Action::Quit
            | Action::Refresh
            | Action::Help => {}
        }
    }

    /// Whether Left at the selection leaves the content: in a list, or in the first column
    /// of a board.
    fn at_left_edge(&self) -> bool {
        match self.shape(self.page) {
            Shape::List(_) => true,
            Shape::Board(_) => self.cursor().col == 0,
        }
    }

    fn handle_content(&mut self, action: Action) {
        match action {
            Action::Up => self.move_row(false),
            Action::Down => self.move_row(true),
            Action::Left if self.at_left_edge() => self.focus = Focus::Sidebar,
            Action::Left => self.move_col(false),
            Action::Right => self.move_col(true),
            Action::Focus => self.focus = Focus::Sidebar,
            Action::Tab | Action::BackTab => {
                if let Some(page) = ViewPage::of(self.page) {
                    self.step_view(page, action == Action::Tab);
                } else if self.page == Page::Product {
                    self.step_product(action == Action::Tab);
                }
            }
            Action::Enter if self.page == Page::Preferences => self.apply_row(),
            Action::Enter => self.open(),
            Action::Layout => match self.page {
                Page::Missions
                | Page::Sessions
                | Page::Tickets
                | Page::Bugs
                | Page::Incidents
                | Page::Risks
                | Page::Debt
                | Page::Tasks
                | Page::Requests => self.switch_layout(),
                Page::Home
                | Page::Inbox
                | Page::Deliveries
                | Page::Decisions
                | Page::Product
                | Page::Checks
                | Page::Drives
                | Page::Settings
                | Page::Preferences => {}
            },
            Action::Esc | Action::Quit | Action::Refresh | Action::Help => {}
        }
        self.clamp();
    }

    /// What `view.toml` holds as the app stands now.
    const fn values(&self) -> Values {
        Values {
            look: self.look,
            missions: self.missions_layout,
            sessions: self.sessions_layout,
            tickets: self.tickets_layout,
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
            Page::Tickets
            | Page::Bugs
            | Page::Incidents
            | Page::Risks
            | Page::Debt
            | Page::Tasks
            | Page::Requests => self.tickets_layout = self.tickets_layout.other(),
            Page::Home
            | Page::Inbox
            | Page::Deliveries
            | Page::Decisions
            | Page::Product
            | Page::Checks
            | Page::Drives
            | Page::Settings
            | Page::Preferences => return,
        }
        if self.read_only || self.settings.refusal().is_some() {
            return;
        }
        if let Err(why) = self.settings.save(self.values()) {
            self.missions_layout = before.missions;
            self.sessions_layout = before.sessions;
            self.tickets_layout = before.tickets;
            self.result = Some(why);
        }
    }

    /// Enter on a row of the Preferences page: a theme applies at once, a switch toggles and
    /// Icons cycles. The change is kept in `view.toml`, or refused with one line.
    fn apply_row(&mut self) {
        if let Some(line) = self.settings_refusal() {
            self.result = Some(line);
            return;
        }
        let mut look = self.look;
        let said = match self.cursor_of(Page::Preferences).list {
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

    /// `r` on a failed run asks for its failed jobs to be run again; on any other run, or
    /// with nothing that may write, it reads again. None leaves the key to the page.
    fn rerun_selected(&mut self) -> Option<Flow> {
        let record = self.snapshot.runs.get(self.cursor_of(Page::Checks).list)?;
        Some(self.rerun_of(&record.clone()))
    }

    fn rerun_of(&self, record: &minifactory_model::RunRecord) -> Flow {
        if record.state() == minifactory_model::RunState::Failed
            && !self.read_only
            && self.viewing.is_none()
        {
            Flow::Carry(Act::Rerun {
                mission: record.mission.to_string(),
                run: record.run.run,
            })
        } else {
            Flow::Reread
        }
    }

    /// A key inside an open run: tabs, jobs, scrolling, the rerun and leaving it.
    fn run_key(&mut self, key: KeyEvent) -> Flow {
        let Some(run) = self.run.as_mut() else {
            return Flow::Continue;
        };
        let plain = key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT;
        let logs = run.tab_name() == "Logs";
        match key.code {
            KeyCode::Esc => self.run = None,
            KeyCode::Tab => run.next_tab(true),
            KeyCode::BackTab => run.next_tab(false),
            KeyCode::Up | KeyCode::Char('k') if logs && key.modifiers.is_empty() => {
                run.scroll(true);
            }
            KeyCode::Down | KeyCode::Char('j') if logs && key.modifiers.is_empty() => {
                run.scroll(false);
            }
            // The jobs are on the left of the frame: Left and Right choose among them.
            KeyCode::Left if logs => run.select_job(false),
            KeyCode::Right if logs => run.select_job(true),
            KeyCode::Char('r') if plain => {
                let record = run.record.clone();
                return self.rerun_of(&record);
            }
            KeyCode::Char('q') if key.modifiers.is_empty() => return Flow::Quit,
            _ => {}
        }
        Flow::Continue
    }

    /// What the open run still has to ask the server for.
    pub fn take_wanted(&mut self) -> Option<(minifactory_model::MissionId, u64, Wanted)> {
        let run = self.run.as_mut()?;
        let (mission, number) = (run.mission_id(), run.record.run.run);
        run.take_wanted().map(|wanted| (mission, number, wanted))
    }

    /// What the server answered to [`Self::take_wanted`].
    pub fn loaded(&mut self, wanted: &Wanted, answer: Result<Fetched, String>) {
        if let Some(run) = self.run.as_mut() {
            run.loaded(wanted, answer);
        }
    }

    /// Opens the selected run of the Checks page over it.
    fn open_run(&mut self) {
        let at = self.cursor_of(Page::Checks).list;
        self.open_run_at(at);
    }

    /// Opens run `number` of `mission`, from the mission's Checks tab.
    fn open_run_of(&mut self, mission: &str, number: u64) {
        let at = self
            .snapshot
            .runs
            .iter()
            .position(|run| run.mission.to_string() == mission && run.run.run == number);
        if let Some(at) = at {
            self.open_run_at(at);
        }
    }

    fn open_run_at(&mut self, at: usize) {
        if let Some(record) = self.snapshot.runs.get(at) {
            let title = self
                .snapshot
                .missions
                .get(&record.mission.to_string())
                .map(|mission| mission.mission.title.clone())
                .unwrap_or_default();
            self.run = Some(RunView::open(record.clone(), title));
        }
    }

    /// Opens the ticket of the selected record over the page.
    fn open(&mut self) {
        if self.page == Page::Checks {
            self.open_run();
            return;
        }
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
                if let Some(id) = ticket.enter(&self.snapshot) {
                    if let Some((mission, number)) = super::ticket::run_of_pick(&id) {
                        self.open_run_of(&mission, number);
                    } else if let Some(next) = Ticket::open(&self.snapshot, &id) {
                        self.tickets.push(next);
                    }
                }
            }
            Action::Left => ticket.left(),
            Action::Right => ticket.right(),
            Action::Focus | Action::Layout | Action::Quit | Action::Refresh | Action::Help => {}
        }
    }

    /// Takes a new reading, keeping the place and refreshing every open ticket.
    pub fn refresh(&mut self, snapshot: Snapshot) {
        self.snapshot = snapshot;
        self.clamp();
        for ticket in &mut self.tickets {
            ticket.reread(&self.snapshot);
        }
        if let Some(run) = self.run.as_mut() {
            run.reread(&self.snapshot);
        }
    }
}

const fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}
