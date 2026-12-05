//! The Settings page drawn (DEC-0074, DEC-0081): three titled blocks, the selected row
//! on a grey bar, and the value of each row on the right.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::app::{App, Focus};
use super::blocks::head;
use super::draw::{Pal, clip, put, topbar, width_of};
use super::factory::{Block, Enter};
use super::pages::Page;

/// The window row the first block starts at, under the top bar.
const TOP: u16 = 3;

pub(super) fn draw_settings(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    topbar(frame, win, "Settings", None, pal);
    let rows = app.factory_rows();
    if rows.is_empty() {
        put(frame, win, 2, TOP, "Settings could not be read.", pal.dim());
        return;
    }
    let selected = app.cursor_of(Page::Settings).list;
    let focus = app.focus == Focus::Content;
    // One display line for each row, and two for the head of a block (a blank row, then
    // its title), so the page scrolls by lines and keeps the selection in view.
    let mut lines: Vec<(Option<Block>, Option<usize>)> = Vec::new();
    let mut block = None;
    for (at, row) in rows.iter().enumerate() {
        if block != Some(row.block) {
            block = Some(row.block);
            if at != 0 {
                lines.push((None, None));
            }
            lines.push((Some(row.block), None));
        }
        lines.push((None, Some(at)));
    }
    let room = usize::from(win.height.saturating_sub(TOP + 1));
    let line_of = lines
        .iter()
        .position(|(_, row)| *row == Some(selected))
        .unwrap_or(0);
    let first = (line_of + 1).saturating_sub(room);
    for (i, (title, at)) in lines.iter().skip(first).take(room).enumerate() {
        let y = TOP + u16::try_from(i).unwrap_or(0);
        if let Some(block) = title {
            head(frame, win, y, block.title(), block.hint(), pal);
        }
        let Some(row) = at.and_then(|at| rows.get(at)) else {
            continue;
        };
        let on = focus && *at == Some(selected);
        if on {
            put(
                frame,
                win,
                1,
                y,
                &" ".repeat(usize::from(win.width.saturating_sub(2))),
                pal.sel(),
            );
        }
        let label = if on { pal.sel() } else { pal.fg() }.add_modifier(Modifier::BOLD);
        put(frame, win, 4, y, &row.label, label);
        let value_x = win.width.saturating_sub(2 + width_of(&row.value));
        let value_style = if on {
            pal.sel()
        } else if matches!(row.enter, Enter::Set(_)) {
            pal.accent()
        } else {
            pal.dim()
        };
        let room = usize::from(win.width.saturating_sub(2 + 4));
        put(
            frame,
            win,
            value_x.max(26),
            y,
            &clip(&row.value, room.saturating_sub(22)),
            value_style,
        );
    }
    put(
        frame,
        win,
        2,
        win.height.saturating_sub(1),
        "⏎ gate: next policy   role: next model   fixed gates stay human",
        pal.faint(),
    );
}
