//! The tabs of the saved views and the view editor, drawn (DEC-0061).

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::app::App;
use super::draw::{Pal, boxed, put, width_of};
use super::editor::Editor;
use super::icons::Icon;
use super::views::ViewPage;

/// The row of the tabs, in the window under the title bar and its blank row.
pub(super) const TABS_ROW: u16 = 3;

/// The style of a tab: the current one highlighted, the human's in the accent colour.
fn tab_style(pal: Pal, current: bool, own: bool) -> Style {
    match (current, own) {
        (true, true) if pal.colour() => pal.sel().patch(pal.accent()).add_modifier(Modifier::BOLD),
        (true, _) => pal.sel().add_modifier(Modifier::BOLD),
        (false, true) => pal.accent(),
        (false, false) => pal.dim(),
    }
}

/// The tabs of `page` under its title bar, each with its count, and on the right the keys
/// that change them. The strip scrolls so the current tab is always in sight.
pub(super) fn draw_tabs(frame: &mut Frame<'_>, win: Rect, app: &App, page: ViewPage, pal: Pal) {
    let views = app.views_of(page);
    let current = app.current_index(page);
    let hint = "Tab view   n new   e edit   d delete";
    let hint_x = win.width.saturating_sub(2 + width_of(hint));
    let labels: Vec<String> = views
        .iter()
        .map(|view| format!(" {} {} ", view.name, app.view_count(page, view)))
        .collect();
    let room = hint_x.saturating_sub(4);
    // The first tab drawn: the lowest from which the current one still fits.
    let mut first = 0;
    while first < current
        && labels
            .iter()
            .take(current + 1)
            .skip(first)
            .map(|label| width_of(label) + 1)
            .sum::<u16>()
            > room
    {
        first += 1;
    }
    let mut x = 2;
    if first > 0 {
        put(frame, win, x, TABS_ROW, "…", pal.faint());
        x += 2;
    }
    for (index, (label, view)) in labels.iter().zip(&views).enumerate().skip(first) {
        let width = width_of(label);
        if x + width + 2 > hint_x {
            put(frame, win, x, TABS_ROW, "…", pal.faint());
            break;
        }
        put(
            frame,
            win,
            x,
            TABS_ROW,
            label,
            tab_style(pal, index == current, view.own),
        );
        x += width + 1;
    }
    put(frame, win, hint_x, TABS_ROW, hint, pal.faint());
}

/// The text of a field's header: its key, in capitals, with spaces for underscores.
fn header(key: &str) -> String {
    key.replace('_', " ").to_uppercase()
}

/// One line of the card under the name: a field's header, or one of its values.
enum Line {
    Header(&'static str),
    Value(usize),
}

/// The editor card, in the middle of the screen over the page.
pub(super) fn draw_editor(frame: &mut Frame<'_>, area: Rect, editor: &Editor, pal: Pal) {
    let values = editor.values();
    let mut lines = Vec::new();
    let mut index = 0;
    for (field, listed) in editor.page.fields() {
        lines.push(Line::Header(field.key()));
        for _ in *listed {
            lines.push(Line::Value(index));
            index += 1;
        }
    }
    let width = 56.min(area.width.saturating_sub(4)).max(20);
    let wanted = u16::try_from(lines.len() + 7).unwrap_or(u16::MAX);
    let height = wanted.min(area.height.saturating_sub(2)).max(8);
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    let title = format!(
        "{} · {}",
        if editor.editing.is_some() {
            "Edit view"
        } else {
            "New view"
        },
        editor.page.key()
    );
    boxed(frame, rect, pal, pal.accent(), Some(&title));
    let on_name = editor.at == 0;
    put(frame, rect, 3, 2, "Name", pal.dim());
    let inner = usize::from(width.saturating_sub(15));
    let shown: String = editor.name.chars().take(inner.saturating_sub(1)).collect();
    let cursor = if on_name { pal.icon(Icon::Caret) } else { "" };
    put(
        frame,
        rect,
        10,
        2,
        &format!("[{:<inner$}]", format!("{shown}{cursor}")),
        if on_name { pal.accent() } else { pal.faint() },
    );
    // The lines under the name scroll so the one under the cursor stays in sight.
    let room = usize::from(height.saturating_sub(6)).max(1);
    let cursor_line = lines
        .iter()
        .position(|line| matches!(line, Line::Value(at) if editor.at.checked_sub(1) == Some(*at)))
        .unwrap_or(0);
    let first = if on_name {
        0
    } else {
        (cursor_line + 1).saturating_sub(room)
    };
    for (row, line) in lines.iter().skip(first).take(room).enumerate() {
        let y = 4 + u16::try_from(row).unwrap_or(0);
        match line {
            Line::Header(key) => put(frame, rect, 3, y, &header(key), pal.faint()),
            Line::Value(at) => {
                let Some((field, value)) = values.get(*at) else {
                    continue;
                };
                let on = editor.at == at + 1;
                let ticked = editor.ticked.contains(&(*field, *value));
                if on {
                    put(
                        frame,
                        rect,
                        2,
                        y,
                        &" ".repeat(usize::from(width.saturating_sub(4))),
                        pal.sel(),
                    );
                }
                let mark = if ticked { "[x]" } else { "[ ]" };
                let mark_style = match (on, ticked) {
                    (true, _) => pal.sel(),
                    (false, true) => pal.accent(),
                    (false, false) => pal.dim(),
                };
                put(frame, rect, 4, y, mark, mark_style);
                put(
                    frame,
                    rect,
                    8,
                    y,
                    value,
                    if on { pal.sel() } else { pal.fg() },
                );
            }
        }
    }
    let last = height.saturating_sub(2);
    match &editor.error {
        Some(error) => put(
            frame,
            rect,
            3,
            last,
            &super::draw::clip(error, usize::from(width.saturating_sub(6))),
            pal.red(),
        ),
        None => put(
            frame,
            rect,
            3,
            last,
            "↑↓ move  space tick  ⏎ save  esc cancel",
            pal.faint(),
        ),
    }
}

/// Whether `page` shows the tabs, and so starts its rows two lines lower.
pub(super) fn has_tabs(page: super::pages::Page) -> bool {
    ViewPage::of(page).is_some() || page == super::pages::Page::Product
}

/// The sections of the Product page under its title bar, each with its count, the one open
/// highlighted.
pub(super) fn draw_product_tabs(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    let mut x = 2;
    for (index, name) in super::ledger::PRODUCT_TABS.iter().enumerate() {
        let label = match super::ledger::product_count(&app.snapshot, index) {
            Some(count) => format!(" {name} {count} "),
            None => format!(" {name} "),
        };
        let width = width_of(&label);
        put(
            frame,
            win,
            x,
            TABS_ROW,
            &label,
            tab_style(pal, index == app.product_tab, false),
        );
        x += width + 1;
    }
    let hint = "Tab section";
    let hint_x = win.width.saturating_sub(2 + width_of(hint));
    put(frame, win, hint_x, TABS_ROW, hint, pal.faint());
}
