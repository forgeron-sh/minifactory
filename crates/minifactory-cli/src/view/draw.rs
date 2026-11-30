//! Draws the screen with ratatui in the Forgeron look of DEC-0041: a top line, a left panel
//! of sections, a right panel about the selected item, a status line and the key hints.
//! Monochrome, with colour only for a state and only when `colour` is on; the selection is
//! reverse video, which needs no colour.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};

use super::app::{App, Ask, Mode, Typing};
use super::model::{Item, Panel, Section, items, split_log};
use crate::ui::{self, Tone};

const DETAIL_KEYS: [(&str, &str); 4] = [
    ("↑↓", "scroll"),
    ("Esc", "back"),
    ("r", "read now"),
    ("q", "quit"),
];
const KEYS: [(&str, &str); 6] = [
    ("↑↓", "move"),
    ("Tab", "section"),
    ("⏎", "open"),
    ("Esc", "back"),
    ("r", "read now"),
    ("q", "quit"),
];

/// The style of a tone: none without colour, which leaves the glyph and the word.
fn tone_style(colour: bool, tone: Tone) -> Style {
    if !colour {
        return Style::new();
    }
    match tone {
        Tone::Success => Style::new().fg(Color::Green),
        Tone::Warning => Style::new().fg(Color::Yellow),
        Tone::Danger => Style::new().fg(Color::Red),
        Tone::Dim => Style::new().add_modifier(Modifier::DIM),
    }
}

fn dim(colour: bool) -> Style {
    tone_style(colour, Tone::Dim)
}

/// The glyph of a state, in the tone of its state.
fn mark_span(colour: bool, state: &str) -> Span<'static> {
    let (glyph, tone) = ui::mark(state);
    Span::styled(
        glyph,
        tone.map_or_else(Style::new, |tone| tone_style(colour, tone)),
    )
}

/// `text` on exactly `width` columns: cut with `…` when it is longer, else padded.
fn fit(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count > width {
        let kept: String = text.chars().take(width.saturating_sub(1)).collect();
        format!("{kept}…").chars().take(width).collect::<String>()
    } else {
        format!("{text}{}", " ".repeat(width - count))
    }
}

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    draw_with(frame, app, crate::form::reader().colour);
}

/// Draws the screen, with colour for the states when `colour` is on.
pub fn draw_with(frame: &mut Frame<'_>, app: &App, colour: bool) {
    let [top, body, status, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    draw_top(frame, app, top, colour);
    match &app.detail {
        Some(_) => draw_detail(frame, app, body),
        None => draw_panels(frame, app, body, colour),
    }
    frame.render_widget(Paragraph::new(status_text(app)), status);
    frame.render_widget(Paragraph::new(footer_line(app, colour)), footer);
}

/// The top line: the project and its branch on the left, the counts on the right.
fn draw_top(frame: &mut Frame<'_>, app: &App, area: Rect, colour: bool) {
    let snapshot = &app.snapshot;
    let count = |section| items(snapshot, section, app.now()).len();
    let cells = [
        (ui::mark("running"), count(Section::Running), "running"),
        (("◆", None), count(Section::Waiting), "need you"),
        (ui::mark("ready"), count(Section::Queued), "queued"),
        (ui::mark("done"), count(Section::Done), "done"),
    ];
    let mut spans = Vec::new();
    let mut width = 0;
    for ((glyph, tone), n, word) in cells {
        let text = format!("{glyph} {n} {word}");
        if !spans.is_empty() {
            spans.push(Span::raw("  "));
            width += 2;
        }
        width += text.chars().count();
        spans.push(Span::styled(
            text,
            tone.map_or_else(Style::new, |tone| tone_style(colour, tone)),
        ));
    }
    let [left, right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(u16::try_from(width).unwrap_or(u16::MAX)),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(format!("{} · {}", snapshot.repo, snapshot.base))
            .style(Style::new().add_modifier(Modifier::BOLD)),
        left,
    );
    frame.render_widget(Paragraph::new(Line::from(spans)), right);
}

/// The key hints: each key in normal text and its word secondary. The keys of the
/// selected item first, then what is worth knowing at any width, then the keys of the
/// screen.
fn footer_line(app: &App, colour: bool) -> Line<'static> {
    let mut hints: Vec<(String, String)> = app
        .keys()
        .into_iter()
        .map(|(key, what)| (key.to_string(), what.to_owned()))
        .collect();
    let screen: &[(&str, &str)] = if app.detail.is_some() {
        &DETAIL_KEYS
    } else {
        &KEYS
    };
    let mut notes = Vec::new();
    if app.read_only {
        notes.push("read-only".to_owned());
    }
    let strays = app.snapshot.strays.len();
    if strays > 0 {
        let s = if strays == 1 { "" } else { "s" };
        notes.push(format!("{strays} stray{s} (minifactory status)"));
    }
    let mut spans: Vec<Span<'static>> = Vec::new();
    hints.extend(
        screen
            .iter()
            .map(|(key, what)| ((*key).to_owned(), (*what).to_owned())),
    );
    let mut first = true;
    for note in notes {
        if !first {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(note, dim(colour)));
        first = false;
    }
    for (key, what) in hints {
        if !first {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::raw(key));
        spans.push(Span::styled(format!(" {what}"), dim(colour)));
        first = false;
    }
    Line::from(spans)
}

/// A text on one line, whatever it holds.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The line above the footer: the input line, the confirmation, or the last result.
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

fn panel_block(colour: bool) -> Block<'static> {
    Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(dim(colour))
}

fn draw_panels(frame: &mut Frame<'_>, app: &App, body: Rect, colour: bool) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Fill(1)]).areas(body);
    let block = panel_block(colour);
    let inner = block.inner(left);
    frame.render_widget(block, left);
    let (lines, selected) = left_lines(app, usize::from(inner.width), colour);
    let height = usize::from(inner.height);
    let offset = selected.map_or(0, |at| (at + 1).saturating_sub(height));
    frame.render_widget(
        Paragraph::new(lines).scroll((u16::try_from(offset).unwrap_or(0), 0)),
        inner,
    );
    let block = panel_block(colour);
    let inner = block.inner(right);
    frame.render_widget(block, right);
    if let Some(panel) = &app.panel {
        draw_panel(frame, panel, inner, colour);
    }
}

/// The lines of the left panel, and the one of the selected row.
fn left_lines(app: &App, width: usize, colour: bool) -> (Vec<Line<'static>>, Option<usize>) {
    let sections: Vec<(Section, Vec<Item>)> = Section::ALL
        .into_iter()
        .map(|section| (section, items(&app.snapshot, section, app.now())))
        .collect();
    let id_width = sections
        .iter()
        .flat_map(|(_, rows)| rows)
        .map(|item| item.label.chars().count())
        .max()
        .unwrap_or(0)
        .max(8);
    let right_width = sections
        .iter()
        .flat_map(|(_, rows)| rows)
        .map(|item| item.right.chars().count())
        .max()
        .unwrap_or(0)
        .min(width / 3);
    let mut lines = Vec::new();
    let mut at = None;
    for (section, rows) in &sections {
        lines.push(Line::from(Span::styled(
            format!("{} · {}", section.title(), rows.len()),
            dim(colour),
        )));
        for (index, item) in rows.iter().enumerate() {
            let selected = app.selection.section == *section && app.selection.row == index;
            if selected {
                at = Some(lines.len());
            }
            lines.push(row_line(
                item,
                *section,
                selected,
                (width, id_width, right_width),
                colour,
            ));
        }
    }
    (lines, at)
}

/// One row: a mark, the identifier, the title and the right column.
fn row_line(
    item: &Item,
    section: Section,
    selected: bool,
    (width, id_width, right_width): (usize, usize, usize),
    colour: bool,
) -> Line<'static> {
    let mark = match section {
        Section::Waiting => Span::styled("◆", Style::new().add_modifier(Modifier::REVERSED)),
        Section::Running | Section::Queued | Section::Done => mark_span(colour, item.state),
    };
    let fixed = 2 + id_width + 1;
    let right_room = if right_width > 0 { right_width + 1 } else { 0 };
    let title_width = width.saturating_sub(fixed + right_room);
    let mut spans = vec![
        mark,
        Span::raw(" "),
        Span::raw(fit(&item.label, id_width)),
        Span::raw(" "),
        Span::raw(fit(&item.title, title_width)),
    ];
    if right_room > 0 && title_width > 0 {
        let right = fit(&item.right, right_width);
        spans.push(Span::raw(" "));
        spans.push(Span::styled(
            format!("{right:>right_width$}")
                .chars()
                .take(right_width)
                .collect::<String>(),
            dim(colour),
        ));
    }
    if selected {
        // Plain reverse video: colours would turn into backgrounds.
        let spans: Vec<Span<'static>> = spans
            .into_iter()
            .map(|span| Span::raw(span.content.into_owned()))
            .collect();
        return Line::from(spans).style(Style::new().add_modifier(Modifier::REVERSED));
    }
    Line::from(spans)
}

/// The right panel: the item, its milestones and sessions, and the end of its log.
fn draw_panel(frame: &mut Frame<'_>, panel: &Panel, area: Rect, colour: bool) {
    let width = usize::from(area.width);
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(Span::styled(
        fit(&format!("{}  {}", panel.id, panel.title), width)
            .trim_end()
            .to_owned(),
        Style::new().add_modifier(Modifier::BOLD),
    )));
    let mut state = vec![
        mark_span(colour, panel.state),
        Span::styled(
            format!(" {}", panel.state),
            ui::mark(panel.state)
                .1
                .map_or_else(Style::new, |tone| tone_style(colour, tone)),
        ),
    ];
    for fact in &panel.facts {
        state.push(Span::raw(format!(" · {fact}")));
    }
    lines.push(Line::from(state));
    if let Some(command) = &panel.command {
        lines.push(Line::from(Span::styled(
            format!("→ {command}"),
            dim(colour),
        )));
    }
    if !panel.milestones.is_empty() {
        let done = panel
            .milestones
            .iter()
            .filter(|milestone| milestone.state == "done")
            .count();
        lines.push(Line::default());
        lines.push(Line::from(Span::styled(
            format!("MILESTONES {done}/{}", panel.milestones.len()),
            dim(colour),
        )));
        for milestone in &panel.milestones {
            lines.push(Line::from(vec![
                mark_span(colour, milestone.state),
                Span::raw(format!(" {} {}", milestone.id, milestone.title)),
            ]));
        }
    }
    if !panel.sessions.is_empty() {
        lines.push(Line::default());
        lines.push(Line::from(Span::styled("SESSIONS", dim(colour))));
        for session in &panel.sessions {
            lines.push(Line::from(vec![
                mark_span(colour, session.state),
                Span::raw(format!(
                    " {} {:<9} {:<11} {}",
                    session.id, session.role, session.how, session.span
                )),
            ]));
        }
    }
    let height = usize::from(area.height);
    lines.truncate(height);
    let used = lines.len();
    let live = panel.live.as_ref().filter(|live| !live.lines.is_empty());
    frame.render_widget(Paragraph::new(lines), area);
    let Some(live) = live else {
        return;
    };
    // The heading, then the box: it needs its two borders and one line.
    let room = height.saturating_sub(used + 1);
    if room < 3 {
        return;
    }
    let rows = room.min(live.lines.len() + 2);
    let top = area.y + u16::try_from(used + 1).unwrap_or(0);
    let heading = Rect::new(area.x, top.saturating_sub(1), area.width, 1);
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("LIVE · {} {}", live.session, live.role.to_uppercase()),
            dim(colour),
        )),
        heading,
    );
    let panel_area = Rect::new(area.x, top, area.width, u16::try_from(rows).unwrap_or(0));
    let block = panel_block(colour);
    let inner = block.inner(panel_area);
    frame.render_widget(block, panel_area);
    // One row per line, cut to the panel's width, the newest last.
    let fits = usize::from(inner.height);
    let first = live.lines.len().saturating_sub(fits);
    let shown: Vec<Line<'static>> = live
        .lines
        .iter()
        .skip(first)
        .map(|line| {
            Line::raw(
                line.chars()
                    .take(usize::from(inner.width))
                    .collect::<String>(),
            )
        })
        .collect();
    frame.render_widget(Paragraph::new(shown), inner);
}

fn draw_detail(frame: &mut Frame<'_>, app: &App, body: Rect) {
    let Some(open) = &app.detail else {
        return;
    };
    let (shown, log) = split_log(&open.text);
    let mut text = shown.to_owned();
    let commands = app.commands();
    if !commands.is_empty() {
        if app.read_only {
            text.push_str("\nTo act, from your terminal (the view only reads):\n");
            for (_, command) in commands {
                text.push_str(&format!("  {command}\n"));
            }
        } else {
            text.push_str("\nKeys, each asks you to confirm first:\n");
            for (key, command) in commands {
                text.push_str(&format!("  {key}  {command}\n"));
            }
        }
    }
    let outside = app.outside();
    if !outside.is_empty() {
        text.push_str("\nFrom your terminal, outside the view:\n");
        for command in outside {
            text.push_str(&format!("  {command}\n"));
        }
    }
    // The log goes last, as many of its newest lines as the screen has room for.
    if let Some((title, lines)) = log {
        let used = text.lines().count();
        let room = usize::from(body.height).saturating_sub(used + 3);
        let first = lines.len().saturating_sub(room);
        if let Some(kept) = lines.get(first..).filter(|kept| !kept.is_empty()) {
            text.push_str(&format!("\n{title}\n"));
            for line in kept {
                text.push_str(&format!("{line}\n"));
            }
        }
    }
    frame.render_widget(
        Paragraph::new(text)
            .block(Block::new().borders(Borders::TOP).title(open.id.as_str()))
            .wrap(Wrap { trim: false })
            .scroll((open.scroll, 0)),
        body,
    );
}
