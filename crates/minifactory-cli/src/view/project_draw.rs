//! Draws the Project page (DEC-0098): the four sections of `project::Project` as text, each
//! item with a glyph for how it stands and the command that changes it under it.

use ratatui::Frame;
use ratatui::layout::Rect;

use super::app::App;
use super::draw::{Pal, clip, put, topbar};
use super::icons::Icon;
use super::project::{Item, Line, State};

/// The widest a label is given, so the values line up under one another.
const LABEL: u16 = 16;

pub(super) fn draw_project(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    topbar(frame, win, "Project", None, pal);
    let Some(project) = &app.snapshot.project else {
        put(frame, win, 2, 3, "Nothing here yet.", pal.dim());
        return;
    };
    let lines = project.lines();
    let room = usize::from(win.height.saturating_sub(3));
    app.project_room.set(room);
    // The cursor of the page is the first line shown, kept where the window stays full.
    let first = app.project_page.list.min(lines.len().saturating_sub(room));
    for (row, line) in lines.iter().skip(first).take(room).enumerate() {
        let y = u16::try_from(row).unwrap_or(u16::MAX).saturating_add(3);
        match line {
            Line::Blank => {}
            Line::Title(title) => put(frame, win, 2, y, title, pal.bold()),
            Line::Item(item) => draw_item(frame, win, y, item, pal),
            Line::Next(next) => {
                let text = clip(
                    &format!("→ {next}"),
                    usize::from(win.width.saturating_sub(2 + 2 + LABEL + 2)),
                );
                put(frame, win, 4 + LABEL + 2, y, &text, pal.dim());
            }
        }
    }
}

fn draw_item(frame: &mut Frame<'_>, win: Rect, y: u16, item: &Item, pal: Pal) {
    let (icon, style) = match item.state {
        State::Done => (Icon::Done, pal.green()),
        State::Missing => (Icon::Ready, pal.yellow()),
        State::Refused => (Icon::Fail, pal.red()),
        State::Plain => (Icon::Dot, pal.faint()),
    };
    put(frame, win, 2, y, pal.icon(icon), style);
    put(
        frame,
        win,
        4,
        y,
        &clip(&item.label, usize::from(LABEL)),
        pal.dim(),
    );
    let x = 4 + LABEL + 2;
    let room = usize::from(win.width.saturating_sub(x + 2));
    put(frame, win, x, y, &clip(&item.value, room), pal.fg());
}
