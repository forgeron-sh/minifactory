//! MIS-0105 milestone 2: Home drawn, on ratatui's test backend.

use std::time::Duration;

use crossterm::event::KeyCode;
use minifactory_model::{Declaration, MilestoneEvent, Role, SessionEvent, Timestamp};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::act::Act;
use super::act_tests::k;
use super::app::App;
use super::draw::{draw_with, sidebar_width};
use super::icons::IconSet;
use super::look::Look;
use super::model::read;
use super::pages::{inbox, running_now};
use super::screen_tests::{key, refs, screen_of};
use super::tests::{Fixture, seeded};
use super::ticket::Kind;

const RAMP: &str = "█▓▒░·#%+:.";
const TAGLINE: &str = "software built by agents, decided by you";

fn app(look: Look) -> App {
    let f = seeded();
    App::new(read(&f.store, f.now).expect("reads")).with_look(look)
}

fn look(motion: bool, backdrop: bool) -> Look {
    Look {
        motion,
        backdrop,
        ..Look::still()
    }
}

fn render(app: &App, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
        .draw(|frame| draw_with(frame, app, true))
        .expect("draws");
    terminal
}

/// The content frame of a terminal `width` by `height`, as the shell lays it out.
fn window(width: u16, height: u16) -> Rect {
    let nw = sidebar_width(width);
    Rect::new(nw + 2, 2, width - nw - 1 - 4, height - 1 - 2)
}

fn row_text(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

/// The frame of the card titled `title`: from its top border to its bottom border.
fn card(buffer: &Buffer, win: Rect, title: &str) -> Rect {
    let top = (win.y..win.y + win.height)
        .find(|y| row_text(buffer, *y).contains(&format!(" {title} ")))
        .expect("the card's title");
    let text = row_text(buffer, top);
    let left = text
        .chars()
        .position(|c| c == '╭')
        .and_then(|p| u16::try_from(p).ok())
        .expect("its corner");
    let bottom = (top + 1..win.y + win.height)
        .find(|y| buffer[(left, *y)].symbol() == "╰")
        .expect("its bottom border");
    let right = (left + 1..win.x + win.width)
        .find(|x| buffer[(*x, top)].symbol() == "╮")
        .expect("its right corner");
    Rect::new(left, top, right - left + 1, bottom - top + 1)
}

fn ramp_cells(buffer: &Buffer, area: Rect) -> usize {
    let mut n = 0;
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if RAMP.contains(buffer[(x, y)].symbol()) {
                n += 1;
            }
        }
    }
    n
}

fn counts_row(buffer: &Buffer, win: Rect) -> u16 {
    (win.y..win.y + win.height)
        .find(|y| row_text(buffer, *y).contains(" need you"))
        .expect("the counts line")
}

#[test]
fn the_cards_hold_no_forge_character_and_are_the_same_with_the_forge_off() {
    for (width, height) in [(200, 50), (120, 40)] {
        let on = render(&app(look(false, true)), width, height);
        let off = render(&app(look(false, false)), width, height);
        let (on, off) = (on.backend().buffer(), off.backend().buffer());
        let win = window(width, height);
        // The forge is there at all.
        assert!(ramp_cells(on, win) > 300, "{width}x{height}");
        for title in ["Needs you", "Running now"] {
            let area = card(on, win, title);
            assert_eq!(card(off, win, title), area, "{title}");
            for y in area.y..area.y + area.height {
                for x in area.x..area.x + area.width {
                    assert_eq!(
                        on[(x, y)].symbol(),
                        off[(x, y)].symbol(),
                        "{title} at {x},{y} of {width}x{height}"
                    );
                }
            }
            // The blocks of the ramp are never text of a card.
            let blocks = (area.y..area.y + area.height)
                .flat_map(|y| (area.x..area.x + area.width).map(move |x| (x, y)))
                .filter(|(x, y)| "█▓▒░".contains(on[(*x, *y)].symbol()))
                .count();
            assert_eq!(blocks, 0, "{title}");
        }
    }
}

#[test]
fn with_the_forge_off_no_ramp_character_is_outside_the_name_the_line_the_counts_and_the_cards() {
    for (width, height) in [(200, 50), (120, 40)] {
        let terminal = render(&app(look(true, false)), width, height);
        let buffer = terminal.backend().buffer();
        let win = window(width, height);
        let needs = card(buffer, win, "Needs you");
        let running = card(buffer, win, "Running now");
        let counts = counts_row(buffer, win);
        for y in win.y..win.y + win.height {
            for x in win.x..win.x + win.width {
                let inside =
                    |r: Rect| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
                // The name, the line and the counts sit above the first card.
                if inside(needs) || inside(running) || y <= counts {
                    continue;
                }
                assert!(
                    !RAMP.contains(buffer[(x, y)].symbol()),
                    "{:?} at {x},{y} of {width}x{height}",
                    buffer[(x, y)].symbol()
                );
            }
        }
    }
}

#[test]
fn the_name_the_line_and_the_counts_are_centred_with_the_forge_kept_off_their_sides() {
    for (width, height, name_rows) in [(200, 50, 5), (120, 40, 3)] {
        let terminal = render(&app(look(false, true)), width, height);
        let buffer = terminal.backend().buffer();
        let win = window(width, height);
        let needs = card(buffer, win, "Needs you");
        let counts = counts_row(buffer, win);
        let line = (win.y..counts)
            .find(|y| row_text(buffer, *y).contains(TAGLINE))
            .expect("the line");
        // The name is the rows above the line, with a blank row between.
        assert!(line - win.y > name_rows);
        let name_top = line - 1 - name_rows;
        for y in name_top..name_top + name_rows {
            assert!(
                row_text(buffer, y).chars().any(|c| "█▀▄".contains(c)),
                "row {y} of the name at {width}x{height}"
            );
        }
        // Centred in the content frame, within a cell.
        let cells: Vec<u16> = (win.x..win.x + win.width)
            .filter(|x| {
                buffer[(*x, line)].symbol() != " " && TAGLINE.contains(buffer[(*x, line)].symbol())
            })
            .collect();
        let start = row_text(buffer, line).find(TAGLINE).expect("line");
        let start = u16::try_from(row_text(buffer, line)[..start].chars().count()).expect("fits");
        let end = start + u16::try_from(TAGLINE.len()).expect("fits");
        assert!(!cells.is_empty());
        let (left, right) = (start - win.x, win.x + win.width - end);
        assert!(left.abs_diff(right) <= 1, "{left} {right}");
        // Two clear cells each side of the line and of the counts.
        for y in [line, counts] {
            let text: Vec<&str> = (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect();
            let used: Vec<usize> = (win.x..win.x + win.width)
                .filter(|x| {
                    let s = text.get(usize::from(*x)).copied().unwrap_or(" ");
                    s != " " && !RAMP.contains(s)
                })
                .map(usize::from)
                .collect();
            let (a, b) = (
                *used.first().expect("text") - 2,
                *used.last().expect("text") + 2,
            );
            for x in [a, a + 1, b - 1, b] {
                assert_eq!(
                    text.get(x).copied(),
                    Some(" "),
                    "row {y} column {x} at {width}x{height}"
                );
            }
        }
        assert!(needs.y > counts);
    }
}

#[test]
fn the_name_has_the_large_face_from_110_columns_of_content_and_the_half_blocks_under() {
    let wide = render(&app(look(false, false)), 200, 50);
    let screen = screen_of(&wide);
    assert!(screen.contains("██      ██"), "{screen}");
    let narrow = render(&app(look(false, false)), 120, 40);
    let screen = screen_of(&narrow);
    assert!(screen.contains("█▀▄▀█ █ █▄  █"), "{screen}");
    assert!(!screen.contains("██      ██"));
}

#[test]
fn in_ascii_the_name_is_the_spaced_letters_and_the_forge_is_plain_characters() {
    let mut l = look(false, true);
    l.icons = IconSet::Ascii;
    let terminal = render(&app(l), 200, 50);
    let screen = screen_of(&terminal);
    assert!(screen.contains("M I N I F A C T O R Y"), "{screen}");
    assert!(screen.contains(TAGLINE));
    assert!(
        screen.chars().all(|c| c.is_ascii() || c == '\n'),
        "{screen}"
    );
    assert!(screen.contains('#') || screen.contains('%'));
}

#[test]
fn when_the_block_does_not_fit_the_line_and_the_blank_rows_go() {
    let tall = screen_of(&render(&app(look(false, false)), 120, 40));
    assert!(tall.contains(TAGLINE));
    let short = screen_of(&render(&app(look(false, false)), 120, 24));
    assert!(!short.contains(TAGLINE), "{short}");
    assert!(short.contains("M I N I F A C T O R Y"), "{short}");
    assert!(short.contains(" need you"), "{short}");
    assert!(short.contains("Needs you"), "{short}");
}

#[test]
fn with_motion_off_the_screen_is_frozen_and_with_motion_on_it_moves() {
    // One app, so the project's name in the sidebar is the same in every frame.
    let mut shown = app(look(false, true));
    let first = render(&shown, 200, 50);
    shown.clock = Duration::from_secs(7);
    assert_eq!(
        first.backend().buffer(),
        render(&shown, 200, 50).backend().buffer()
    );
    shown.look.motion = true;
    shown.clock = Duration::ZERO;
    let before = render(&shown, 200, 50);
    shown.clock = Duration::from_millis(3300);
    let after = render(&shown, 200, 50);
    assert_ne!(before.backend().buffer(), after.backend().buffer());
    // The same moment gives the same screen.
    assert_eq!(
        after.backend().buffer(),
        render(&shown, 200, 50).backend().buffer()
    );
}

/// Home with every count on two digits: fourteen to wait, twelve to run and queue, thirteen done and
/// twelve abandoned.
fn crowded() -> App {
    use minifactory_model::{Mission, MissionId, MissionSnapshot};
    let mut app = app(look(false, false));
    let snapshot = &mut app.snapshot;
    for n in 0..12 {
        snapshot.orphans.push(MissionSnapshot::new(Mission::new(
            MissionId::new(100 + n),
            "orphan",
        )));
    }
    let session = snapshot.running.first().cloned().expect("a live session");
    while snapshot.running.len() < 12 {
        snapshot.running.push(session.clone());
    }
    let queued = snapshot.queued.first().cloned().expect("a queued mission");
    while snapshot.queued.len() < 12 {
        snapshot.queued.push(queued.clone());
    }
    snapshot.done_total = 25;
    snapshot.abandoned_total = 12;
    app
}

fn counts_text(app: &App, width: u16, height: u16) -> String {
    let terminal = render(app, width, height);
    let buffer = terminal.backend().buffer();
    row_text(buffer, counts_row(buffer, window(width, height)))
}

#[test]
fn home_counts_done_and_abandoned_apart_and_leaves_abandoned_out_when_there_is_none() {
    let screen = screen_of(&render(&app(look(false, false)), 140, 40));
    let counts = screen
        .lines()
        .find(|line| line.contains(" need you"))
        .expect("the counts line");
    assert!(counts.contains("● 1 done"), "{counts}");
    assert!(!counts.contains("abandoned"), "{counts}");
    assert!(!counts.contains('⊘'), "{counts}");
}

#[test]
fn with_every_count_on_two_digits_the_five_counts_keep_four_spaces_when_they_fit() {
    let text = counts_text(&crowded(), 140, 40);
    for count in ["◆ 14 need you    ◍ 12 running    ○ 12 queued    ● 13 done    ⊘ 12 abandoned"]
    {
        assert!(text.contains(count), "{text}");
    }
}

#[test]
fn when_the_counts_are_wider_than_the_window_the_gaps_narrow_to_two_spaces() {
    let text = counts_text(&crowded(), 100, 30);
    assert!(
        text.contains("◆ 14 need you  ◍ 12 running  ○ 12 queued  ● 13 done  ⊘ 12 abandoned"),
        "{text}"
    );
}

#[test]
fn when_still_wider_counts_are_left_out_from_the_right_whole_and_never_cut() {
    // 80x24: the window is 53 cells, and the five counts need 67 with two spaces.
    let text = counts_text(&crowded(), 80, 24);
    assert!(
        text.contains("◆ 14 need you  ◍ 12 running  ○ 12 queued  ● 13 done"),
        "{text}"
    );
    assert!(!text.contains('⊘'), "{text}");
    assert!(!text.contains("aband"), "{text}");
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

/// The seeded store with a steward session running: three rows of "Running now", the
/// steward's after the two sessions of the missions.
fn with_a_steward() -> (Fixture, App) {
    let f = seeded();
    let now = f.now.as_unix_seconds();
    f.steward_session(now - 90, &[SessionEvent::Heartbeat { at: at(now - 5) }]);
    let app = App::new(read(&f.store, f.now).expect("reads")).with_look(look(false, false));
    (f, app)
}

/// The ids of the rows of "Needs you", then of "Running now".
fn rows_of(app: &App) -> (Vec<String>, Vec<String>) {
    let now = app.now();
    (
        inbox(&app.snapshot, now)
            .into_iter()
            .map(|r| r.id)
            .collect(),
        running_now(&app.snapshot, now)
            .into_iter()
            .map(|r| r.id)
            .collect(),
    )
}

fn down(app: &mut App) {
    app.press(key(KeyCode::Down));
}

fn up(app: &mut App) {
    app.press(key(KeyCode::Up));
}

/// The colour of the top-left corner of the card titled `title`.
fn border_of(app: &App, title: &str) -> ratatui::style::Color {
    let (width, height) = (200, 60);
    let terminal = render(app, width, height);
    let buffer = terminal.backend().buffer();
    let area = card(buffer, window(width, height), title);
    buffer[(area.x, area.y)].fg
}

#[test]
fn down_from_the_last_needs_you_row_selects_the_first_running_now_row_and_up_goes_back() {
    let (_f, mut app) = with_a_steward();
    let (needs, live) = rows_of(&app);
    assert!(!needs.is_empty(), "the fixture has rows that wait");
    assert_eq!(live.len(), 3, "{live:?}");
    let all: Vec<&String> = needs.iter().chain(&live).collect();
    for id in &all {
        assert_eq!(app.selected().as_ref(), Some(*id));
        down(&mut app);
    }
    // Down past the last row stays on it.
    assert_eq!(app.selected().as_ref(), all.last().copied());
    for id in all.iter().rev() {
        assert_eq!(app.selected().as_ref(), Some(*id));
        up(&mut app);
    }
    assert_eq!(app.selected().as_ref(), Some(&needs[0]));
}

#[test]
fn the_card_that_holds_the_selection_has_the_accent_border() {
    let (_f, mut app) = with_a_steward();
    let (needs, _) = rows_of(&app);
    let (on_needs, off_running) = (border_of(&app, "Needs you"), border_of(&app, "Running now"));
    assert_ne!(on_needs, off_running, "the two borders differ");
    for _ in 0..needs.len() {
        down(&mut app);
    }
    // The selection is now on the first "Running now" row: the borders swap.
    assert_eq!(border_of(&app, "Running now"), on_needs);
    assert_eq!(border_of(&app, "Needs you"), off_running);
    up(&mut app);
    assert_eq!(border_of(&app, "Needs you"), on_needs);
    assert_eq!(border_of(&app, "Running now"), off_running);
}

/// A running mission with a live coder session and nothing that waits.
fn only_running() -> (Fixture, App, String) {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let (id, milestones) = f.mission("Coder at work", 1);
    f.declare(
        id,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    let session = f.session(
        id,
        Role::Coder,
        "laptop",
        now - 60,
        &[SessionEvent::Heartbeat { at: at(now - 5) }],
    );
    let app = App::new(read(&f.store, f.now).expect("reads")).with_look(look(false, false));
    (f, app, session.to_string())
}

#[test]
fn with_no_needs_you_row_the_first_running_now_row_is_selected_first_and_enter_opens_it() {
    let (_f, mut app, session) = only_running();
    assert!(inbox(&app.snapshot, app.now()).is_empty());
    assert_eq!(app.selected(), Some(session.clone()));
    app.press(key(KeyCode::Enter));
    let ticket = app.tickets.last().expect("a ticket");
    assert_eq!(
        (ticket.kind, ticket.id.as_str()),
        (Kind::Session, session.as_str())
    );
    assert_eq!(app.tickets.len(), 1);
}

#[test]
fn enter_on_a_running_now_row_opens_the_ticket_of_its_session_the_steward_s_included() {
    let (_f, app) = with_a_steward();
    let (needs, live) = rows_of(&app);
    for (at, id) in live.iter().enumerate() {
        let mut app = with_a_steward().1;
        for _ in 0..needs.len() + at {
            down(&mut app);
        }
        app.press(key(KeyCode::Enter));
        let ticket = app.tickets.last().unwrap_or_else(|| panic!("{id}"));
        assert_eq!((ticket.kind, &ticket.id), (Kind::Session, id));
        // Esc goes back to Home, the selection where it was.
        app.press(key(KeyCode::Esc));
        assert!(app.tickets.is_empty());
        assert_eq!(app.selected().as_ref(), Some(id));
    }
    // The last row is the steward's: a session with no mission.
    assert!(live.last().is_some_and(|id| id.starts_with("SES-")));
}

#[test]
fn no_act_key_is_bound_on_a_running_now_row_and_the_store_stays_as_it_was() {
    let (f, app) = with_a_steward();
    let (needs, live) = rows_of(&app);
    let before = refs(&f);
    for (at, id) in live.iter().enumerate() {
        let mut app = with_a_steward().1;
        for _ in 0..needs.len() + at {
            down(&mut app);
        }
        assert!(app.keys().is_empty(), "{id}: {:?}", app.keys());
        for act in ['v', 'x', 'a', 'h', 'u', 'd'] {
            app.press(k(act));
            assert!(
                matches!(app.mode, super::app::Mode::Browse),
                "{act} on {id}"
            );
            assert!(app.tickets.is_empty(), "{act} on {id}");
        }
        // Not even a `y` has an act to carry out.
        assert_eq!(app.press(k('y')), super::app::Flow::Continue);
    }
    assert_eq!(refs(&f), before);
}

#[test]
fn after_a_reread_with_fewer_rows_the_selection_is_on_a_row_that_exists() {
    let (f, mut app) = with_a_steward();
    let (needs, live) = rows_of(&app);
    for _ in 0..needs.len() + live.len() {
        down(&mut app);
    }
    assert_eq!(app.selected().as_ref(), live.last());
    // The steward's session ends: its row goes.
    let steward = live.last().expect("the steward's").clone();
    let id: minifactory_model::SessionId = steward.parse().expect("an id");
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let entry = f
        .store
        .read::<minifactory_model::Session>(id)
        .expect("reads")
        .expect("exists");
    f.store
        .append::<minifactory_model::Session>(
            id,
            Some(entry.head),
            &minifactory_store::Record::Event(SessionEvent::Ended {
                at: f.now,
                how: minifactory_model::Ending::Exited { code: 0 },
            }),
            human,
        )
        .expect("ended");
    app.refresh(read(&f.store, f.now).expect("reads"));
    let (_, now_live) = rows_of(&app);
    assert_eq!(now_live.len(), live.len() - 1);
    assert_eq!(app.selected().as_ref(), now_live.last());
    // A row of "Needs you" goes while the selection is on the last row of "Running now":
    // the question is answered, so its row goes.
    let (f, mut app) = with_a_steward();
    let (needs, live) = rows_of(&app);
    for _ in 0..needs.len() + live.len() {
        down(&mut app);
    }
    let question = needs
        .iter()
        .find(|id| id.starts_with("QST-"))
        .expect("a question waits")
        .clone();
    Act::Answer {
        id: question,
        text: "yes".to_owned(),
    }
    .run(&f.store, crate::actor::Actor::Human)
    .expect("answered");
    app.refresh(read(&f.store, f.now).expect("reads"));
    let (now_needs, now_live) = rows_of(&app);
    assert!(now_needs.len() < needs.len(), "{now_needs:?} {needs:?}");
    assert_eq!(now_live, live);
    assert_eq!(app.selected().as_ref(), now_live.last());
}

#[test]
fn a_running_now_row_below_the_card_scrolls_into_view_and_the_card_says_how_many_are_below() {
    let f = seeded();
    let now = f.now.as_unix_seconds();
    let mission: minifactory_model::MissionId = "MIS-0001".parse().expect("id");
    let live = [SessionEvent::Heartbeat { at: at(now - 5) }];
    for n in 0..20 {
        f.session(mission, Role::Coder, "laptop", now - 100 + n, &live);
    }
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(look(false, false));
    let (needs, rows) = rows_of(&app);
    assert!(rows.len() >= 20, "{rows:?}");
    let first = rows.first().expect("a row").clone();
    let last = rows.last().expect("a row").clone();
    let before = screen_of(&render(&app, 120, 30));
    assert!(before.contains(first.as_str()), "{before}");
    assert!(!before.contains(last.as_str()), "{before}");
    // The card says how many rows are below it, as "Needs you" does.
    let below = before
        .lines()
        .skip_while(|line| !line.contains("Running now"))
        .any(|line| line.contains(" more"));
    assert!(below, "{before}");
    for _ in 0..needs.len() + rows.len() {
        down(&mut app);
    }
    assert_eq!(app.selected().as_ref(), Some(&last));
    let after = screen_of(&render(&app, 120, 30));
    assert!(after.contains(last.as_str()), "{after}");
    assert!(!after.contains(first.as_str()), "{after}");
}
