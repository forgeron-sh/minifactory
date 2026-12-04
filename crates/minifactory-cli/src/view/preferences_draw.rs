//! The Preferences page, at the bottom of the sidebar, drawn (DEC-0062, DEC-0074): the six themes with a swatch of their
//! ten steps, the two switches of the home page, and the icon set.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::app::{App, Focus};
use super::blocks::head;
use super::draw::{Pal, clip, put, topbar, width_of};
use super::icons::Icon;
use super::pages::Page;
use super::theme::Theme;

/// The rows of the page: one for each theme, then Motion, Forge background and Icons.
pub const ROWS: usize = 9;

/// The first row that is not a theme.
const MOTION: usize = 6;

/// The window row of each part of the page: wide, with a blank row between the parts, and
/// the compact one that the 20 rows of the smallest terminal need.
struct Rows {
    theme_head: u16,
    first_theme: u16,
    home_head: u16,
    first_switch: u16,
    display_head: u16,
    icons: u16,
}

const fn rows_of(height: u16) -> Rows {
    if height >= 23 {
        Rows {
            theme_head: 3,
            first_theme: 5,
            home_head: 12,
            first_switch: 14,
            display_head: 17,
            icons: 19,
        }
    } else {
        Rows {
            theme_head: 3,
            first_theme: 4,
            home_head: 10,
            first_switch: 11,
            display_head: 13,
            icons: 14,
        }
    }
}

/// The step `k` of `theme` in its own colours, whatever theme is current.
fn swatch(pal: Pal, theme: Theme, k: usize) -> Style {
    theme
        .step(pal.depth, k)
        .map_or_else(Style::new, |colour| Style::new().fg(colour))
}

pub(super) fn draw_preferences(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    topbar(frame, win, "Preferences", None, pal);
    let rows = rows_of(win.height);
    let selected = app.cursor_of(Page::Preferences).list;
    let focus = app.focus == Focus::Content;
    let look = app.look;
    head(
        frame,
        win,
        rows.theme_head,
        "Theme",
        "the colours of every page",
        pal,
    );
    head(
        frame,
        win,
        rows.home_head,
        "Home page",
        "what moves behind Home",
        pal,
    );
    head(
        frame,
        win,
        rows.display_head,
        "Display",
        "the glyphs the view draws with",
        pal,
    );
    // The width the swatch takes: ten steps of two cells.
    let swatch_x = win.width.saturating_sub(26);
    for (at, theme) in Theme::ALL.into_iter().enumerate() {
        let y = rows.first_theme + u16::try_from(at).unwrap_or(0);
        let on = focus && at == selected;
        let current = look.theme == theme;
        mark_row(frame, win, y, on, pal);
        let (dot, tone) = row_styles(on, current, pal);
        let mark = if current { Icon::Done } else { Icon::Ready };
        put(frame, win, 3, y, pal.icon(mark), dot);
        put(
            frame,
            win,
            6,
            y,
            theme.name(),
            if on { pal.sel() } else { pal.fg() }.add_modifier(Modifier::BOLD),
        );
        let room = usize::from(swatch_x.saturating_sub(18));
        if room >= 8 {
            put(
                frame,
                win,
                16,
                y,
                &clip(theme.words(), room),
                if on { pal.sel() } else { tone },
            );
        }
        for k in 0..10 {
            // Two cells of the step's own colour, in ASCII two `#`.
            put(
                frame,
                win,
                swatch_x + 2 * u16::try_from(k).unwrap_or(0),
                y,
                "██",
                swatch(pal, theme, k),
            );
        }
    }
    let switches = [
        (
            "Motion",
            "the forge and the shimmer on the name move",
            look.motion,
        ),
        (
            "Forge background",
            "the dithered forge behind the home page",
            look.backdrop,
        ),
    ];
    for (at, (label, hint, value)) in switches.into_iter().enumerate() {
        let y = rows.first_switch + u16::try_from(at).unwrap_or(0);
        let on = focus && selected == MOTION + at;
        mark_row(frame, win, y, on, pal);
        let (dot, tone) = row_styles(on, value, pal);
        let mark = if value { Icon::Review } else { Icon::Ready };
        put(frame, win, 3, y, pal.icon(mark), dot);
        put(
            frame,
            win,
            6,
            y,
            label,
            if on { pal.sel() } else { pal.fg() }.add_modifier(Modifier::BOLD),
        );
        let word = if value { "on" } else { "off" };
        let word_x = win.width.saturating_sub(2 + width_of(word));
        let room = usize::from(word_x.saturating_sub(28));
        if room >= 8 {
            put(
                frame,
                win,
                26,
                y,
                &clip(hint, room),
                if on { pal.sel() } else { tone },
            );
        }
        let word_style = if on {
            pal.sel()
        } else if value {
            pal.accent()
        } else {
            pal.faint()
        };
        put(frame, win, word_x, y, word, word_style);
    }
    let on = focus && selected == MOTION + 2;
    mark_row(frame, win, rows.icons, on, pal);
    let dim = if on { pal.sel() } else { pal.dim() };
    put(frame, win, 3, rows.icons, pal.icon(Icon::Review), dim);
    put(
        frame,
        win,
        6,
        rows.icons,
        "Icons",
        if on { pal.sel() } else { pal.fg() }.add_modifier(Modifier::BOLD),
    );
    let name = look.icons.label();
    let name_x = win.width.saturating_sub(2 + width_of(name));
    let hint_room = usize::from(name_x.saturating_sub(28));
    if hint_room >= 8 {
        put(
            frame,
            win,
            26,
            rows.icons,
            &clip("Nerd Font needs a patched font", hint_room),
            dim,
        );
    }
    put(
        frame,
        win,
        name_x,
        rows.icons,
        name,
        if on { pal.sel() } else { pal.accent() },
    );
    put(
        frame,
        win,
        2,
        win.height.saturating_sub(1),
        "⏎ apply   themes recolour the accent, the pills, the dither and the name",
        pal.faint(),
    );
}

/// The grey bar of the selected row.
fn mark_row(frame: &mut Frame<'_>, win: Rect, y: u16, on: bool, pal: Pal) {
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
}

/// The style of a row's mark, and of its words.
fn row_styles(on: bool, lit: bool, pal: Pal) -> (Style, Style) {
    let mark = if on {
        pal.sel()
    } else if lit {
        pal.accent()
    } else {
        pal.dim()
    };
    (mark, pal.dim())
}
