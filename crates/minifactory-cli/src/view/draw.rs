//! Draws the screen with ratatui: a header, the four sections, a footer.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};

use super::app::{App, Ask, Mode, Typing};
use super::model::{Section, items, split_log};
use crate::time::utc;

const DETAIL_KEYS: &str = "up/down scroll  Esc back  r read now  q quit";
const KEYS: &str = "up/down move  Tab section  Enter detail  Esc back  r read now  q quit";

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    draw_with(frame, app, crate::form::reader().colour);
}

/// Draws the screen, with colour for the states when `colour` is on.
pub fn draw_with(frame: &mut Frame<'_>, app: &App, _colour: bool) {
    let [header, body, status, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let snapshot = &app.snapshot;
    frame.render_widget(
        Paragraph::new(format!(
            "minifactory view  {}  base {}  read {}",
            snapshot.repo,
            snapshot.base,
            utc(snapshot.read_at)
        ))
        .style(Style::new().add_modifier(Modifier::BOLD)),
        header,
    );
    match &app.detail {
        Some(_) => draw_detail(frame, app, body),
        None => draw_sections(frame, app, body),
    }
    frame.render_widget(Paragraph::new(status_text(app)), status);
    let keys = footer_text(app);
    frame.render_widget(Paragraph::new(keys), footer);
}

/// The footer: the keys of the selected item first, then what is worth knowing at any
/// width, then the keys of the screen.
fn footer_text(app: &App) -> String {
    let mut parts: Vec<String> = app
        .keys()
        .into_iter()
        .map(|(key, what)| format!("{key} {what}"))
        .collect();
    if app.read_only {
        parts.push("read-only".to_owned());
    }
    let strays = app.snapshot.strays.len();
    if strays > 0 {
        let s = if strays == 1 { "" } else { "s" };
        parts.push(format!("{strays} stray{s} (minifactory status)"));
    }
    parts.push(
        if app.detail.is_some() {
            DETAIL_KEYS
        } else {
            KEYS
        }
        .to_owned(),
    );
    parts.join("  ")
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

fn draw_sections(frame: &mut Frame<'_>, app: &App, body: Rect) {
    let areas = Layout::vertical(Section::ALL.map(|_| Constraint::Fill(1))).split(body);
    for (section, area) in Section::ALL.into_iter().zip(areas.iter()) {
        let rows = items(&app.snapshot, section, app.now());
        let title = format!("{} ({})", section.title(), rows.len());
        let selected =
            (app.selection.section == section && !rows.is_empty()).then_some(app.selection.row);
        let list = List::new(rows.iter().map(|item| ListItem::new(item.text.as_str())))
            .block(Block::new().borders(Borders::TOP).title(title))
            .highlight_symbol("> ")
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        let mut state = ListState::default().with_selected(selected);
        frame.render_stateful_widget(list, *area, &mut state);
    }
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
