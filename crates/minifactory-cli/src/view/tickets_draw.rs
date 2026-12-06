//! The Tickets pages drawn (DEC-0081, DEC-0084): a board of six columns or a list, for
//! Tickets and for the page of each type.

use minifactory_model::TicketStatus;
use ratatui::Frame;
use ratatui::layout::Rect;

use super::app::App;
use super::draw::{BoardColumn, CardView, ListRow, Pal, Tone, draw_board, draw_list, topbar};
use super::icons::Icon;
use super::pages::Layout;

use super::tickets::{TicketColumn, TicketRow, status_glyph};

const fn status_tone(status: TicketStatus) -> Tone {
    match status {
        TicketStatus::Triage => Tone::Accent,
        TicketStatus::Backlog => Tone::Dim,
        TicketStatus::Shaping => Tone::Violet,
        TicketStatus::Planned => Tone::Dim,
        TicketStatus::InProgress => Tone::Yellow,
        TicketStatus::Done => Tone::Green,
        TicketStatus::WontDo => Tone::Faint,
    }
}

/// Urgent and high stand out, as in the prototype.
const fn priority_tone(priority: &str) -> Tone {
    match priority.as_bytes() {
        b"urgent" => Tone::Red,
        b"high" => Tone::Orange,
        _ => Tone::Dim,
    }
}

fn card(row: &TicketRow) -> CardView {
    CardView {
        id: row.id.clone(),
        corner: row.priority.to_owned(),
        corner_tone: priority_tone(row.priority),
        glyph: status_glyph(row.status).into(),
        glyph_tone: status_tone(row.status),
        title: row.title.clone(),
        line: row.ticket_type.as_str().to_owned(),
        line_tone: Tone::Dim,
        foot: row
            .followed
            .as_ref()
            .map_or_else(String::new, |mission| format!("by {mission}")),
    }
}

fn list_row(row: &TicketRow) -> ListRow {
    ListRow {
        glyph: status_glyph(row.status).into(),
        glyph_tone: status_tone(row.status),
        id: row.id.clone(),
        title: row.title.clone(),
        pills: vec![
            (
                Icon::Dot.into(),
                status_tone(row.status),
                row.status.as_str().to_owned(),
            ),
            (
                Icon::Dot.into(),
                Tone::Dim,
                row.ticket_type.as_str().to_owned(),
            ),
            (
                Icon::Dot.into(),
                priority_tone(row.priority),
                row.priority.to_owned(),
            ),
        ],
        age: row.followed.clone().unwrap_or_default(),
    }
}

/// The page of `app.page`, a Tickets page.
pub(super) fn draw_tickets(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    let page = app.page;
    let layout = app.tickets_layout_shown(page);
    topbar(frame, win, page.title(), Some(layout), pal);
    let columns = app.tickets_shown(page);
    match layout {
        Layout::Board => {
            let cols: Vec<BoardColumn> = TicketColumn::ALL
                .iter()
                .zip(&columns)
                .map(|(column, rows)| BoardColumn {
                    glyph: column.glyph().into(),
                    title: column.title(),
                    cards: rows.iter().map(card).collect(),
                })
                .collect();
            draw_board(frame, win, app, &cols, pal);
        }
        Layout::List => {
            let rows: Vec<ListRow> = columns.iter().flatten().map(list_row).collect();
            draw_list(frame, win, app, &rows, pal);
        }
    }
}
