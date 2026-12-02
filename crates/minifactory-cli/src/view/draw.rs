//! Draws the shell of DEC-0060 with ratatui: a sidebar of pages, the content in a rounded
//! frame under a title bar, and a key line. The accent is the theme's seventh step
//! (DEC-0062); without colour the layout is the same and the glyphs carry the state.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders, Clear};

use super::app::{App, Ask, Chooser, Focus, Mode, Typing};
use super::ledger::{DecisionRow, DriveRow, InitiativeRow, NoteRow, QuestionRow};
use super::pages::{
    InboxRow, Layout, MissionCard, MissionColumn, Page, SessionCard, SessionColumn, counts, inbox,
    mission_glyph, running_now, sidebar,
};
use super::theme::{Depth, Meaning, Theme, meaning, pill_background, selection};
use super::views::ViewPage;
use super::views_draw::{draw_editor, draw_tabs, has_tabs};
use minifactory_model::{DecisionStatus, InitiativeStatus, MissionState};

/// The smallest terminal the shell draws in.
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 20;

/// The width of the sidebar: 22 columns below 140 columns of terminal, 28 below 190, 32
/// above.
pub const fn sidebar_width(terminal: u16) -> u16 {
    if terminal < 140 {
        22
    } else if terminal < 190 {
        28
    } else {
        32
    }
}

/// The styles of the shell, none of them when colour is off.
#[derive(Clone, Copy)]
pub(super) struct Pal {
    pub(super) depth: Depth,
    pub(super) theme: Theme,
}

impl Pal {
    pub(super) const fn new(depth: Depth, theme: Theme) -> Self {
        Self { depth, theme }
    }

    pub(super) fn colour(&self) -> bool {
        self.depth != Depth::Off
    }

    fn painted(colour: Option<Color>) -> Style {
        colour.map_or_else(Style::new, |colour| Style::new().fg(colour))
    }

    fn means(&self, what: Meaning) -> Style {
        Self::painted(meaning(self.depth, what))
    }

    pub(super) fn fg(&self) -> Style {
        Style::new()
    }

    pub(super) fn bold(&self) -> Style {
        Style::new().add_modifier(Modifier::BOLD)
    }

    pub(super) fn dim(&self) -> Style {
        self.means(Meaning::Secondary)
    }

    pub(super) fn faint(&self) -> Style {
        self.means(Meaning::Faint)
    }

    /// The theme's seventh step.
    pub(super) fn accent(&self) -> Style {
        Self::painted(self.theme.accent(self.depth))
    }

    pub(super) fn yellow(&self) -> Style {
        self.means(Meaning::Running)
    }

    pub(super) fn green(&self) -> Style {
        self.means(Meaning::Done)
    }

    pub(super) fn red(&self) -> Style {
        self.means(Meaning::Problem)
    }

    pub(super) fn violet(&self) -> Style {
        self.means(Meaning::Review)
    }

    pub(super) fn orange(&self) -> Style {
        self.means(Meaning::Held)
    }

    /// The selection: its own colours, or reverse video without colour.
    pub(super) fn sel(&self) -> Style {
        match selection(self.depth) {
            Some((fg, bg)) => Style::new().fg(fg).bg(bg),
            None => Style::new().add_modifier(Modifier::REVERSED),
        }
    }

    /// The colour of the page behind a ticket: the faint one, or dim without colour.
    pub(super) fn backdrop(&self) -> Style {
        if self.colour() {
            self.faint()
        } else {
            Style::new().add_modifier(Modifier::DIM)
        }
    }

    /// The grey cell behind a pill; none without colour.
    pub(super) fn pill(&self, tone: Tone) -> Style {
        let style = self.tone(tone);
        match pill_background(self.depth) {
            Some(bg) => style.bg(bg),
            None => style,
        }
    }

    pub(super) fn tone(&self, tone: Tone) -> Style {
        match tone {
            Tone::Fg => self.fg(),
            Tone::Dim => self.dim(),
            Tone::Faint => self.faint(),
            Tone::Accent => self.accent(),
            Tone::Yellow => self.yellow(),
            Tone::Green => self.green(),
            Tone::Red => self.red(),
            Tone::Violet => self.violet(),
            Tone::Orange => self.orange(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Tone {
    Fg,
    Dim,
    Faint,
    Accent,
    Yellow,
    Green,
    Red,
    Violet,
    Orange,
}

pub(super) const fn mission_tone(state: MissionState) -> Tone {
    match state {
        MissionState::Draft | MissionState::Ready => Tone::Dim,
        MissionState::Running => Tone::Yellow,
        MissionState::Review => Tone::Violet,
        MissionState::Done => Tone::Green,
        MissionState::Problem => Tone::Red,
        MissionState::Held => Tone::Orange,
        MissionState::Abandoned => Tone::Faint,
    }
}

pub(super) const fn session_tone(column: SessionColumn) -> Tone {
    match column {
        SessionColumn::Running => Tone::Yellow,
        SessionColumn::Waiting => Tone::Accent,
        SessionColumn::Ended => Tone::Green,
        SessionColumn::Failed => Tone::Red,
    }
}

/// `text` cut to `n` characters, with `…` where it was cut.
pub(super) fn clip(text: &str, n: usize) -> String {
    if text.chars().count() <= n {
        text.to_owned()
    } else {
        let kept: String = text.chars().take(n.saturating_sub(1)).collect();
        format!("{kept}…").chars().take(n).collect()
    }
}

/// Writes `text` at (`x`, `y`) of `area`, cut at its edge.
pub(super) fn put(frame: &mut Frame<'_>, area: Rect, x: u16, y: u16, text: &str, style: Style) {
    if x >= area.width || y >= area.height {
        return;
    }
    frame.buffer_mut().set_stringn(
        area.x + x,
        area.y + y,
        text,
        usize::from(area.width - x),
        style,
    );
}

/// A row of `area` in one style, for a selection.
fn fill(frame: &mut Frame<'_>, area: Rect, y: u16, style: Style) {
    put(
        frame,
        area,
        0,
        y,
        &" ".repeat(usize::from(area.width)),
        style,
    );
}

pub(super) fn width_of(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

/// A rounded frame over `area`, cleared first.
pub(super) fn boxed(frame: &mut Frame<'_>, area: Rect, style: Style, title: Option<&str>) {
    frame.render_widget(Clear, area);
    let mut block = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style);
    if let Some(title) = title {
        block = block.title(format!(" {title} "));
    }
    frame.render_widget(block, area);
}

/// What `area` has left of `rect`, when `rect` sticks out.
fn within(area: Rect, rect: Rect) -> Rect {
    area.intersection(rect)
}

/// Draws the screen at the terminal's depth, or without colour when `NO_COLOR` or the
/// terminal says so (DEC-0041's reader).
pub fn draw(frame: &mut Frame<'_>, app: &App) {
    let depth = if crate::form::reader().colour {
        app.depth
    } else {
        Depth::Off
    };
    draw_at(frame, app, depth);
}

/// Draws the screen, with the app's depth when `colour` is on and none otherwise.
pub fn draw_with(frame: &mut Frame<'_>, app: &App, colour: bool) {
    draw_at(frame, app, if colour { app.depth } else { Depth::Off });
}

/// Draws the screen at `depth`.
pub fn draw_at(frame: &mut Frame<'_>, app: &App, depth: Depth) {
    let pal = Pal::new(depth, app.theme());
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        put(
            frame,
            area,
            0,
            0,
            "Make the terminal at least 80x20.",
            pal.red(),
        );
        return;
    }
    let nw = sidebar_width(area.width);
    draw_sidebar(frame, area, nw, app, pal);
    let shell = Rect::new(
        area.x + nw,
        area.y,
        area.width - nw - 1,
        area.height.saturating_sub(1),
    );
    boxed(frame, shell, pal.faint(), None);
    let win = Rect::new(
        shell.x + 2,
        shell.y + 1,
        shell.width.saturating_sub(4),
        shell.height.saturating_sub(2),
    );
    draw_content(frame, win, app, pal);
    if app.page != Page::Home {
        // The rule touches the frame on both sides.
        let rule = format!(
            "├{}┤",
            "─".repeat(usize::from(shell.width.saturating_sub(2)))
        );
        put(frame, shell, 0, 2, &rule, pal.faint());
    }
    if app.tickets.is_empty() {
        draw_bottom(frame, area, nw, app, pal);
    } else {
        super::ticket_draw::draw_ticket(frame, area, app, pal);
        draw_status(frame, area, app, pal);
    }
    if let Some(chooser) = &app.chooser {
        draw_chooser(frame, area, chooser, app, pal);
    }
    if let Some(editor) = &app.editor {
        draw_editor(frame, area, editor, pal);
    }
    if app.help {
        draw_help(frame, area, pal);
    }
}

fn draw_sidebar(frame: &mut Frame<'_>, area: Rect, nw: u16, app: &App, pal: Pal) {
    let bar = Rect::new(area.x, area.y, nw, area.height);
    let side = sidebar(&app.snapshot);
    put(
        frame,
        bar,
        2,
        1,
        "▟",
        pal.accent().add_modifier(Modifier::BOLD),
    );
    put(frame, bar, 4, 1, "Minifactory", pal.bold());
    // The project's row: the selector, which shows a chevron while it has the focus.
    let on_project = app.focus == Focus::Project && app.context.selector;
    if on_project {
        put(
            frame,
            bar,
            1,
            3,
            &" ".repeat(usize::from(nw).saturating_sub(2)),
            pal.sel(),
        );
    }
    put(
        frame,
        bar,
        2,
        3,
        "▣",
        if on_project { pal.sel() } else { pal.faint() },
    );
    put(
        frame,
        bar,
        4,
        3,
        &clip(app.project_name(), usize::from(nw).saturating_sub(9)),
        if on_project { pal.sel() } else { pal.dim() },
    );
    if on_project {
        put(frame, bar, nw.saturating_sub(3), 3, "⌄", pal.sel());
    }
    let low = area.height;
    // Entries and section names take rows 5 on, the two counts the third and second rows
    // from the bottom. When they do not all fit, the blank rows before the section names
    // give way first: at the 20 rows DEC-0060 allows, that is enough to keep the counts.
    let rows = |gaps: u16| {
        let entries = side.top.len() + side.workshop.len() + side.ledger.len();
        u16::try_from(entries)
            .unwrap_or(u16::MAX)
            .saturating_add(2 + gaps)
    };
    let gap = u16::from(5 + rows(2) <= low.saturating_sub(3));
    let mut y = 5;
    let entry = |frame: &mut Frame<'_>, y: u16, page: Page, count: Option<usize>| {
        let on = page == app.page;
        let hl = on && app.focus == Focus::Sidebar;
        let attr = if hl {
            pal.sel()
        } else if on {
            pal.bold()
        } else {
            pal.dim()
        };
        if hl {
            put(
                frame,
                bar,
                1,
                y,
                &" ".repeat(usize::from(nw).saturating_sub(2)),
                pal.sel(),
            );
        }
        let glyph = if page == Page::Inbox && count.is_some_and(|n| n > 0) && !hl {
            pal.accent()
        } else {
            attr
        };
        put(frame, bar, 2, y, page.glyph(), glyph);
        put(frame, bar, 4, y, page.title(), attr);
        if let Some(n) = count.filter(|n| *n > 0) {
            let text = n.to_string();
            let style = if hl {
                pal.sel()
            } else if page == Page::Inbox {
                pal.accent()
            } else {
                pal.faint()
            };
            put(
                frame,
                bar,
                nw.saturating_sub(2 + width_of(&text)),
                y,
                &text,
                style,
            );
        }
    };
    for e in &side.top {
        entry(frame, y, e.page, e.count);
        y += 1;
    }
    y += gap;
    put(frame, bar, 2, y, "Workshop", pal.faint());
    y += 1;
    for e in &side.workshop {
        entry(frame, y, e.page, e.count);
        y += 1;
    }
    y += gap;
    put(frame, bar, 2, y, "Ledger", pal.faint());
    y += 1;
    for e in &side.ledger {
        entry(frame, y, e.page, e.count);
        y += 1;
    }
    // Below the 20 rows the view asks for, the counts give way to the last entry (Home
    // and `status` carry them).
    if y <= low.saturating_sub(3) {
        put(
            frame,
            bar,
            2,
            low.saturating_sub(3),
            &format!("◍ {} running", side.running),
            pal.yellow(),
        );
        put(
            frame,
            bar,
            2,
            low.saturating_sub(2),
            &format!("○ {} queued", side.queued),
            pal.dim(),
        );
    }
}

fn draw_content(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    if let Some(page) = ViewPage::of(app.page) {
        draw_tabs(frame, win, app, page, pal);
    }
    match app.page {
        Page::Home => draw_home(frame, win, app, pal),
        Page::Inbox => {
            topbar(frame, win, "Inbox", None, pal);
            draw_inbox(frame, win, app, pal);
        }
        Page::Missions => {
            let layout = app.missions_layout;
            topbar(frame, win, "Missions", Some(layout), pal);
            let columns = app.missions_shown();
            match layout {
                Layout::Board => {
                    let cols: Vec<BoardColumn> = MissionColumn::ALL
                        .iter()
                        .zip(&columns)
                        .map(|(column, cards)| BoardColumn {
                            glyph: column.glyph(),
                            title: column.title(),
                            cards: cards.iter().map(mission_view).collect(),
                        })
                        .collect();
                    draw_board(frame, win, app, &cols, pal);
                }
                Layout::List => {
                    let rows: Vec<ListRow> = columns.iter().flatten().map(mission_row).collect();
                    draw_list(frame, win, app, &rows, pal);
                }
            }
        }
        Page::Initiatives => {
            topbar(frame, win, "Initiatives", None, pal);
            let rows: Vec<ListRow> = app.initiatives_shown().iter().map(initiative_row).collect();
            draw_list(frame, win, app, &rows, pal);
        }
        Page::Drives => {
            topbar(frame, win, "Drives", None, pal);
            let rows: Vec<ListRow> = app.drives_shown().iter().map(drive_row).collect();
            draw_list(frame, win, app, &rows, pal);
        }
        Page::Notebooks => {
            topbar(frame, win, "Notebooks", None, pal);
            let rows: Vec<ListRow> = app.notes_shown().iter().map(note_row).collect();
            draw_list(frame, win, app, &rows, pal);
        }
        Page::Decisions => {
            topbar(frame, win, "Decisions", None, pal);
            let rows: Vec<ListRow> = app.decisions_shown().iter().map(decision_row).collect();
            draw_list(frame, win, app, &rows, pal);
        }
        Page::Questions => {
            topbar(frame, win, "Questions", None, pal);
            let rows: Vec<ListRow> = app.questions_shown().iter().map(question_row).collect();
            draw_list(frame, win, app, &rows, pal);
        }
        Page::Sessions => {
            let layout = app.sessions_layout;
            topbar(frame, win, "Sessions", Some(layout), pal);
            let columns = app.sessions_shown();
            match layout {
                Layout::Board => {
                    let cols: Vec<BoardColumn> = SessionColumn::ALL
                        .iter()
                        .zip(&columns)
                        .map(|(column, cards)| BoardColumn {
                            glyph: column.glyph(),
                            title: column.title(),
                            cards: cards.iter().map(session_view).collect(),
                        })
                        .collect();
                    draw_board(frame, win, app, &cols, pal);
                }
                Layout::List => {
                    let rows: Vec<ListRow> = columns.iter().flatten().map(session_row).collect();
                    draw_list(frame, win, app, &rows, pal);
                }
            }
        }
    }
}

/// The title on the left, and on the right the layouts the page has, the current one
/// highlighted, then the key that switches them.
fn topbar(frame: &mut Frame<'_>, win: Rect, title: &str, layout: Option<Layout>, pal: Pal) {
    put(frame, win, 2, 0, title, pal.bold());
    let Some(layout) = layout else {
        return;
    };
    let parts = [
        (" Board ", layout == Layout::Board),
        (" List ", layout == Layout::List),
        (" t", false),
    ];
    let total: u16 = parts.iter().map(|(text, _)| width_of(text)).sum();
    let mut x = win.width.saturating_sub(2 + total);
    for (text, on) in parts {
        let style = if on {
            pal.sel().add_modifier(Modifier::BOLD)
        } else if text == " t" {
            pal.faint()
        } else {
            pal.dim()
        };
        put(frame, win, x, 0, text, style);
        x += width_of(text);
    }
}

/// The first row under the rule and its blank row: where the rows and the heads of a page
/// start (the prototype's).
const TOP: u16 = 3;

/// Where the rows of the current page start: two lines lower under the tabs of a page
/// that has views.
fn rows_top(app: &App) -> u16 {
    if has_tabs(app.page) { TOP + 2 } else { TOP }
}

/// The first row of a window of `rows` rows that keeps `selected` in sight.
const fn first_of(selected: usize, rows: usize) -> usize {
    if rows == 0 {
        0
    } else {
        (selected + 1).saturating_sub(rows)
    }
}

fn draw_home(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    let snapshot = &app.snapshot;
    let n = counts(snapshot);
    let stats = [
        (format!("◆ {} need you", n.need), pal.accent()),
        (format!("◍ {} running", n.running), pal.yellow()),
        (format!("○ {} queued", n.queued), pal.dim()),
        (format!("● {} done", n.done), pal.green()),
    ];
    let rows = inbox(snapshot, app.now());
    let live = running_now(snapshot, app.now());
    // The rows the two cards can show: the counts line, a blank row, the two cards with four
    // rows of their own, and a blank row between them take the rest.
    let budget = usize::from(win.height).saturating_sub(12);
    let live_shown = live.len().min(2.max(budget.saturating_sub(rows.len())));
    let needs_shown = rows.len().min(budget.saturating_sub(live_shown).max(1));
    let needs_h = u16::try_from(needs_shown.max(1) + 4).unwrap_or(5);
    let live_h = u16::try_from(live_shown.max(1) + 4).unwrap_or(5);
    // Centred as the prototype's Home: the block of the line and the cards in the window.
    let block = 2 + needs_h + 1 + live_h;
    let y0 = std::cmp::max(1, win.height.saturating_sub(block) / 2);
    let total: u16 = stats.iter().map(|(text, _)| width_of(text)).sum::<u16>() + 4 * 3;
    let mut x = win.width.saturating_sub(total) / 2;
    for (text, style) in &stats {
        put(frame, win, x, y0, text, *style);
        x += width_of(text) + 4;
    }
    let cw = win.width.saturating_sub(8).min(72);
    let cx = win.width.saturating_sub(cw) / 2;
    let card = within(win, Rect::new(win.x + cx, win.y + y0 + 2, cw, needs_h));
    let focus = app.focus == Focus::Content;
    boxed(
        frame,
        card,
        if focus { pal.accent() } else { pal.faint() },
        Some("Needs you"),
    );
    let selected = app.cursor_of(Page::Home).list;
    let first = first_of(selected, needs_shown);
    if rows.is_empty() {
        put(frame, card, 2, 2, "Nothing waits on you.", pal.dim());
    }
    // The prototype's columns: the glyph at 2, the identifier at 4, the text at 14, and a
    // short fact flush right, cut at 16.
    for (i, row) in rows.iter().skip(first).take(needs_shown).enumerate() {
        let y = u16::try_from(2 + i).unwrap_or(2);
        let on = first + i == selected && focus;
        if on {
            put(
                frame,
                card,
                1,
                y,
                &" ".repeat(usize::from(card.width).saturating_sub(2)),
                pal.sel(),
            );
        }
        let (glyph, id, title, sub) = if on {
            (pal.sel(), pal.sel(), pal.sel(), pal.sel())
        } else {
            (pal.accent(), pal.dim(), pal.fg(), pal.faint())
        };
        put(frame, card, 2, y, "◆", glyph);
        put(frame, card, 4, y, &row.id, id);
        // The short fact is flush right and whole up to 24 cells; the title keeps what is left.
        let short = clip(&row.short, 24);
        let short_x = card.width.saturating_sub(2 + width_of(&short));
        put(
            frame,
            card,
            14,
            y,
            &clip(&row.title, usize::from(short_x.saturating_sub(16))),
            title,
        );
        put(frame, card, short_x, y, &short, sub);
    }
    if rows.len() > needs_shown + first {
        let y = u16::try_from(2 + needs_shown).unwrap_or(2);
        put(
            frame,
            card,
            4,
            y,
            &format!("+{} more", rows.len() - needs_shown - first),
            pal.faint(),
        );
    }
    let top = y0 + 2 + needs_h + 1;
    if top + 4 > win.height {
        return;
    }
    let card2 = within(win, Rect::new(win.x + cx, win.y + top, cw, live_h));
    boxed(frame, card2, pal.faint(), Some("Running now"));
    if live.is_empty() {
        put(frame, card2, 2, 2, "Nothing runs.", pal.dim());
    }
    for (i, session) in live.iter().take(live_shown).enumerate() {
        let y = u16::try_from(2 + i).unwrap_or(2);
        put(frame, card2, 2, y, "◍", pal.yellow());
        put(frame, card2, 4, y, &session.mission, pal.dim());
        let text = format!("{} · {}", session.role, session.title);
        put(
            frame,
            card2,
            14,
            y,
            &clip(&text, usize::from(cw).saturating_sub(32)),
            pal.fg(),
        );
        put(
            frame,
            card2,
            cw.saturating_sub(18),
            y,
            &session.id,
            pal.faint(),
        );
        put(
            frame,
            card2,
            cw.saturating_sub(8),
            y,
            &format!("{:>5}", session.duration),
            pal.faint(),
        );
    }
}

fn draw_inbox(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    let rows: Vec<InboxRow> = inbox(&app.snapshot, app.now());
    if rows.is_empty() {
        put(frame, win, 2, TOP, "Nothing waits on you.", pal.dim());
        return;
    }
    let room = usize::from(win.height).saturating_sub(usize::from(TOP));
    let selected = app.cursor_of(Page::Inbox).list;
    let first = first_of(selected, room);
    let id_w = rows
        .iter()
        .map(|row| row.id.chars().count())
        .max()
        .unwrap_or(8)
        .max(8);
    let title_x = 4 + u16::try_from(id_w).unwrap_or(8) + 2;
    for (i, row) in rows.iter().skip(first).take(room).enumerate() {
        let y = TOP + u16::try_from(i).unwrap_or(0);
        let on = first + i == selected && app.focus == Focus::Content;
        if on {
            fill(
                frame,
                Rect::new(win.x, win.y + y, win.width, 1),
                0,
                pal.sel(),
            );
        }
        let sel = |style: Style| if on { pal.sel() } else { style };
        put(frame, win, 2, y, "◆", sel(pal.accent()));
        put(frame, win, 4, y, &row.id, sel(pal.dim()));
        let age_w = 6;
        let age = format!("{:>age_w$}", row.age);
        let age_x = win.width.saturating_sub(2 + width_of(&age));
        put(frame, win, age_x, y, &age, sel(pal.faint()));
        let reason = clip(&row.reason, usize::from(win.width / 3));
        let reason_x = age_x.saturating_sub(2 + width_of(&reason));
        let title_room = usize::from(reason_x.saturating_sub(title_x + 2));
        if title_room >= 12 {
            put(frame, win, reason_x, y, &reason, sel(pal.faint()));
            put(
                frame,
                win,
                title_x,
                y,
                &clip(&row.title, title_room),
                sel(pal.fg()),
            );
        } else {
            let all = usize::from(age_x.saturating_sub(title_x + 2));
            put(
                frame,
                win,
                title_x,
                y,
                &clip(&row.title, all),
                sel(pal.fg()),
            );
        }
    }
    if rows.len() > first + room {
        let y = TOP + u16::try_from(room).unwrap_or(0);
        put(
            frame,
            win,
            4,
            y.saturating_sub(1),
            &format!("+{} more", rows.len() - first - room),
            pal.faint(),
        );
    }
}

/// A card of a board, as text and tones.
struct CardView {
    id: String,
    corner: String,
    corner_tone: Tone,
    glyph: &'static str,
    glyph_tone: Tone,
    title: String,
    line: String,
    line_tone: Tone,
    foot: String,
}

struct BoardColumn {
    glyph: &'static str,
    title: &'static str,
    cards: Vec<CardView>,
}

/// `▮▮▯` for a difficulty.
pub(super) fn bars(difficulty: &str) -> String {
    let n = match difficulty {
        "low" => 1,
        "medium" => 2,
        "high" => 3,
        _ => 0,
    };
    if n == 0 {
        String::new()
    } else {
        format!("{}{}", "▮".repeat(n), "▯".repeat(3 - n))
    }
}

fn mission_view(card: &MissionCard) -> CardView {
    let line_tone = if card.state == MissionState::Held {
        Tone::Orange
    } else if card.asked || card.state == MissionState::Draft {
        Tone::Accent
    } else if card.state == MissionState::Problem {
        Tone::Red
    } else {
        Tone::Dim
    };
    let foot: Vec<String> = [bars(&card.difficulty), card.lane.clone()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    let mut foot_text = foot.join(" ");
    if let Some((done, total)) = card.progress {
        if !foot_text.is_empty() {
            foot_text.push_str(" · ");
        }
        foot_text.push_str(&format!("{done}/{total}"));
    }
    CardView {
        id: card.id.clone(),
        corner: card.corner.clone(),
        corner_tone: if card.live { Tone::Yellow } else { Tone::Faint },
        glyph: mission_glyph(card.state),
        glyph_tone: mission_tone(card.state),
        title: card.title.clone(),
        line: card.line.clone(),
        line_tone,
        foot: foot_text,
    }
}

fn session_view(card: &SessionCard) -> CardView {
    CardView {
        id: card.id.clone(),
        corner: card.corner.clone(),
        corner_tone: if card.column == SessionColumn::Running {
            Tone::Yellow
        } else {
            Tone::Faint
        },
        glyph: card.column.glyph(),
        glyph_tone: session_tone(card.column),
        title: format!("{} · {}", card.role, card.mission),
        line: card.line.clone(),
        line_tone: if card.column == SessionColumn::Failed {
            Tone::Red
        } else {
            Tone::Dim
        },
        foot: card.host.clone(),
    }
}

/// The height of a card: its frame and four rows.
const CARD_H: u16 = 6;

fn draw_board(frame: &mut Frame<'_>, win: Rect, app: &App, columns: &[BoardColumn], pal: Pal) {
    let top = rows_top(app);
    let n = u16::try_from(columns.len()).unwrap_or(1).max(1);
    let cw = win.width.saturating_sub(2) / n;
    let cursor = app.cursor();
    let focus_content = app.focus == Focus::Content;
    let visible = usize::from(win.height.saturating_sub(top + 2) / CARD_H);
    for (ci, column) in columns.iter().enumerate() {
        let x = 1 + u16::try_from(ci).unwrap_or(0) * cw;
        let focus = ci == cursor.col && focus_content;
        let head = format!("{} {}", column.glyph, column.title);
        put(
            frame,
            win,
            x + 1,
            top,
            &head,
            if focus { pal.bold() } else { pal.dim() },
        );
        put(
            frame,
            win,
            x + 2 + width_of(&head),
            top,
            &column.cards.len().to_string(),
            pal.faint(),
        );
        let selected = cursor.rows.get(ci).copied().unwrap_or(0);
        let first = if focus {
            first_of(selected, visible)
        } else {
            0
        };
        for (ri, card) in column.cards.iter().enumerate().skip(first).take(visible) {
            let y = top + 2 + u16::try_from(ri - first).unwrap_or(0) * CARD_H;
            let rect = within(
                win,
                Rect::new(win.x + x, win.y + y, cw.saturating_sub(1), CARD_H),
            );
            if rect.width < 6 || rect.height < 3 {
                continue;
            }
            let on = focus && ri == selected;
            boxed(
                frame,
                rect,
                if on { pal.accent() } else { pal.faint() },
                None,
            );
            draw_card(frame, rect, card, on, pal);
        }
        let shown = column.cards.len().saturating_sub(first).min(visible);
        let hidden = column.cards.len().saturating_sub(first + shown);
        if hidden > 0 {
            let y = top + 2 + u16::try_from(shown).unwrap_or(0) * CARD_H;
            put(
                frame,
                win,
                x + 2,
                y,
                &format!("+{hidden} more"),
                pal.faint(),
            );
        }
    }
}

fn draw_card(frame: &mut Frame<'_>, card: Rect, view: &CardView, on: bool, pal: Pal) {
    let iw = usize::from(card.width.saturating_sub(5));
    // The corner fact is whole at every width the card has room for it; the identifier
    // gives way to it first.
    let inner = card.width.saturating_sub(4);
    let corner = clip(&view.corner, usize::from(inner));
    let corner_w = width_of(&corner);
    let corner_x = card.width.saturating_sub(2 + corner_w);
    let id_room = if corner_w > 0 {
        usize::from(corner_x.saturating_sub(3))
    } else {
        iw
    };
    put(
        frame,
        card,
        2,
        1,
        &clip(&view.id, id_room.min(iw)),
        pal.dim(),
    );
    if corner_w > 0 {
        put(
            frame,
            card,
            corner_x,
            1,
            &corner,
            pal.tone(view.corner_tone),
        );
    }
    put(frame, card, 2, 2, view.glyph, pal.tone(view.glyph_tone));
    let title = if on { pal.bold() } else { pal.fg() };
    put(
        frame,
        card,
        4,
        2,
        &clip(&view.title, iw.saturating_sub(2)),
        title,
    );
    put(
        frame,
        card,
        2,
        3,
        &clip(&view.line, iw),
        pal.tone(view.line_tone),
    );
    put(frame, card, 2, 4, &clip(&view.foot, iw), pal.faint());
}

/// A row of a list: its glyph, identifier and title, the pills on the right and the age.
struct ListRow {
    glyph: &'static str,
    glyph_tone: Tone,
    id: String,
    title: String,
    pills: Vec<(String, Tone, String)>,
    age: String,
}

fn mission_row(card: &MissionCard) -> ListRow {
    let mut pills = Vec::new();
    if card.asked {
        pills.push(("◆".to_owned(), Tone::Accent, "needs you".to_owned()));
    }
    if card.state == MissionState::Held {
        pills.push(("‖".to_owned(), Tone::Orange, "held".to_owned()));
    }
    if card.round > 0 {
        pills.push((
            "·".to_owned(),
            Tone::Violet,
            format!("round {}", card.round),
        ));
    }
    if !card.lane.is_empty() {
        let tone = if card.lane == "light" {
            Tone::Green
        } else {
            Tone::Violet
        };
        pills.push(("·".to_owned(), tone, card.lane.clone()));
    }
    if !card.difficulty.is_empty() {
        pills.push((bars(&card.difficulty), Tone::Dim, card.difficulty.clone()));
    }
    ListRow {
        glyph: mission_glyph(card.state),
        glyph_tone: mission_tone(card.state),
        id: card.id.clone(),
        title: card.title.clone(),
        pills,
        age: card.age.clone(),
    }
}

fn session_row(card: &SessionCard) -> ListRow {
    let (glyph, tone) = card.mission_state.map_or(("·", Tone::Dim), |state| {
        (mission_glyph(state), mission_tone(state))
    });
    let how = if card.line == card.mission_title {
        String::new()
    } else {
        format!(" · {}", card.line)
    };
    ListRow {
        glyph: card.column.glyph(),
        glyph_tone: session_tone(card.column),
        id: card.id.clone(),
        title: format!("{} of {}{how}", capitalised(&card.role), card.mission_title),
        pills: vec![
            (glyph.to_owned(), tone, card.mission.clone()),
            ("▸".to_owned(), Tone::Dim, card.role.clone()),
            ("·".to_owned(), Tone::Dim, card.host.clone()),
        ],
        age: card.corner.clone(),
    }
}

pub(super) const fn initiative_tone(status: InitiativeStatus) -> Tone {
    match status {
        InitiativeStatus::Draft => Tone::Dim,
        InitiativeStatus::Active => Tone::Yellow,
        InitiativeStatus::Done => Tone::Green,
        InitiativeStatus::Abandoned => Tone::Faint,
    }
}

fn initiative_row(row: &InitiativeRow) -> ListRow {
    // The bar is green once every mission is done, and the accent while some are not.
    let tone = if row.done == row.total {
        Tone::Green
    } else {
        Tone::Accent
    };
    ListRow {
        glyph: row.glyph,
        glyph_tone: initiative_tone(row.status),
        id: row.id.clone(),
        title: row.title.clone(),
        pills: vec![(row.bar.clone(), tone, format!("{}/{}", row.done, row.total))],
        age: String::new(),
    }
}

fn drive_row(row: &DriveRow) -> ListRow {
    let cleaned = row.state == "cleaned";
    let scope = if row.scope == "project" {
        Tone::Violet
    } else {
        Tone::Dim
    };
    ListRow {
        glyph: "▣",
        glyph_tone: if cleaned { Tone::Faint } else { Tone::Fg },
        id: row.id.clone(),
        title: row.name.clone(),
        pills: vec![
            ("·".to_owned(), scope, row.scope.to_owned()),
            (
                "·".to_owned(),
                if cleaned { Tone::Faint } else { Tone::Green },
                row.state.to_owned(),
            ),
        ],
        age: row.saved.clone(),
    }
}

fn note_row(row: &NoteRow) -> ListRow {
    let kind = match row.word {
        "debt" => Tone::Yellow,
        "defect" => Tone::Red,
        "risk" => Tone::Orange,
        "trap" => Tone::Violet,
        "alert" => Tone::Accent,
        // A plain note, and any type a later decision adds.
        _ => Tone::Dim,
    };
    ListRow {
        glyph: "✎",
        glyph_tone: if row.live { Tone::Fg } else { Tone::Dim },
        id: row.id.clone(),
        title: row.title.clone(),
        pills: vec![
            ("·".to_owned(), kind, row.word.to_owned()),
            (
                "·".to_owned(),
                if row.live { Tone::Dim } else { Tone::Green },
                row.status.to_owned(),
            ),
            ("·".to_owned(), Tone::Dim, row.scope.clone()),
        ],
        age: row.age.clone(),
    }
}

pub(super) const fn decision_tone(status: DecisionStatus) -> Tone {
    match status {
        DecisionStatus::Proposed => Tone::Accent,
        DecisionStatus::Accepted => Tone::Green,
        DecisionStatus::Superseded => Tone::Faint,
        DecisionStatus::Rejected => Tone::Red,
    }
}

fn decision_row(row: &DecisionRow) -> ListRow {
    let tone = decision_tone(row.status);
    ListRow {
        glyph: "◇",
        glyph_tone: tone,
        id: row.id.clone(),
        title: row.title.clone(),
        pills: vec![("·".to_owned(), tone, row.status.as_str().to_owned())],
        age: String::new(),
    }
}

fn question_row(row: &QuestionRow) -> ListRow {
    let mut pills = Vec::new();
    if row.blocking {
        pills.push(("·".to_owned(), Tone::Accent, "blocking".to_owned()));
    }
    pills.push(("·".to_owned(), Tone::Dim, row.scope.clone()));
    pills.push(if row.open {
        ("◆".to_owned(), Tone::Accent, "open".to_owned())
    } else {
        ("✓".to_owned(), Tone::Green, "answered".to_owned())
    });
    ListRow {
        glyph: if row.open { "◆" } else { "✓" },
        glyph_tone: if row.open { Tone::Accent } else { Tone::Green },
        id: row.id.clone(),
        title: row.title.clone(),
        pills,
        age: row.age.clone(),
    }
}

pub(super) fn capitalised(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn draw_list(frame: &mut Frame<'_>, win: Rect, app: &App, rows: &[ListRow], pal: Pal) {
    let top = rows_top(app);
    if rows.is_empty() {
        put(frame, win, 2, top, "Nothing here yet.", pal.dim());
        return;
    }
    let room = usize::from(win.height).saturating_sub(usize::from(top));
    let selected = app.cursor().list;
    let first = first_of(selected, room);
    let id_w = u16::try_from(
        rows.iter()
            .map(|row| row.id.chars().count())
            .max()
            .unwrap_or(8),
    )
    .unwrap_or(8)
    .max(8);
    let title_x = 4 + id_w + 2;
    for (i, row) in rows.iter().skip(first).take(room).enumerate() {
        let y = top + u16::try_from(i).unwrap_or(0);
        let on = first + i == selected && app.focus == Focus::Content;
        if on {
            fill(
                frame,
                Rect::new(win.x, win.y + y, win.width, 1),
                0,
                pal.sel(),
            );
        }
        let sel = |style: Style| if on { pal.sel() } else { style };
        put(frame, win, 2, y, row.glyph, sel(pal.tone(row.glyph_tone)));
        put(frame, win, 4, y, &row.id, sel(pal.dim()));
        let age = format!("{:>7}", row.age);
        let mut x = win.width.saturating_sub(2 + width_of(&age));
        put(frame, win, x, y, &age, sel(pal.faint()));
        x = x.saturating_sub(2);
        // Pills from the right edge leftwards, while the title keeps room.
        for (dot, tone, text) in row.pills.iter().rev() {
            let width = width_of(dot) + width_of(text) + 3;
            if x.saturating_sub(width) < title_x + 20 {
                break;
            }
            x -= width;
            // The grey cell of the pill, the dot in its tone and the word, as the prototype.
            put(
                frame,
                win,
                x,
                y,
                &" ".repeat(usize::from(width)),
                pal.pill(Tone::Dim),
            );
            put(frame, win, x + 1, y, dot, pal.pill(*tone));
            put(
                frame,
                win,
                x + 2 + width_of(dot),
                y,
                text,
                pal.pill(Tone::Dim),
            );
            x = x.saturating_sub(1);
        }
        put(
            frame,
            win,
            title_x,
            y,
            &clip(&row.title, usize::from(x.saturating_sub(title_x + 1))),
            sel(pal.fg()),
        );
    }
    if rows.len() > first + room {
        put(
            frame,
            win,
            4,
            win.height.saturating_sub(1),
            &format!("+{} more", rows.len() - first - room),
            pal.faint(),
        );
    }
}

/// A text on one line, whatever it holds.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The line the confirmation, the input and the last result take: it replaces the key
/// line, over the full width, so the command shown is whole.
fn status_text(app: &App) -> String {
    match &app.mode {
        Mode::Typing(typing) => typing_text(typing),
        Mode::Confirm(act) => format!(
            "{}  [y] run, any other key cancels",
            one_line(&act.command())
        ),
        Mode::Browse => app.result.as_deref().map(one_line).unwrap_or_default(),
    }
}

fn typing_text(typing: &Typing) -> String {
    let (verb, proposed) = match typing.ask {
        Ask::Answer => ("answer", &typing.proposed[..]),
        Ask::Hold => ("hold, reason", &[][..]),
    };
    let options = if proposed.is_empty() {
        String::new()
    } else {
        let numbered: Vec<String> = proposed
            .iter()
            .take(9)
            .enumerate()
            .map(|(at, option)| format!("{} {}", at + 1, one_line(option)))
            .collect();
        format!(" [{}]", numbered.join(" | "))
    };
    format!(
        "{verb} {}{options}: {}_  (Enter submits, Esc cancels)",
        typing.id,
        one_line(&typing.text)
    )
}

/// The key line of the screen: the keys of the selected item first, then those of the
/// screen, under the frame.
pub(super) fn keys_of(app: &App) -> Vec<(String, String)> {
    let mut hints: Vec<(String, String)> = app
        .keys()
        .into_iter()
        .map(|(key, what)| (key.to_string(), what.to_owned()))
        .collect();
    let quit = if app.context.back { "back" } else { "quit" };
    let screen: Vec<(&str, &str)> = if app.chooser.is_some() {
        vec![("↑↓", "move"), ("⏎", "open"), ("Esc", "close"), ("q", quit)]
    } else if app.focus == Focus::Project {
        vec![
            ("⏎", "projects"),
            ("↓", "pages"),
            ("Tab", "content"),
            ("q", quit),
        ]
    } else if let Some(ticket) = app.tickets.last() {
        super::ticket_draw::keys_of_ticket(app, ticket, quit)
    } else {
        let mut keys = vec![
            ("1-9", "pages"),
            ("Tab", "sidebar"),
            ("↑↓←→", "move"),
            ("⏎", "open"),
        ];
        if app.page.has_layouts() {
            keys.push(("t", "list/board"));
        }
        keys.extend([("?", "help"), ("q", quit)]);
        keys
    };
    hints.extend(
        screen
            .into_iter()
            .map(|(key, what)| (key.to_owned(), what.to_owned())),
    );
    hints
}

fn draw_bottom(frame: &mut Frame<'_>, area: Rect, nw: u16, app: &App, pal: Pal) {
    let y = area.height.saturating_sub(1);
    let line = status_text(app);
    if !line.is_empty() {
        put(frame, area, 0, y, &line, pal.fg());
        return;
    }
    let mut x = nw + 2;
    let mut notes = Vec::new();
    if let Some(name) = &app.viewing {
        notes.push(format!("{name}  read-only"));
    } else if app.read_only {
        notes.push("read-only".to_owned());
    }
    if let Some(note) = app.saved.note() {
        notes.push(one_line(note));
    }
    let strays = app.snapshot.strays.len();
    if strays > 0 {
        let s = if strays == 1 { "" } else { "s" };
        notes.push(format!("{strays} stray{s} (minifactory status)"));
    }
    for note in notes {
        put(frame, area, x, y, &note, pal.dim());
        x += width_of(&note) + 3;
    }
    put_hints(frame, area, x, y, area.width, &keys_of(app), pal);
}

/// The status line over the last row of the screen, when there is one: the confirmation,
/// the input line or the last result.
pub(super) fn draw_status(frame: &mut Frame<'_>, area: Rect, app: &App, pal: Pal) {
    let line = status_text(app);
    if line.is_empty() {
        return;
    }
    let y = area.height.saturating_sub(1);
    fill(frame, area, y, pal.fg());
    put(frame, area, 0, y, &line, pal.fg());
}

/// The key hints from column `x` of row `y`, none going past `right`. The last hint is the
/// way out: it is kept, and the others give way to it.
pub(super) fn put_hints(
    frame: &mut Frame<'_>,
    area: Rect,
    mut x: u16,
    y: u16,
    right: u16,
    hints: &[(String, String)],
    pal: Pal,
) {
    let (quit, rest) = hints
        .split_last()
        .map_or((None, &[][..]), |(last, rest)| (Some(last), rest));
    // A hint is its key, a space and its word, and three spaces follow it.
    let hint_w = |key: &str, what: &str| width_of(key) + width_of(what) + 4;
    let reserved = quit.map_or(0, |(key, what)| hint_w(key, what) - 3);
    for (key, what) in rest {
        if x + hint_w(key, what) + reserved > right {
            continue;
        }
        put(frame, area, x, y, key, pal.fg());
        put(frame, area, x + width_of(key) + 1, y, what, pal.dim());
        x += hint_w(key, what);
    }
    if let Some((key, what)) = quit {
        put(frame, area, x, y, key, pal.fg());
        put(frame, area, x + width_of(key) + 1, y, what, pal.dim());
    }
}

/// The selector's list over the page: a line for each project, the one shown marked, the
/// one under the cursor highlighted, and the line that says where `projects.toml` goes.
fn draw_chooser(frame: &mut Frame<'_>, area: Rect, chooser: &Chooser, app: &App, pal: Pal) {
    let lines: Vec<(String, bool, bool)> = chooser
        .list
        .choices
        .iter()
        .enumerate()
        .map(|(at, choice)| {
            let shown = if choice.home {
                app.viewing.is_none()
            } else {
                app.viewing.as_ref() == Some(&choice.name)
            };
            let mark = if shown { "●" } else { " " };
            let text = match &choice.error {
                Some(error) => format!(
                    "{mark} {}  unreadable: {error}  {}",
                    choice.name,
                    choice.path.display()
                ),
                None => format!("{mark} {}  {}", choice.name, choice.path.display()),
            };
            (text, at == chooser.at, choice.error.is_some())
        })
        .collect();
    let notes: Vec<&str> = chooser.list.note.iter().map(String::as_str).collect();
    let inner = lines
        .iter()
        .map(|(text, _, _)| width_of(text))
        .chain(notes.iter().map(|note| width_of(note)))
        .chain([width_of("Projects")])
        .max()
        .unwrap_or(0);
    let width = inner.saturating_add(6).min(area.width);
    let height = u16::try_from(lines.len() + notes.len() + 4)
        .unwrap_or(u16::MAX)
        .min(area.height);
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 3,
        width,
        height,
    );
    frame.render_widget(Clear, rect);
    boxed(frame, rect, pal.accent(), None);
    let room = usize::from(width.saturating_sub(6));
    put(frame, rect, 3, 1, "Projects", pal.bold());
    let mut y = 2;
    for (text, on, broken) in &lines {
        if *on {
            let bar = " ".repeat(usize::from(width.saturating_sub(2)));
            put(frame, rect, 1, y, &bar, pal.sel());
        }
        let style = if *on {
            pal.sel()
        } else if *broken {
            pal.red()
        } else {
            pal.fg()
        };
        put(frame, rect, 3, y, &clip(text, room), style);
        y += 1;
    }
    for note in notes {
        put(frame, rect, 3, y, &clip(note, room), pal.dim());
        y += 1;
    }
}

fn draw_help(frame: &mut Frame<'_>, area: Rect, pal: Pal) {
    let lines = [
        "Minifactory view",
        "",
        "1-9       Home, Inbox, Initiatives, Missions, Sessions,",
        "          Drives, Notebooks, Decisions, Questions",
        "Tab       sidebar / content",
        "Up from the first page: the project selector (⏎ lists the projects)",
        "↑↓ j k    move          ←→  columns of a board",
        "⏎         open the ticket        Esc  close it",
        "Tab ⇧Tab  next / previous tab of a ticket",
        "t         board / list, on Missions and Sessions",
        "[ ] f     previous / next saved view, on the pages with tabs",
        "n e d     new view, edit it (a default is copied), delete it",
        "a v x u d h   the acts of the selected item, each asks first",
        "r         read now       q  quit",
    ];
    let width = lines
        .iter()
        .map(|line| width_of(line))
        .max()
        .unwrap_or(0)
        .saturating_add(6)
        .min(area.width);
    let height = u16::try_from(lines.len() + 4)
        .unwrap_or(13)
        .min(area.height);
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    boxed(frame, rect, pal.accent(), None);
    for (i, line) in lines.iter().enumerate() {
        let style = if i == 0 { pal.fg() } else { pal.dim() };
        put(
            frame,
            rect,
            3,
            u16::try_from(2 + i).unwrap_or(2),
            line,
            style,
        );
    }
}
