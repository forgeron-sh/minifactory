//! MIS-0100 milestones 2 and 3: the shell drawn on ratatui's test backend, and its keys and
//! acts played with scripted keys, on stores made as the other tests of the view make them.

use crossterm::event::KeyCode;
use minifactory_model::{Declaration, MissionId, MissionState};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

use super::act::Act;
use super::act_tests::{
    ACT_KEYS, acting, cat, goto, k, panel_of, play, play_as, prompt_shown, state_of, typed, with_y,
};
use super::app::{App, Flow, Mode};
use super::draw::{draw_with, sidebar_width};
use super::look::Look;
use super::model::{Section, read};
use super::pages::{missions, sessions};
use super::screen_tests::{key, refs, screen_of};
use super::tests::{Fixture, seeded};
use crate::actor::Actor;

pub(super) fn render(app: &App, width: u16, height: u16, colour: bool) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
        .draw(|frame| draw_with(frame, app, colour))
        .expect("draws");
    terminal
}

pub(super) fn app_of(f: &Fixture) -> App {
    App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still())
}

pub(super) fn press_all(app: &mut App, keys: Vec<crossterm::event::KeyEvent>) {
    for event in keys {
        app.press(event);
    }
}

fn repo_of(f: &Fixture) -> String {
    f.store
        .workdir()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .expect("a name")
}

/// The keys that show the page of `digit`, and the list layout when `list`.
fn page_keys(digit: char, list: bool) -> Vec<crossterm::event::KeyEvent> {
    let mut keys = typed(&digit.to_string());
    if list {
        keys.push(k('t'));
    }
    keys
}

/// The four pages, with their layouts, as the keys that reach them.
fn every_page() -> Vec<(&'static str, Vec<crossterm::event::KeyEvent>)> {
    vec![
        ("Home", page_keys('1', false)),
        ("Inbox", page_keys('2', false)),
        ("Missions board", page_keys('4', false)),
        ("Missions list", page_keys('4', true)),
        ("Sessions board", page_keys('5', false)),
        ("Sessions list", page_keys('5', true)),
    ]
}

#[test]
fn the_sidebar_is_22_28_and_32_columns_wide_and_starts_with_the_name_a_blank_row_and_the_project() {
    let f = seeded();
    let app = app_of(&f);
    for (width, expected) in [
        (120, 22),
        (170, 28),
        (200, 32),
        (139, 22),
        (140, 28),
        (189, 28),
        (190, 32),
    ] {
        assert_eq!(sidebar_width(width), expected, "{width}");
    }
    for (width, expected) in [(120, 22_usize), (170, 28), (200, 32)] {
        let terminal = render(&app, width, 40, false);
        let screen = screen_of(&terminal);
        let lines: Vec<&str> = screen.lines().collect();
        // The frame of the content starts where the sidebar ends.
        let corner: Vec<char> = lines[0].chars().collect();
        assert_eq!(corner.get(expected), Some(&'╭'), "{width}: {}", lines[0]);
        assert!(corner[..expected].iter().all(|c| *c == ' '), "{width}");
        let side = |line: &str| line.chars().take(expected).collect::<String>();
        // Row 0 is the margin of the frame's top edge; then the three rows of the checklist.
        assert!(
            side(lines[1]).contains("Minifactory"),
            "{width}: {}",
            lines[1]
        );
        assert!(side(lines[2]).trim().is_empty(), "{width}: {}", lines[2]);
        assert!(
            side(lines[3]).contains(&repo_of(&f)),
            "{width}: {}",
            lines[3]
        );
    }
}

#[test]
fn the_sidebar_lists_only_the_pages_that_exist_with_their_counts() {
    let f = seeded();
    let screen = screen_of(&render(&app_of(&f), 120, 40, false));
    let side: Vec<String> = screen
        .lines()
        .map(|line| line.chars().take(22).collect::<String>())
        .collect();
    let side = side.join("\n");
    for word in [
        "Home", "Inbox", "Workshop", "Missions", "Sessions", "running", "queued",
    ] {
        assert!(side.contains(word), "{word}:\n{side}");
    }
    for word in [
        "Initiatives",
        "Ledger",
        "Drives",
        "Notes",
        "Decisions",
        "Questions",
    ] {
        assert!(side.contains(word), "{word}:\n{side}");
    }
    assert!(side.contains("Settings"), "{side}");
    // The counts: Inbox holds missions, Missions every mission, Sessions every session.
    assert_eq!(super::act_tests::waiting_count(&screen), "Inbox 2");
    let row = |name: &str| {
        side.lines()
            .find(|line| line.contains(name))
            .map(|line| line.trim_end().to_owned())
            .expect(name)
    };
    assert!(row("Missions").ends_with('6'), "{}", row("Missions"));
    assert!(row("Sessions").ends_with('3'), "{}", row("Sessions"));
}

#[test]
fn the_shell_draws_at_80_by_20_and_only_a_request_for_room_below() {
    let f = seeded();
    let app = app_of(&f);
    let drawn = screen_of(&render(&app, 80, 20, false));
    assert!(drawn.contains("Minifactory"), "{drawn}");
    assert!(drawn.contains('╭') && drawn.contains('╯'), "{drawn}");
    assert!(
        drawn
            .lines()
            .last()
            .is_some_and(|line| line.contains("quit")),
        "{drawn}"
    );
    for (width, height) in [(79, 20), (80, 19), (60, 10), (79, 19)] {
        let screen = screen_of(&render(&app, width, height, false));
        let lines: Vec<&str> = screen
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        assert_eq!(
            lines,
            ["Make the terminal at least 80x20."],
            "{width}x{height}"
        );
    }
}

#[test]
fn every_page_and_layout_draws_at_the_four_sizes_with_its_frame_and_key_line() {
    let f = acting();
    for (width, height) in [(80, 24), (120, 40), (170, 40), (200, 50)] {
        for (name, keys) in every_page() {
            let mut app = app_of(&f);
            press_all(&mut app, keys);
            let screen = screen_of(&render(&app, width, height, true));
            let lines: Vec<&str> = screen.lines().collect();
            let nw = usize::from(sidebar_width(width));
            let title = name.split(' ').next().expect("a word");
            assert!(screen.contains(title), "{name} {width}x{height}:\n{screen}");
            assert!(
                lines[0].chars().nth(nw) == Some('╭'),
                "{name} {width}x{height}: {}",
                lines[0]
            );
            // The rounded frame ends on the row above the key line.
            let bottom = lines.len() - 2;
            assert!(
                lines
                    .get(bottom)
                    .is_some_and(|line| line.contains('╰') && line.contains('╯')),
                "{name} {width}x{height}:\n{screen}"
            );
            assert!(
                lines.last().is_some_and(|line| line.contains("quit")),
                "{name}"
            );
            // The rule touches the frame on every page but Home.
            let rule = lines.get(2).copied().unwrap_or_default();
            let joined = rule.chars().nth(nw) == Some('├') && rule.trim_end().ends_with('┤');
            assert_eq!(joined, title != "Home", "{name} {width}x{height}: {rule}");
        }
    }
}

#[test]
fn the_title_bar_shows_board_and_list_with_the_current_one_highlighted_where_the_page_has_both() {
    let f = seeded();
    let highlighted = |terminal: &Terminal<TestBackend>, word: &str| -> bool {
        let screen = screen_of(terminal);
        let (y, line) = screen
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains("Board") && line.contains("List"))
            .expect("a title bar");
        let x = line[..line.find(word).expect(word)].chars().count();
        let cell = &terminal.backend().buffer()[(
            u16::try_from(x).expect("small"),
            u16::try_from(y).expect("small"),
        )];
        cell.style().bg == Some(Color::Indexed(237))
    };
    for digit in ['4', '5'] {
        let mut app = app_of(&f);
        press_all(&mut app, typed(&digit.to_string()));
        let terminal = render(&app, 140, 40, true);
        assert!(highlighted(&terminal, "Board"), "{digit}");
        assert!(!highlighted(&terminal, "List"), "{digit}");
        app.press(k('t'));
        let terminal = render(&app, 140, 40, true);
        assert!(!highlighted(&terminal, "Board"), "{digit}");
        assert!(highlighted(&terminal, "List"), "{digit}");
        app.press(k('t'));
        assert!(
            highlighted(&render(&app, 140, 40, true), "Board"),
            "{digit}"
        );
    }
    // Home and Inbox have neither, and `t` does nothing there.
    for digit in ['1', '2'] {
        let mut app = app_of(&f);
        press_all(&mut app, typed(&digit.to_string()));
        app.press(k('t'));
        let screen = screen_of(&render(&app, 140, 40, true));
        assert!(
            !screen.contains("Board") && !screen.contains("List"),
            "{digit}:\n{screen}"
        );
    }
}

#[test]
fn a_session_card_in_the_running_column_does_not_say_running_and_holds_its_duration() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let (mission, _) = f.mission("Alpha work", 1);
    f.session(
        mission,
        minifactory_model::Role::Coder,
        "laptop",
        now - 120,
        &[minifactory_model::SessionEvent::Heartbeat {
            at: minifactory_model::Timestamp::from_unix_seconds(now - 5),
        }],
    );
    // A silent one is in the column too, and says how long it has been silent.
    f.session(
        mission,
        minifactory_model::Role::Reviewer,
        "desk",
        now - 7200,
        &[],
    );
    let mut app = app_of(&f);
    press_all(&mut app, typed("5"));
    let screen = screen_of(&render(&app, 200, 40, false));
    let lines: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
    // The Running column is the first of four equal ones, from the frame's inner edge.
    let nw = usize::from(sidebar_width(200));
    let cw = (200 - nw - 1 - 4 - 2) / 4;
    let left = nw + 2 + 1;
    let card: Vec<String> = lines
        .iter()
        // Under the title bar, the rule, a blank row, the tabs, a blank row and the head
        // of the columns (DEC-0061 put the tabs and a blank row before them).
        .skip(7)
        .map(|line| line.iter().skip(left).take(cw - 1).collect::<String>())
        .collect();
    let text = card.join("\n");
    assert!(
        text.contains("SES-0001") && text.contains("SES-0002"),
        "{text}"
    );
    assert!(!text.to_lowercase().contains("running"), "{text}");
    // Its corner: it started 120 s before the reading.
    let id_row = card
        .iter()
        .find(|line| line.contains("SES-0001"))
        .expect("a card");
    assert!(id_row.trim_end().ends_with("2m00s │"), "{id_row}");
    assert!(text.contains("silent for"), "{text}");
}

#[test]
fn rows_and_cards_show_the_prototypes_state_glyphs_in_both_layouts() {
    let f = acting();
    // Draft, ready, running, review, done, problem, held, abandoned.
    let (running, milestones) = f.mission("At work", 1);
    f.declare(
        running,
        vec![
            minifactory_model::Declaration::Validate,
            minifactory_model::Declaration::Milestone(minifactory_model::MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    let (abandoned, _) = f.mission("Given up", 1);
    f.declare(abandoned, vec![minifactory_model::Declaration::Abandon]);
    let snapshot = read(&f.store, f.now).expect("reads");
    let expected = [
        (MissionState::Draft, "◌"),
        (MissionState::Ready, "○"),
        (MissionState::Running, "◍"),
        (MissionState::Review, "◉"),
        (MissionState::Done, "●"),
        (MissionState::Problem, "✕"),
        (MissionState::Held, "‖"),
        (MissionState::Abandoned, "⊘"),
    ];
    let mut seen = std::collections::BTreeSet::new();
    for list in [false, true] {
        let mut app = App::new(snapshot_again(&f)).with_look(Look::still());
        press_all(&mut app, page_keys('4', list));
        let screen = screen_of(&render(&app, 200, 50, false));
        for card in missions(&snapshot, f.now).iter().flatten() {
            let glyph = expected
                .iter()
                .find(|(state, _)| *state == card.state)
                .map(|(_, glyph)| *glyph)
                .expect("a glyph");
            // A board card has the glyph before the title, a row before its id.
            let shown = if list {
                format!("{glyph} {}", card.id)
            } else {
                format!("{glyph} {}", card.title)
            };
            assert!(
                screen.contains(&shown),
                "{shown:?} (list {list}):\n{screen}"
            );
            seen.insert(card.state.as_str());
        }
    }
    assert_eq!(seen.len(), 8, "{seen:?}");
}

fn snapshot_again(f: &Fixture) -> super::model::Snapshot {
    read(&f.store, f.now).expect("reads")
}

#[test]
fn without_colour_the_layout_is_the_same_and_only_the_styles_go() {
    let f = acting();
    for (name, keys) in every_page() {
        let mut app = app_of(&f);
        press_all(&mut app, keys);
        let on = render(&app, 140, 40, true);
        let off = render(&app, 140, 40, false);
        assert_eq!(screen_of(&on), screen_of(&off), "{name}");
        // Colour is the accent and the tones; none of it is left without.
        let coloured = |terminal: &Terminal<TestBackend>| {
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| cell.style().fg.is_some_and(|colour| colour != Color::Reset))
        };
        assert!(coloured(&on), "{name}");
        assert!(!coloured(&off), "{name}");
    }
}

#[test]
fn digits_show_the_pages_and_the_comma_shows_settings_and_zero_changes_nothing() {
    use super::pages::Page;
    let f = seeded();
    for (key, page) in [
        ('1', Page::Home),
        ('2', Page::Inbox),
        ('3', Page::Initiatives),
        ('4', Page::Missions),
        ('5', Page::Sessions),
        ('6', Page::Drives),
        ('7', Page::Notes),
        ('8', Page::Decisions),
        ('9', Page::Questions),
        (',', Page::Settings),
    ] {
        let mut app = app_of(&f);
        assert_eq!(app.press(k(key)), Flow::Continue);
        assert_eq!(app.page, page, "{key}");
    }
    for start in ['1', '2', '4', '5'] {
        let mut app = app_of(&f);
        app.press(k(start));
        let at = app.page;
        assert_eq!(app.press(k(',')), Flow::Continue, ", from {start}");
        assert_eq!(app.page, Page::Settings, ", from {start}");
        assert!(matches!(app.mode, Mode::Browse), ", from {start}");
        // Another page again, then `0`: nothing moves.
        let mut app = app_of(&f);
        app.press(k(start));
        assert_eq!(app.press(k('0')), Flow::Continue, "0 from {start}");
        assert_eq!(app.page, at, "0 from {start}");
        assert!(matches!(app.mode, Mode::Browse), "0 from {start}");
        assert!(app.tickets.is_empty(), "0 from {start}");
    }
}

#[test]
fn with_the_answer_line_open_the_digits_fill_the_proposed_answer_and_do_not_change_page() {
    use super::pages::Page;
    let f = acting();
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Waiting, "QST-0001"));
    assert_eq!(app.page, Page::Inbox);
    app.press(k('a'));
    app.press(k('2'));
    assert_eq!(app.page, Page::Inbox, "the digit typed, not the page");
    let Mode::Typing(typing) = &app.mode else {
        panic!("the line is open: {:?}", app.mode);
    };
    assert_eq!(typing.text, "no");
    // The other digits type too, from Missions as well, with the hold line.
    for digit in ['4', '5', '1', '3', '0'] {
        app.press(k(digit));
        assert_eq!(app.page, Page::Inbox, "{digit}");
    }
    let Mode::Typing(typing) = &app.mode else {
        panic!("still open");
    };
    assert_eq!(typing.text, "no45130");
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Queued, "MIS-0008"));
    app.press(k('h'));
    app.press(k('2'));
    assert_eq!(app.page, Page::Missions);
    let Mode::Typing(typing) = &app.mode else {
        panic!("the hold line is open");
    };
    assert_eq!(typing.text, "2");
}

/// The app with the ticket of the first mission open over Missions, and when `stacked`
/// the ticket of a session over it.
fn with_tickets(f: &Fixture, stacked: bool) -> App {
    use super::ticket::Ticket;
    let mut app = app_of(f);
    press_all(&mut app, vec![k('4'), key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 1, "a mission ticket is open");
    if stacked {
        let ticket = Ticket::open(&app.snapshot, "SES-0001").expect("a session ticket");
        app.tickets.push(ticket);
    }
    app
}

#[test]
fn a_page_key_over_one_ticket_or_two_closes_them_all_and_shows_the_page() {
    use super::app::Focus;
    use super::pages::Page;
    let f = seeded();
    for stacked in [false, true] {
        for (key, page) in [
            ('1', Page::Home),
            ('2', Page::Inbox),
            ('3', Page::Initiatives),
            ('4', Page::Missions),
            ('5', Page::Sessions),
            ('6', Page::Drives),
            ('7', Page::Notes),
            ('8', Page::Decisions),
            ('9', Page::Questions),
            (',', Page::Settings),
        ] {
            let mut app = with_tickets(&f, stacked);
            assert_eq!(app.press(k(key)), Flow::Continue);
            assert!(app.tickets.is_empty(), "{key} stacked {stacked}");
            assert_eq!(app.page, page, "{key} stacked {stacked}");
            assert_eq!(app.focus, Focus::Content, "{key}");
            assert!(matches!(app.mode, Mode::Browse), "{key}");
        }
    }
}

#[test]
fn zero_over_a_ticket_does_nothing_and_the_tickets_stay() {
    let f = seeded();
    for stacked in [false, true] {
        let mut app = with_tickets(&f, stacked);
        let (page, depth) = (app.page, app.tickets.len());
        assert_eq!(app.press(k('0')), Flow::Continue);
        assert_eq!(app.tickets.len(), depth, "stacked {stacked}");
        assert_eq!(app.page, page, "stacked {stacked}");
    }
}

#[test]
fn a_digit_still_cancels_a_confirmation_and_types_in_the_view_editor_over_a_ticket_or_not() {
    let f = acting();
    let draft = read(&f.store, f.now)
        .expect("reads")
        .missions
        .values()
        .find(|mission| mission.state == MissionState::Draft)
        .map(|mission| mission.mission.id.to_string())
        .expect("a draft mission");
    // The confirmation of an act waits for `y`: any other key, a digit too, cancels it and
    // does not change page.
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Waiting, &draft));
    app.press(k('v'));
    assert!(matches!(app.mode, Mode::Confirm(_)));
    let page = app.page;
    app.press(k('4'));
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.page, page);
    // The same from the ticket of the mission: the ticket stays, the act is cancelled.
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Waiting, &draft));
    app.press(key(KeyCode::Enter));
    app.press(k('v'));
    assert!(matches!(app.mode, Mode::Confirm(_)));
    app.press(k(','));
    assert!(matches!(app.mode, Mode::Browse));
    assert_eq!(app.tickets.len(), 1, "the ticket is where it was");
    // The editor of a view takes the digit as a character of the name.
    let mut app = app_of(&f).with_saved(super::saved::SavedViews::in_memory());
    press_all(&mut app, vec![k('4'), k('n'), k('7'), k(',')]);
    let editor = app.editor.as_ref().expect("the editor is open");
    assert_eq!(editor.name, "7,");
    assert_eq!(app.page, super::pages::Page::Missions);
}

#[test]
fn tab_moves_between_the_sidebar_and_the_content_and_the_arrows_follow() {
    use super::app::Focus;
    use super::pages::Page;
    let f = seeded();
    let mut app = app_of(&f);
    assert_eq!(app.focus, Focus::Content);
    app.press(key(KeyCode::Tab));
    assert_eq!(app.focus, Focus::Sidebar);
    app.press(key(KeyCode::Down));
    assert_eq!(app.page, Page::Inbox);
    // Initiatives sits between Inbox and Missions.
    app.press(key(KeyCode::Down));
    assert_eq!(app.page, Page::Initiatives);
    app.press(key(KeyCode::Down));
    app.press(key(KeyCode::Down));
    assert_eq!(app.page, Page::Sessions);
    app.press(key(KeyCode::Up));
    assert_eq!(app.page, Page::Missions);
    // In the sidebar no act key is bound, on whatever the content selects.
    app.press(key(KeyCode::Tab));
    assert_eq!(app.focus, Focus::Content);
    // j and k move as the arrows do, and Left and Right change the column of a board.
    let before = app.cursor().col;
    app.press(key(KeyCode::Right));
    assert_eq!(app.cursor().col, before + 1);
    app.press(key(KeyCode::Left));
    assert_eq!(app.cursor().col, before);
}

#[test]
fn enter_opens_the_detail_inside_the_frame_esc_closes_it_and_the_help_closes_on_any_key() {
    let f = seeded();
    let mut app = app_of(&f);
    press_all(&mut app, typed("2"));
    f.here(|| app.press(key(KeyCode::Enter)));
    let screen = screen_of(&render(&app, 140, 40, false));
    let lines: Vec<&str> = screen.lines().collect();
    // The page stays behind the card: its frame on the first row, the mark of the sidebar
    // on the second, which the card (4 columns in) leaves visible.
    assert!(
        lines[0].contains('╭') && lines[1].trim_start().starts_with('▟'),
        "{screen}"
    );
    assert!(screen.contains("QST-0001  Which parser?"), "{screen}");
    app.press(key(KeyCode::Esc));
    assert!(app.tickets.is_empty());
    let screen = screen_of(&render(&app, 140, 40, false));
    assert!(screen.contains("MIS-0003"), "{screen}");
    app.press(k('?'));
    assert!(app.help);
    let screen = screen_of(&render(&app, 140, 40, false));
    assert!(screen.contains("Minifactory view"), "{screen}");
    // Any key closes it and does nothing else: the page stays.
    app.press(k('4'));
    assert!(!app.help);
    assert_eq!(app.page, super::pages::Page::Inbox);
}

/// The keys that put the selection on `id` on the list of Missions.
fn goto_list(f: &Fixture, id: &str) -> Vec<crossterm::event::KeyEvent> {
    let snapshot = read(&f.store, f.now).expect("reads");
    let at = missions(&snapshot, f.now)
        .iter()
        .flatten()
        .position(|card| card.id == id)
        .expect(id);
    let mut keys = page_keys('4', true);
    keys.extend(std::iter::repeat_n(key(KeyCode::Down), at));
    keys
}

#[test]
fn the_mission_acts_work_from_missions_in_both_layouts_with_the_line_of_the_command() {
    // (mission, the keys of the act, the act it equals, its result line, the state after)
    let cases: [(&str, &str, Act, &str, MissionState); 5] = [
        (
            "MIS-0005",
            "v",
            Act::Ready {
                id: "MIS-0005".to_owned(),
            },
            "mission MIS-0005 ready Draft one",
            MissionState::Ready,
        ),
        (
            "MIS-0003",
            "u",
            Act::Release {
                id: "MIS-0003".to_owned(),
            },
            "mission MIS-0003 ",
            MissionState::Running,
        ),
        (
            "MIS-0007",
            "d",
            Act::Resolve {
                id: "MIS-0007".to_owned(),
                resolution: minifactory_model::Resolution::Done,
            },
            "mission MIS-0007 done In problem",
            MissionState::Done,
        ),
        (
            "MIS-0007",
            "x",
            Act::Resolve {
                id: "MIS-0007".to_owned(),
                resolution: minifactory_model::Resolution::Abandoned,
            },
            "mission MIS-0007 abandoned In problem",
            MissionState::Abandoned,
        ),
        (
            "MIS-0008",
            "h",
            Act::Hold {
                id: "MIS-0008".to_owned(),
                reason: "no budget".to_owned(),
            },
            "mission MIS-0008 held no budget",
            MissionState::Held,
        ),
    ];
    for list in [false, true] {
        for (id, act_key, act, result, after) in &cases {
            let f = acting();
            let mut go = if list {
                goto_list(&f, id)
            } else {
                goto(&f, Section::Queued, id)
            };
            go.extend(typed(act_key));
            if *act_key == "h" {
                go.extend(typed("no budget"));
                go.push(key(KeyCode::Enter));
            }
            // The confirmation is the command and the way out, on the last row.
            let before = refs(&f);
            let asked = play(&f, go.clone());
            let last = asked.lines().last().expect("a line");
            assert_eq!(
                last.trim_end(),
                format!("{}  [y] run, any other key cancels", act.command()),
                "{id} {act_key} list {list}"
            );
            assert_eq!(refs(&f), before, "showing the confirmation writes nothing");
            let done = play(&f, with_y(go));
            // The result is the first line of the panel the act's command titles.
            let panel = panel_of(&done, &act.command()).unwrap_or_default();
            assert!(
                panel.first().is_some_and(|line| line.starts_with(result)),
                "{id} {act_key} list {list}:\n{done}"
            );
            let number = id[4..].parse::<u32>().expect("a number");
            if *act_key == "u" {
                assert_ne!(state_of(&f, number), MissionState::Held);
            } else {
                assert_eq!(state_of(&f, number), *after, "{id} {act_key} list {list}");
            }
        }
    }
}

#[test]
fn read_only_binds_no_act_key_on_any_of_the_four_pages_and_the_key_line_says_so() {
    let f = acting();
    let before = refs(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut plays = Vec::new();
    // Home selects the first row of what waits; Inbox and Missions, every row.
    plays.push(("Home", typed("1")));
    plays.push(("Sessions", typed("5")));
    for row in super::pages::inbox(&snapshot, f.now) {
        plays.push(("Inbox", goto(&f, Section::Waiting, &row.id)));
    }
    for card in missions(&snapshot, f.now).iter().flatten() {
        plays.push(("Missions board", goto(&f, Section::Queued, &card.id)));
        plays.push(("Missions list", goto_list(&f, &card.id)));
    }
    assert!(!sessions(&snapshot, f.now).iter().all(Vec::is_empty));
    for (name, go) in plays {
        for c in ACT_KEYS.chars() {
            let keys = cat(vec![go.clone(), typed(&c.to_string())]);
            let screen = play_as(&f, Actor::Human, true, keys.clone());
            assert!(!prompt_shown(&screen), "{name} {c}:\n{screen}");
            assert!(
                screen
                    .lines()
                    .last()
                    .is_some_and(|line| line.contains("read-only")),
                "{name} {c}:\n{screen}"
            );
            // `y` after it carries nothing either.
            play_as(&f, Actor::Human, true, with_y(keys));
        }
    }
    assert_eq!(refs(&f), before, "read-only writes nothing");
}

#[test]
fn a_draft_initiative_and_a_non_blocking_question_are_inbox_rows_with_no_act_but_the_questions() {
    let f = seeded();
    f.initiative("Typed notes", vec![]);
    let free = f.ask_free(
        MissionId::new(2),
        minifactory_model::SessionId::new(1),
        "Later?",
    );
    let before = refs(&f);
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Waiting, "INI-0001"));
    assert!(app.keys().is_empty(), "{:?}", app.keys());
    for c in ['v', 'x', 'h', 'u', 'd'] {
        assert_eq!(app.press(k(c)), Flow::Continue);
        assert!(matches!(app.mode, Mode::Browse), "{c}");
    }
    assert_eq!(refs(&f), before);
    // The question that blocks nothing offers the answer, as any open question does.
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Waiting, &free.to_string()));
    assert_eq!(app.keys(), [('a', "answer")]);
    // Home selects from the same rows.
    let mut app = app_of(&f);
    assert_eq!(app.selected().as_deref(), Some("QST-0001"));
    app.press(k('1'));
    assert_eq!(app.keys(), [('a', "answer")]);
}

// ---- fix round 1: the corner facts, and the differences from the prototype ----

/// The lines of a screen drawn at `width` x `height`, with colour on.
fn lines_at(app: &App, width: u16, height: u16) -> Vec<String> {
    screen_of(&render(app, width, height, true))
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns() {
    let f = acting();
    let snapshot = read(&f.store, f.now).expect("reads");
    let cards: Vec<_> = missions(&snapshot, f.now).into_iter().flatten().collect();
    // A queued mission, a live duration, a round, and the head of a merge are all there.
    let with_fact: Vec<&str> = cards
        .iter()
        .filter(|card| !card.corner.is_empty())
        .map(|card| card.corner.as_str())
        .collect();
    for kind in ["queued ", "m00s", "round ", ""] {
        assert!(
            with_fact.iter().any(|fact| fact.contains(kind)),
            "{kind:?} in {with_fact:?}"
        );
    }
    assert!(
        cards
            .iter()
            .any(|card| card.state == MissionState::Done && !card.corner.is_empty()),
        "a merged mission has its head"
    );
    for width in [120, 140] {
        let mut app = app_of(&f);
        press_all(&mut app, typed("4"));
        let lines = lines_at(&app, width, 40);
        for card in cards.iter().filter(|card| !card.corner.is_empty()) {
            let title: String = card.title.chars().take(8).collect();
            let glyph =
                super::pages::mission_glyph(card.state).glyph(super::icons::IconSet::Unicode);
            // The card's second inner row holds the glyph and the title; the first, the fact.
            let found = lines.iter().enumerate().any(|(y, line)| {
                y > 0
                    && line.contains(&format!("{glyph} {title}"))
                    && lines[y - 1].contains(&card.corner)
            });
            assert!(
                found,
                "{} {:?} at {width}:\n{}",
                card.id,
                card.corner,
                lines.join("\n")
            );
        }
    }
}

#[test]
fn home_is_centred_as_the_prototypes_home_and_its_needs_card_gives_short_facts() {
    let f = acting();
    // No forge, so the blank row above the counts is blank.
    let app = app_of(&f).with_look(Look {
        backdrop: false,
        ..Look::still()
    });
    let lines = lines_at(&app, 140, 40);
    let snapshot = read(&f.store, f.now).expect("reads");
    let (n, m) = (
        super::pages::inbox(&snapshot, f.now).len(),
        super::pages::running_now(&snapshot, f.now).len(),
    );
    // view_home: block = name + gap + line + gap + counts + gap + (n+4) + gap + (m+4);
    // y = max(1, (h - block) / 2). At 140 columns the name has the three-row face, so the
    // counts come six rows under the top of the block.
    let window = 40 - 1 - 2;
    let block = n + m + 11 + 6;
    let top = std::cmp::max(1, (window - block) / 2) + 1 + 6;
    assert!(
        lines[top].contains("need you"),
        "row {top}:\n{}",
        lines.join("\n")
    );
    let content = |line: &str| {
        line.chars()
            .skip(usize::from(sidebar_width(140)) + 1)
            .collect::<String>()
    };
    assert!(
        content(&lines[top - 1])
            .trim_matches(|c| c == '│' || c == ' ')
            .is_empty()
    );
    // The card's right column is a short fact, whole: the mission of a question, `proposed`,
    // `draft to validate`, `held: ` and its reason.
    let screen = lines.join("\n");
    for fact in [
        "MIS-0003",
        "proposed",
        "draft to validate",
        "held: reviewer stopped",
    ] {
        assert!(screen.contains(fact), "{fact}:\n{screen}");
    }
    assert!(!screen.contains("waits for"), "{screen}");
}

#[test]
fn the_title_aligns_with_the_rows_and_a_blank_row_follows_the_rule() {
    let f = acting();
    for (name, keys, tabs) in [
        ("Inbox", page_keys('2', false), false),
        ("Missions", page_keys('4', false), true),
        ("Missions", page_keys('4', true), true),
        ("Sessions", page_keys('5', false), true),
        ("Sessions", page_keys('5', true), true),
    ] {
        let mut app = app_of(&f);
        press_all(&mut app, keys);
        let lines = lines_at(&app, 140, 40);
        let at = |line: &str, word: &str| line.find(word).map(|byte| line[..byte].chars().count());
        let title = at(&lines[1], name).expect("the title bar");
        // The rule is on row 2, a blank row under it, and under that the first row or head;
        // a page with views has its tabs there, then a blank row, then the first row or head.
        assert!(lines[2].contains('├'), "{name}");
        let blank = |line: &str| {
            line.chars()
                .skip(23)
                .collect::<String>()
                .trim_matches(|c| c == '│' || c == ' ')
                .is_empty()
        };
        assert!(blank(&lines[3]), "{name}: {}", lines[3]);
        let row = if tabs {
            assert!(lines[4].contains(" All "), "{name}: {}", lines[4]);
            assert!(blank(&lines[5]), "{name}: {}", lines[5]);
            &lines[6]
        } else {
            &lines[4]
        };
        assert!(
            row.chars().skip(23).any(|c| c != ' ' && c != '│'),
            "{name}: {row}"
        );
        // Rows and heads start two cells in, as the title does.
        let content = row
            .chars()
            .skip(usize::from(sidebar_width(140)) + 1)
            .position(|c| c != ' ')
            .expect("a glyph")
            + usize::from(sidebar_width(140))
            + 1;
        assert_eq!(title, content, "{name}: {}\n{row}", lines[1]);
    }
}

#[test]
fn a_pill_has_the_grey_cell_behind_it_and_none_without_colour() {
    let f = acting();
    let mut app = app_of(&f);
    press_all(&mut app, page_keys('4', true));
    let on = render(&app, 200, 50, true);
    let off = render(&app, 200, 50, false);
    let find = |terminal: &Terminal<TestBackend>, row: &str, word: &str| {
        let screen = screen_of(terminal);
        let (y, line) = screen
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(row) && line.contains(word))
            .unwrap_or_else(|| panic!("{row} {word}:\n{screen}"));
        let x = line[..line.find(word).expect(word)].chars().count();
        (
            u16::try_from(x).expect("small"),
            u16::try_from(y).expect("small"),
        )
    };
    let bg = |terminal: &Terminal<TestBackend>, x: u16, y: u16| {
        // A cell nobody painted reads as the terminal's own background.
        terminal.backend().buffer()[(x, y)]
            .style()
            .bg
            .filter(|colour| *colour != Color::Reset)
    };
    let (x, y) = find(&on, "MIS-0007", "round 3");
    let pill = Some(Color::Indexed(236));
    // The text, the padding after it and the dot before it are on the grey cell; the gap is not.
    assert_eq!(bg(&on, x, y), pill);
    assert_eq!(bg(&on, x + 6, y), pill, "the last letter");
    assert_eq!(bg(&on, x + 7, y), pill, "the padding after");
    assert_eq!(bg(&on, x - 2, y), pill, "the dot");
    assert_eq!(bg(&on, x - 4, y), None, "the gap between two pills");
    assert_ne!(bg(&on, x - 3, y), None, "its own padding before the dot");
    let (x, y) = find(&off, "MIS-0007", "round 3");
    assert_eq!(bg(&off, x, y), None);
}

#[test]
fn a_waiting_session_card_says_which_question_it_waits_on_and_a_card_counts_its_milestones() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let (mission, _) = f.mission("Ask first", 3);
    f.declare(mission, vec![Declaration::Validate]);
    let session = f.session(
        mission,
        minifactory_model::Role::Coder,
        "laptop",
        now - 100,
        &[minifactory_model::SessionEvent::Ended {
            at: minifactory_model::Timestamp::from_unix_seconds(now - 10),
            how: minifactory_model::Ending::Waiting,
        }],
    );
    let question = f.ask(mission, session, "Which parser?");
    let (done, milestones) = f.mission("Half way", 2);
    f.declare(
        done,
        vec![
            Declaration::Validate,
            Declaration::Milestone(minifactory_model::MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    let mut app = app_of(&f);
    press_all(&mut app, typed("5"));
    let screen = lines_at(&app, 170, 40).join("\n");
    assert!(screen.contains(&format!("on {question}")), "{screen}");
    // The cards of Missions: done over total, none on a done mission.
    let mut app = app_of(&f);
    press_all(&mut app, typed("4"));
    let screen = lines_at(&app, 170, 40).join("\n");
    assert!(screen.contains("0/3"), "{screen}");
    assert!(screen.contains("0/2"), "{screen}");
}

#[test]
fn the_key_line_has_the_prototypes_order_and_three_spaces_between_hints() {
    let f = acting();
    let mut app = app_of(&f);
    press_all(&mut app, typed("5"));
    let last = lines_at(&app, 140, 40).pop().expect("a line");
    assert_eq!(
        last.trim(),
        "1-9 pages   , settings   Tab sidebar   ↑↓←→ move   ⏎ open   t list/board   ? help   q quit"
    );
    // The keys of the selected item come first, then the same order.
    let mut app = app_of(&f);
    press_all(&mut app, typed("2"));
    let last = lines_at(&app, 140, 40).pop().expect("a line");
    assert_eq!(
        last.trim(),
        "a answer   next minifactory answer QST-0001 <text>   1-9 pages   , settings   Tab sidebar   ↑↓←→ move   q quit"
    );
}

// MIS-0120 milestone 4: the merge round on the card's foot and the row's pills.

#[test]
fn a_mission_with_a_merge_round_says_so_on_its_card_foot_and_as_a_pill_on_its_row() {
    let f = super::pages_tests::with_a_merge_round();
    for list in [false, true] {
        let mut app = app_of(&f);
        press_all(&mut app, page_keys('4', list));
        let lines = lines_at(&app, 170, 40);
        let rows: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains("merge round"))
            .map(|(y, _)| y)
            .collect();
        assert_eq!(rows.len(), 1, "list {list}:\n{}", lines.join("\n"));
        let at = rows[0];
        assert!(lines[at].contains("merge round 1"), "{}", lines[at]);
        if list {
            // The pill is on the row of the mission, after its `round` pill.
            assert!(lines[at].contains("Conflicted"), "{}", lines[at]);
        } else {
            // On the foot of the card, two rows under its title.
            assert!(lines[at - 2].contains("Conflicted"), "{}", lines[at - 2]);
        }
    }
}

#[test]
fn a_mission_with_no_merge_round_shows_no_merge_round_on_board_or_list() {
    let f = acting();
    for list in [false, true] {
        let mut app = app_of(&f);
        press_all(&mut app, page_keys('4', list));
        let screen = screen_of(&render(&app, 170, 40, false));
        assert!(!screen.contains("merge round"), "list {list}:\n{screen}");
    }
}
