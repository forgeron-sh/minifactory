//! MIS-0104 milestone 2: the three icon sets, their widths, the spinner, and a page drawn in
//! each set on ratatui's test backend.

use std::time::Duration;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::text::Span;

use super::draw::draw_at;
use super::icons::{Icon, IconSet, SPINNER, ascii_of, spinner};
use super::look::Look;
use super::screen_tests::screen_of;
use super::shell_tests::{app_of, press_all};
use super::tests::{Fixture, keys_to, seeded};
use super::theme::{Depth, Theme};

/// The width ratatui draws `text` at.
fn width(text: &str) -> usize {
    Span::raw(text).width()
}

#[test]
fn every_glyph_of_every_set_is_one_cell_wide_with_the_width_ratatui_uses() {
    for set in IconSet::ALL {
        for icon in Icon::ALL {
            let glyph = icon.glyph(set);
            assert_eq!(width(glyph), 1, "{icon:?} in {set:?} is {glyph:?}");
            assert_eq!(glyph.chars().count(), 1, "{icon:?} in {set:?}");
        }
        if let Some((left, right)) = set.caps() {
            assert_eq!((width(left), width(right)), (1, 1), "the caps of {set:?}");
        }
    }
    for frame in SPINNER {
        assert_eq!(width(frame), 1, "{frame:?}");
    }
}

#[test]
fn the_ascii_set_is_ascii_and_only_nerd_font_has_caps() {
    for icon in Icon::ALL {
        assert!(icon.glyph(IconSet::Ascii).is_ascii(), "{icon:?}");
        assert!(
            !icon.glyph(IconSet::Unicode).chars().any(is_private),
            "{icon:?} in Unicode"
        );
    }
    assert!(IconSet::Nerd.caps().is_some());
    assert_eq!(IconSet::Unicode.caps(), None);
    assert_eq!(IconSet::Ascii.caps(), None);
}

fn is_private(c: char) -> bool {
    ('\u{e000}'..='\u{f8ff}').contains(&c)
}

#[test]
fn the_sets_give_the_glyphs_of_dec_0062_for_the_marks_of_the_sidebar() {
    let table = [
        (Icon::Home, "\u{f015}", "⌂", "^"),
        (Icon::Needs, "\u{f06a}", "◆", "!"),
        (Icon::Session, "\u{f120}", "▸", ">"),
        (Icon::Drive, "\u{f0a0}", "▣", "D"),
        (Icon::Decision, "\u{f0e3}", "◇", "<"),
        (Icon::Note, "\u{f02d}", "✎", "n"),
        (Icon::Wait, "\u{f059}", "◆", "w"),
        (Icon::Preferences, "\u{f1de}", "≡", "="),
        (Icon::Abandoned, "⊘", "⊘", "x"),
        (Icon::Mission, "\u{f0ae}", "◆", "M"),
        (Icon::Question, "\u{f128}", "?", "?"),
        (Icon::Alert, "\u{f071}", "!", "!"),
        (Icon::Initiative, "\u{f135}", "▲", "%"),
        (Icon::Tl, "╭", "╭", "+"),
        (Icon::H, "─", "─", "-"),
        (Icon::V, "│", "│", "|"),
    ];
    for (icon, nerd, unicode, ascii) in table {
        assert_eq!(icon.glyph(IconSet::Nerd), nerd, "{icon:?}");
        assert_eq!(icon.glyph(IconSet::Unicode), unicode, "{icon:?}");
        assert_eq!(icon.glyph(IconSet::Ascii), ascii, "{icon:?}");
    }
}

#[test]
fn the_five_kind_glyphs_differ_pairwise_in_each_set() {
    let kinds = [
        Icon::Mission,
        Icon::Question,
        Icon::Alert,
        Icon::Initiative,
        Icon::Decision,
    ];
    for set in IconSet::ALL {
        for (at, first) in kinds.iter().enumerate() {
            for second in kinds.iter().skip(at + 1) {
                assert_ne!(
                    first.glyph(set),
                    second.glyph(set),
                    "{first:?} and {second:?} in {set:?}"
                );
            }
        }
    }
}

#[test]
fn the_spinner_turns_ten_frames_a_second_and_stands_still_in_ascii_or_without_motion() {
    let frames: Vec<&str> = (0..10)
        .map(|tick| spinner(IconSet::Nerd, true, tick))
        .collect();
    assert_eq!(frames, SPINNER);
    assert_eq!(spinner(IconSet::Unicode, true, 10), SPINNER[0]);
    assert_eq!(spinner(IconSet::Unicode, true, 13), SPINNER[3]);
    for tick in 0..30 {
        assert_eq!(spinner(IconSet::Ascii, true, tick), "~");
        assert_eq!(spinner(IconSet::Nerd, false, tick), "◍");
        assert_eq!(spinner(IconSet::Unicode, false, tick), "◍");
    }
}

#[test]
fn text_is_made_ascii_one_character_for_one() {
    for text in ["a · b", "waits… ↑↓←→ ⏎", "▮▮▯", "╭──╮│├┤", "é日"]
    {
        let folded = ascii_of(text);
        assert!(folded.is_ascii(), "{folded}");
        assert_eq!(folded.chars().count(), text.chars().count());
    }
    assert_eq!(ascii_of("plain"), "plain");
}

fn drawn(
    f: &Fixture,
    look: Look,
    depth: Depth,
    clock: Duration,
    keys: &str,
) -> Terminal<TestBackend> {
    let mut app = app_of(f).with_look(look);
    app.clock = clock;
    press_all(&mut app, super::act_tests::typed(keys));
    let mut terminal = Terminal::new(TestBackend::new(140, 40)).expect("terminal");
    terminal
        .draw(|frame| draw_at(frame, &app, depth))
        .expect("draws");
    terminal
}

fn look_of(icons: IconSet) -> Look {
    Look {
        icons,
        ..Look::still()
    }
}

/// Every page and layout of the shell.
fn pages() -> Vec<String> {
    use super::pages::Page;
    let sessions = keys_to(Page::Sessions);
    vec![
        "1".to_owned(),
        "2".to_owned(),
        "3".to_owned(),
        "7".to_owned(),
        "7t".to_owned(),
        sessions.clone(),
        format!("{sessions}t"),
        keys_to(Page::Drives),
        keys_to(Page::Decisions),
        keys_to(Page::Preferences),
    ]
}

#[test]
fn in_ascii_the_frames_are_plus_minus_and_bar_and_no_cell_holds_a_character_outside_ascii() {
    let f = seeded();
    for keys in pages() {
        let terminal = drawn(
            &f,
            look_of(IconSet::Ascii),
            Depth::Rich,
            Duration::ZERO,
            &keys,
        );
        let screen = screen_of(&terminal);
        for c in screen.chars() {
            assert!(c.is_ascii(), "{c:?} on page {keys}:\n{screen}");
        }
        // The first row is the margin above the shell (DEC-0081).
        let lines: Vec<&str> = screen.lines().skip(1).collect();
        let first = lines.first().copied().unwrap_or_default();
        assert!(
            first.contains('+') && first.contains("--"),
            "the top of the frame on page {keys}: {first}"
        );
        assert!(
            lines.iter().skip(1).any(|line| line.contains('|')),
            "the sides of the frame on page {keys}"
        );
    }
}

#[test]
fn in_ascii_a_ticket_and_the_help_are_ascii_too() {
    use super::pages::Page;
    let (sessions, drives) = (keys_to(Page::Sessions), keys_to(Page::Drives));
    for keys in [
        "7\n".to_owned(),
        format!("{sessions}\n"),
        "2\n".to_owned(),
        "?".to_owned(),
        format!("{drives}\n"),
    ] {
        let f = seeded();
        let mut app = app_of(&f).with_look(look_of(IconSet::Ascii));
        let events = keys
            .chars()
            .map(|c| {
                if c == '\n' {
                    crossterm::event::KeyEvent::new(
                        crossterm::event::KeyCode::Enter,
                        crossterm::event::KeyModifiers::NONE,
                    )
                } else {
                    super::act_tests::k(c)
                }
            })
            .collect();
        press_all(&mut app, events);
        let mut terminal = Terminal::new(TestBackend::new(140, 40)).expect("terminal");
        terminal
            .draw(|frame| draw_at(frame, &app, Depth::Off))
            .expect("draws");
        let screen = screen_of(&terminal);
        assert!(screen.is_ascii(), "{keys:?}:\n{screen}");
    }
}

#[test]
fn the_powerline_caps_surround_pills_with_nerd_font_and_in_no_other_set() {
    let f = seeded();
    // The Missions list: each row has pills.
    for (icons, caps) in [
        (IconSet::Nerd, true),
        (IconSet::Unicode, false),
        (IconSet::Ascii, false),
    ] {
        let terminal = drawn(&f, look_of(icons), Depth::Rich, Duration::ZERO, "7t");
        let screen = screen_of(&terminal);
        assert_eq!(screen.contains('\u{e0b6}'), caps, "{icons:?}:\n{screen}");
        assert_eq!(screen.contains('\u{e0b4}'), caps, "{icons:?}");
        let left = screen.matches('\u{e0b6}').count();
        let right = screen.matches('\u{e0b4}').count();
        assert_eq!(left, right, "a cap on each side of a pill");
    }
}

#[test]
fn each_set_draws_its_own_marks_in_the_sidebar_and_none_of_another() {
    let f = seeded();
    let nerd = screen_of(&drawn(
        &f,
        look_of(IconSet::Nerd),
        Depth::Rich,
        Duration::ZERO,
        "7",
    ));
    assert!(nerd.contains("\u{f015} Home"), "{nerd}");
    assert!(nerd.contains("\u{f06a} Inbox"), "{nerd}");
    assert!(nerd.contains("\u{f1de} Preferences"), "{nerd}");
    let unicode = screen_of(&drawn(
        &f,
        look_of(IconSet::Unicode),
        Depth::Rich,
        Duration::ZERO,
        "7",
    ));
    assert!(unicode.contains("⌂ Home") && unicode.contains("◆ Inbox"));
    assert!(unicode.chars().all(|c| !is_private(c)), "{unicode}");
    let ascii = screen_of(&drawn(
        &f,
        look_of(IconSet::Ascii),
        Depth::Rich,
        Duration::ZERO,
        "7",
    ));
    assert!(
        ascii.contains("^ Home") && ascii.contains("! Inbox"),
        "{ascii}"
    );
}

#[test]
fn a_live_session_spins_with_the_clock_and_only_with_motion_outside_ascii() {
    let f = seeded();
    let at = |icons: IconSet, motion: bool, millis: u64| {
        let look = Look {
            icons,
            motion,
            ..Look::still()
        };
        screen_of(&drawn(
            &f,
            look,
            Depth::Rich,
            Duration::from_millis(millis),
            &keys_to(super::pages::Page::Sessions),
        ))
    };
    let first = at(IconSet::Unicode, true, 0);
    assert!(first.contains(SPINNER[0]), "{first}");
    assert!(
        !first.contains("◍ Coder"),
        "the spinner is the mark: {first}"
    );
    // The same tenth of a second is the same frame; the next one is the next frame.
    assert_eq!(first, at(IconSet::Unicode, true, 99));
    let second = at(IconSet::Unicode, true, 100);
    assert!(second.contains(SPINNER[1]), "{second}");
    assert!(!second.contains(SPINNER[0]), "{second}");
    // A faster clock never makes it faster: one second is back at the first frame.
    assert_eq!(first, at(IconSet::Unicode, true, 1000));
    assert_eq!(
        at(IconSet::Unicode, false, 0),
        at(IconSet::Unicode, false, 700)
    );
    assert_eq!(at(IconSet::Ascii, true, 0), at(IconSet::Ascii, true, 700));
    assert!(!at(IconSet::Ascii, true, 0).contains(SPINNER[0]));
    assert_ne!(
        at(IconSet::Nerd, true, 0),
        at(IconSet::Nerd, true, 300),
        "Nerd Font spins too"
    );
}

#[test]
fn the_theme_does_not_change_the_glyphs() {
    let f = seeded();
    let plain = screen_of(&drawn(
        &f,
        look_of(IconSet::Unicode),
        Depth::Rich,
        Duration::ZERO,
        "7",
    ));
    let look = Look {
        theme: Theme::Quench,
        ..look_of(IconSet::Unicode)
    };
    assert_eq!(
        plain,
        screen_of(&drawn(&f, look, Depth::Rich, Duration::ZERO, "7"))
    );
}
