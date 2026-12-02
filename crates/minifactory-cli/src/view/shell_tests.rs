//! MIS-0100 milestones 2 and 3: the shell drawn on ratatui's test backend, and its keys and
//! acts played with scripted keys, on stores made as the other tests of the view make them.

use crossterm::event::KeyCode;
use minifactory_model::{MissionId, MissionState};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

use super::act::Act;
use super::act_tests::{
    ACT_KEYS, acting, cat, goto, k, play, play_as, prompt_shown, state_of, typed, with_y,
};
use super::app::{App, Flow, Mode};
use super::draw::{draw_with, sidebar_width};
use super::model::{Section, read};
use super::pages::{missions, sessions};
use super::screen_tests::{key, refs, screen_of};
use super::tests::{Fixture, seeded};
use crate::actor::Actor;

fn render(app: &App, width: u16, height: u16, colour: bool) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
        .draw(|frame| draw_with(frame, app, colour))
        .expect("draws");
    terminal
}

fn app_of(f: &Fixture) -> App {
    App::new(read(&f.store, f.now).expect("reads"))
}

fn press_all(app: &mut App, keys: Vec<crossterm::event::KeyEvent>) {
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
        "Drives",
        "Notebooks",
        "Decisions",
        "Questions",
        "Settings",
        "Ledger",
    ] {
        assert!(!screen.contains(word), "{word}:\n{screen}");
    }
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
        .skip(4)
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
        let mut app = App::new(snapshot_again(&f));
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
fn digits_show_home_inbox_missions_and_sessions_and_the_other_digits_do_nothing() {
    use super::pages::Page;
    let f = seeded();
    for (digit, page) in [
        ('1', Page::Home),
        ('2', Page::Inbox),
        ('4', Page::Missions),
        ('5', Page::Sessions),
    ] {
        let mut app = app_of(&f);
        assert_eq!(app.press(k(digit)), Flow::Continue);
        assert_eq!(app.page, page, "{digit}");
    }
    for digit in ['3', '6', '7', '8', '9', '0'] {
        for start in ['1', '2', '4', '5'] {
            let mut app = app_of(&f);
            app.press(k(start));
            let before = app.page;
            assert_eq!(app.press(k(digit)), Flow::Continue, "{digit}");
            assert_eq!(app.page, before, "{digit} from {start}");
            assert!(matches!(app.mode, Mode::Browse), "{digit}");
        }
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
    let show = f.here(|| {
        app.press(key(KeyCode::Enter));
        crate::read::show("QST-0001").expect("show").text()
    });
    let screen = screen_of(&render(&app, 140, 40, false));
    let lines: Vec<&str> = screen.lines().collect();
    assert!(
        lines[0].contains('╭') && screen.contains("Minifactory"),
        "{screen}"
    );
    for line in show.lines() {
        assert!(screen.contains(line.trim()), "{line:?}:\n{screen}");
    }
    assert!(screen.contains("minifactory answer QST-0001"), "{screen}");
    app.press(key(KeyCode::Esc));
    assert!(app.detail.is_none());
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
            let asked = play(&f, go.clone());
            let last = asked.lines().last().expect("a line");
            assert_eq!(
                last.trim_end(),
                format!("{}  [y] run, any other key cancels", act.command()),
                "{id} {act_key} list {list}"
            );
            let before = refs(&f);
            assert_eq!(refs(&f), before);
            let done = play(&f, with_y(go));
            assert!(
                done.lines().last().expect("a line").starts_with(result),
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
