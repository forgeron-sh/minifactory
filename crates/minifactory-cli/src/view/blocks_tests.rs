//! MIS-0123: the drawing parts of DEC-0081 that every page shares, drawn alone on ratatui's
//! test backend.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use super::blocks::{Figure, figures, framed, head, solid};
use super::draw::{Pal, Tone};
use super::look::Look;
use super::screen_tests::screen_of;
use super::theme::Depth;

fn pal(depth: Depth) -> Pal {
    Pal::new(depth, Look::still(), 0)
}

/// Draws with `draw` on a `width` by `height` terminal.
fn drawn(
    width: u16,
    height: u16,
    draw: impl FnOnce(&mut ratatui::Frame<'_>),
) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal.draw(draw).expect("draws");
    terminal
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol().to_owned())
        .collect()
}

#[test]
fn a_block_head_is_its_title_in_capitals_then_what_it_shows_in_grey() {
    let terminal = drawn(60, 3, |frame| {
        let win = frame.area();
        head(
            frame,
            win,
            1,
            "Theme",
            "the colours of the view",
            pal(Depth::Rich),
        );
    });
    let buffer = terminal.backend().buffer();
    let line = row(buffer, 1);
    assert!(
        line.starts_with("  THEME  the colours of the view"),
        "{line:?}"
    );
    assert!(buffer[(2, 1)].modifier.contains(Modifier::BOLD));
    assert!(!buffer[(9, 1)].modifier.contains(Modifier::BOLD));
    assert_ne!(
        buffer[(2, 1)].fg,
        buffer[(9, 1)].fg,
        "the description is grey"
    );
}

#[test]
fn figures_sit_side_by_side_with_no_frame() {
    let all = [
        Figure {
            label: "Spent".to_owned(),
            value: "$12".to_owned(),
            tone: Tone::Green,
            trend: "+3 this week".to_owned(),
        },
        Figure {
            label: "Runs".to_owned(),
            value: "41".to_owned(),
            tone: Tone::Accent,
            trend: "-2".to_owned(),
        },
    ];
    let terminal = drawn(44, 4, |frame| {
        let win = frame.area();
        figures(frame, win, 0, &all, pal(Depth::Rich));
    });
    let screen = screen_of(&terminal);
    let lines: Vec<&str> = screen.lines().collect();
    // Each figure is a column: its label, its value, its trend; the second starts half way.
    assert_eq!(lines[0].find("Spent"), Some(2), "{screen}");
    assert_eq!(lines[0].find("Runs"), Some(22), "{screen}");
    assert_eq!(lines[1].find("$12"), Some(2), "{screen}");
    assert_eq!(lines[1].find("41"), Some(22), "{screen}");
    assert!(
        lines[2].contains("+3 this week") && lines[2].contains("-2"),
        "{screen}"
    );
    for frame in ['╭', '╮', '╰', '╯', '│', '─'] {
        assert!(!screen.contains(frame), "{frame}: {screen}");
    }
    let buffer = terminal.backend().buffer();
    assert!(
        buffer[(2, 1)].modifier.contains(Modifier::BOLD),
        "the value is bold"
    );
}

#[test]
fn a_solid_cell_is_a_space_on_the_colour_and_reversed_without_colour() {
    let paint = |depth: Depth| {
        drawn(10, 1, |frame| {
            let win = frame.area();
            solid(frame, win, 2, 0, 4, Tone::Green, pal(depth));
        })
    };
    let rich = paint(Depth::Rich);
    let buffer = rich.backend().buffer();
    for x in 2..6 {
        assert_eq!(buffer[(x, 0)].symbol(), " ", "{x}");
        assert_ne!(buffer[(x, 0)].bg, Color::Reset, "{x}");
    }
    assert_eq!(buffer[(6, 0)].bg, Color::Reset);
    let off = paint(Depth::Off);
    let buffer = off.backend().buffer();
    for x in 2..6 {
        assert_eq!(buffer[(x, 0)].symbol(), " ", "{x}");
        assert!(buffer[(x, 0)].modifier.contains(Modifier::REVERSED), "{x}");
    }
}

#[test]
fn a_framed_file_names_itself_on_its_borders_and_its_divider_joins_both_ends() {
    let mut inside = Rect::default();
    let terminal = drawn(30, 6, |frame| {
        let rect = frame.area();
        inside = framed(
            frame,
            rect,
            "run.log",
            "12 lines",
            Some(16),
            pal(Depth::Rich),
        );
    });
    let screen = screen_of(&terminal);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[0].starts_with("╭─ run.log ─"), "{screen}");
    assert!(lines[0].ends_with('╮'), "{screen}");
    assert!(lines[5].starts_with("╰─ 12 lines ─"), "{screen}");
    assert!(lines[5].ends_with('╯'), "{screen}");
    // The divider at column 16 meets the top and the bottom borders.
    let column = |line: &str| line.chars().nth(16);
    assert_eq!(column(lines[0]), Some('┬'), "{screen}");
    assert_eq!(column(lines[5]), Some('┴'), "{screen}");
    for line in &lines[1..5] {
        assert_eq!(column(line), Some('│'), "{screen}");
    }
    assert_eq!(inside, Rect::new(1, 1, 28, 4));
}
