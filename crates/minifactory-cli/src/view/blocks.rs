//! The drawing parts DEC-0081 gives every page: a titled block, a row of figures without
//! frames, solid chart cells, and a framed file. The pages built later draw with these, so
//! they look alike.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::draw::{Pal, Tone, clip, put, width_of};
use super::icons::Icon;

/// A block's title in capitals and, in grey after it, what the block shows. The block's
/// content starts two rows below; two blank rows keep blocks apart.
pub(super) fn head(frame: &mut Frame<'_>, win: Rect, y: u16, title: &str, what: &str, pal: Pal) {
    let title = title.to_uppercase();
    put(
        frame,
        win,
        2,
        y,
        &title,
        pal.fg().add_modifier(Modifier::BOLD),
    );
    let x = 4 + width_of(&title);
    let room = usize::from(win.width.saturating_sub(x + 2));
    put(frame, win, x, y, &clip(what, room), pal.faint());
}

/// A key figure: its label, its value in bold in its own colour, and its trend.
pub(super) struct Figure {
    pub label: String,
    pub value: String,
    pub tone: Tone,
    pub trend: String,
}

/// Figures side by side from row `y`, each a column of three rows, with no frame around
/// any of them.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Cost and Production draw with it")
)]
pub(super) fn figures(frame: &mut Frame<'_>, win: Rect, y: u16, all: &[Figure], pal: Pal) {
    let n = u16::try_from(all.len()).unwrap_or(1).max(1);
    let width = win.width.saturating_sub(4) / n;
    let room = usize::from(width.saturating_sub(4));
    for (at, figure) in all.iter().enumerate() {
        let x = 2 + u16::try_from(at).unwrap_or(0) * width;
        put(frame, win, x, y, &clip(&figure.label, room), pal.dim());
        put(
            frame,
            win,
            x,
            y + 1,
            &clip(&figure.value, room),
            pal.tone(figure.tone).add_modifier(Modifier::BOLD),
        );
        put(
            frame,
            win,
            x,
            y + 2,
            &clip(&figure.trend, room),
            pal.faint(),
        );
    }
}

/// `width` filled cells of a chart from `x`: spaces on the colour of `tone`, as block
/// glyphs show seams in many terminals.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Health and Production draw with it")
)]
pub(super) fn solid(
    frame: &mut Frame<'_>,
    win: Rect,
    x: u16,
    y: u16,
    width: u16,
    tone: Tone,
    pal: Pal,
) {
    let colour = pal.tone(tone).fg;
    let style = colour.map_or_else(
        || Style::new().add_modifier(Modifier::REVERSED),
        |colour| Style::new().bg(colour),
    );
    put(frame, win, x, y, &" ".repeat(usize::from(width)), style);
}

/// One frame around content that reads as a file: what it is in the top border, its length
/// or when it was saved in the bottom border, and a divider at column `divider` that joins
/// the frame at both ends. Returns the inside of the frame.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "a run's logs and a drive draw with it")
)]
pub(super) fn framed(
    frame: &mut Frame<'_>,
    rect: Rect,
    top: &str,
    bottom: &str,
    divider: Option<u16>,
    pal: Pal,
) -> Rect {
    let style = pal.faint();
    let inner = usize::from(rect.width.saturating_sub(2));
    let line = pal.icon(Icon::H);
    let mut top_row: Vec<&str> = vec![line; inner];
    let mut bottom_row: Vec<&str> = vec![line; inner];
    if let Some(at) = divider
        .map(usize::from)
        .filter(|at| *at > 0 && *at <= inner)
        && let (Some(t), Some(b)) = (top_row.get_mut(at - 1), bottom_row.get_mut(at - 1))
    {
        *t = pal.icon(Icon::Tt);
        *b = pal.icon(Icon::Bt);
    }
    let bottom_y = rect.height.saturating_sub(1);
    put(
        frame,
        rect,
        0,
        0,
        &format!(
            "{}{}{}",
            pal.icon(Icon::Tl),
            top_row.concat(),
            pal.icon(Icon::Tr)
        ),
        style,
    );
    put(
        frame,
        rect,
        0,
        bottom_y,
        &format!(
            "{}{}{}",
            pal.icon(Icon::Bl),
            bottom_row.concat(),
            pal.icon(Icon::Br)
        ),
        style,
    );
    for y in 1..bottom_y {
        put(frame, rect, 0, y, pal.icon(Icon::V), style);
        put(
            frame,
            rect,
            rect.width.saturating_sub(1),
            y,
            pal.icon(Icon::V),
            style,
        );
        if let Some(at) = divider.filter(|at| *at > 0 && usize::from(*at) <= inner) {
            put(frame, rect, at, y, pal.icon(Icon::V), style);
        }
    }
    let room = inner.saturating_sub(4);
    if !top.is_empty() {
        put(
            frame,
            rect,
            2,
            0,
            &format!(" {} ", clip(top, room)),
            pal.dim(),
        );
    }
    if !bottom.is_empty() {
        put(
            frame,
            rect,
            2,
            bottom_y,
            &format!(" {} ", clip(bottom, room)),
            pal.faint(),
        );
    }
    Rect::new(
        rect.x + 1,
        rect.y + 1,
        rect.width.saturating_sub(2),
        rect.height.saturating_sub(2),
    )
}
