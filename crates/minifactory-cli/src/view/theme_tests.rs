//! MIS-0104 milestone 1: the themes, their steps at 256 and 16 colours, and the colour
//! decision, on fixed inputs and on ratatui's test backend.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

use super::draw::draw_at;
use super::shell_tests::app_of;
use super::tests::seeded;
use super::theme::{Depth, Meaning, Theme, meaning, selection};

#[test]
fn the_accent_of_each_theme_at_256_colours_is_the_step_at_index_6_of_dec_0062() {
    let expected = [
        (Theme::Ember, 208),
        (Theme::Arc, 141),
        (Theme::Quench, 44),
        (Theme::Patina, 79),
        (Theme::Temper, 209),
        (Theme::Iron, 247),
    ];
    assert_eq!(Theme::ALL.len(), expected.len());
    for (theme, code) in expected {
        assert_eq!(
            theme.accent(Depth::Rich),
            Some(Color::Indexed(code)),
            "{}",
            theme.name()
        );
        assert_eq!(theme.accent(Depth::Rich), theme.step(Depth::Rich, 6));
    }
}

#[test]
fn the_accent_of_each_theme_at_16_colours_is_the_basic_colour_of_step_6() {
    let expected = [
        (Theme::Ember, 3),
        (Theme::Arc, 5),
        (Theme::Quench, 6),
        (Theme::Patina, 6),
        (Theme::Temper, 3),
        (Theme::Iron, 7),
    ];
    for (theme, code) in expected {
        assert_eq!(
            theme.accent(Depth::Basic),
            Some(Color::Indexed(code)),
            "{}",
            theme.name()
        );
    }
}

#[test]
fn every_theme_has_the_ten_steps_of_the_decision_at_both_depths() {
    let rich: [(Theme, [u8; 10]); 6] = [
        (
            Theme::Ember,
            [52, 88, 124, 160, 166, 202, 208, 214, 220, 229],
        ),
        (Theme::Arc, [54, 55, 56, 93, 99, 105, 141, 147, 189, 231]),
        (Theme::Quench, [17, 18, 19, 25, 31, 37, 44, 51, 123, 195]),
        (Theme::Patina, [22, 22, 28, 34, 36, 42, 79, 115, 158, 194]),
        (
            Theme::Temper,
            [53, 89, 125, 161, 197, 203, 209, 215, 221, 227],
        ),
        (
            Theme::Iron,
            [235, 237, 239, 241, 243, 245, 247, 250, 253, 255],
        ),
    ];
    let basic: [(Theme, [u8; 10]); 6] = [
        (Theme::Ember, [1, 1, 1, 1, 3, 3, 3, 3, 3, 7]),
        (Theme::Arc, [5, 5, 4, 4, 5, 5, 5, 7, 7, 7]),
        (Theme::Quench, [4, 4, 4, 4, 6, 6, 6, 6, 7, 7]),
        (Theme::Patina, [2, 2, 2, 2, 2, 6, 6, 6, 7, 7]),
        (Theme::Temper, [5, 5, 1, 1, 1, 3, 3, 3, 3, 7]),
        (Theme::Iron, [0, 0, 7, 7, 7, 7, 7, 7, 7, 7]),
    ];
    for (depth, table) in [(Depth::Rich, rich), (Depth::Basic, basic)] {
        for (theme, steps) in table {
            let drawn: Vec<Option<Color>> = (0..10).map(|at| theme.step(depth, at)).collect();
            let wanted: Vec<Option<Color>> = steps
                .iter()
                .map(|code| Some(Color::Indexed(*code)))
                .collect();
            assert_eq!(drawn, wanted, "{} at {depth:?}", theme.name());
        }
    }
}

#[test]
fn the_names_and_words_of_the_themes_parse_back_and_ember_is_the_default() {
    for theme in Theme::ALL {
        assert_eq!(Theme::parse(theme.name()), Some(theme));
        assert!(!theme.words().is_empty());
    }
    assert_eq!(Theme::parse("Rust"), None);
    assert_eq!(Theme::parse("ember"), None);
    assert_eq!(Theme::default(), Theme::Ember);
}

#[test]
fn without_colour_no_theme_and_no_meaning_has_a_colour() {
    for theme in Theme::ALL {
        assert_eq!(theme.accent(Depth::Off), None);
        assert_eq!(theme.step(Depth::Off, 3), None);
    }
    assert_eq!(meaning(Depth::Off, Meaning::Done), None);
    assert_eq!(selection(Depth::Off), None);
}

#[test]
fn the_meaning_colours_are_the_same_in_every_theme_at_256_colours() {
    let expected = [
        (Meaning::Running, 214),
        (Meaning::Review, 141),
        (Meaning::Done, 78),
        (Meaning::Problem, 203),
        (Meaning::Held, 209),
        (Meaning::Secondary, 245),
        (Meaning::Faint, 239),
    ];
    for (what, code) in expected {
        assert_eq!(
            meaning(Depth::Rich, what),
            Some(Color::Indexed(code)),
            "{what:?}"
        );
    }
    assert_eq!(
        selection(Depth::Rich),
        Some((Color::Indexed(255), Color::Indexed(237)))
    );
}

#[test]
fn the_depth_comes_from_colorterm_and_term() {
    for (colorterm, term, expected) in [
        (Some("truecolor"), Some("xterm"), Depth::Rich),
        (Some("24bit"), None, Depth::Rich),
        (None, Some("xterm-256color"), Depth::Rich),
        (None, Some("tmux-256color"), Depth::Rich),
        (None, Some("xterm-kitty"), Depth::Rich),
        (None, Some("linux"), Depth::Basic),
        (None, Some("xterm"), Depth::Basic),
        (None, None, Depth::Basic),
    ] {
        assert_eq!(
            Depth::of(colorterm, term),
            expected,
            "{colorterm:?} {term:?}"
        );
    }
}

/// Every foreground and background colour on the screen, as the cells hold them.
fn colours_of(terminal: &Terminal<TestBackend>) -> Vec<Color> {
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .flat_map(|cell| [cell.fg, cell.bg])
        .collect()
}

fn drawn_at(depth: Depth, keys: &str) -> Terminal<TestBackend> {
    let f = seeded();
    let mut app = app_of(&f);
    let events = keys
        .chars()
        .map(|c| {
            if c == '\n' {
                KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
            } else {
                super::act_tests::k(c)
            }
        })
        .collect();
    super::shell_tests::press_all(&mut app, events);
    let mut terminal = Terminal::new(TestBackend::new(140, 40)).expect("terminal");
    terminal
        .draw(|frame| draw_at(frame, &app, depth))
        .expect("draws");
    terminal
}

#[test]
fn at_16_colours_the_shell_uses_only_colours_0_to_15() {
    // Home, the Missions board and a list: every kind of cell the shell draws.
    for keys in ["1", "2", "4", "4t", "5", ","] {
        let terminal = drawn_at(Depth::Basic, keys);
        let mut seen = 0;
        for colour in colours_of(&terminal) {
            match colour {
                Color::Reset => {}
                Color::Indexed(code) => {
                    seen += 1;
                    assert!(code < 16, "colour {code} on page {keys}");
                }
                other => panic!("{other:?} is not a basic colour, on page {keys}"),
            }
        }
        assert!(seen > 0, "the page {keys} has colour at all");
    }
}

#[test]
fn at_16_colours_the_ember_accent_is_basic_colour_3() {
    let terminal = drawn_at(Depth::Basic, "1");
    let accent = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .filter(|cell| cell.symbol() == "╭")
        .any(|cell| cell.fg == Color::Indexed(3));
    assert!(accent, "the focused frame of Home is in colour 3");
}

#[test]
fn with_colour_off_no_cell_has_a_colour_on_any_page_or_ticket() {
    // Home, a board, a list, and a ticket opened over a board.
    for keys in [
        "1", "2", "4", "4t", "5", "5t", "6", "7", "8", "9", "0", ",", "4\n",
    ] {
        let terminal = drawn_at(Depth::Off, keys);
        for (at, cell) in terminal.backend().buffer().content().iter().enumerate() {
            assert_eq!(cell.fg, Color::Reset, "fg of cell {at} on page {keys}");
            assert_eq!(cell.bg, Color::Reset, "bg of cell {at} on page {keys}");
        }
    }
}
