//! Draws the screen with ratatui: a header, the four sections, a footer.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};

use super::app::App;
use super::model::{Section, items};
use crate::time::utc;

const KEYS: &str = "up/down move  Tab section  Enter detail  Esc back  r read now  q quit";

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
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
    let keys = if app.detail.is_some() {
        "up/down scroll  Esc back  r read now  q quit"
    } else {
        KEYS
    };
    frame.render_widget(Paragraph::new(keys), footer);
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
    let mut text = open.text.clone();
    let acts = app.acts();
    if !acts.is_empty() {
        text.push_str("\nTo act, from your terminal (the view only reads):\n");
        for act in acts {
            text.push_str(&format!("  {act}\n"));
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
