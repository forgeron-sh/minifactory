//! MIS-0063 milestone 2: the layout of the prototype of DEC-0041, drawn at 80×24 and
//! 120×40 on ratatui's test backend.

use minifactory_model::{
    Declaration, Difficulty, Ending, Lane, MilestoneEvent, MissionId, MissionSnapshot, ModelName,
    Role, SessionEvent, SessionId, Timestamp,
};
use minifactory_store::Record;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::{Color, Modifier};

use super::act_tests::{acting, goto};
use super::app::App;
use super::draw::draw_with;
use super::model::{Section, read};
use super::screen_tests::{key, screen_of};
use super::tests::{Fixture, each_once, seeded};
use crossterm::event::KeyCode;

const SIZES: [(u16, u16); 2] = [(80, 24), (120, 40)];

fn render(app: &App, width: u16, height: u16, colour: bool) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
        .draw(|frame| draw_with(frame, app, colour))
        .expect("draws");
    terminal
}

fn app_at(f: &Fixture, section: Section, id: &str) -> App {
    let mut app = App::new(read(&f.store, f.now).expect("reads"));
    for event in goto(f, section, id) {
        app.press(event);
    }
    app
}

fn lines_of(terminal: &Terminal<TestBackend>) -> Vec<String> {
    screen_of(terminal).lines().map(str::to_owned).collect()
}

/// The lines of the left panel: the left half of each screen line.
fn left_half(lines: &[String], width: u16) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.chars().take(usize::from(width) / 2).collect())
        .collect()
}

fn line_index(lines: &[String], needle: &str) -> usize {
    lines
        .iter()
        .position(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("no line with {needle:?} in\n{}", lines.join("\n")))
}

/// A mission with three milestones, the first done, a coder that ended and a coder that
/// runs, whose log is `log`. The running session is SES-0002 on MIS-0001.
fn rich(log: &str) -> Fixture {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let id = f.store.allocate::<MissionId>(human).expect("id");
    let milestones: Vec<_> = (0..3)
        .map(|_| {
            f.store
                .allocate::<minifactory_model::MilestoneId>(human)
                .expect("id")
        })
        .collect();
    let mut mission = minifactory_model::Mission::new(id, "Forgeron view");
    mission.milestones.clone_from(&milestones);
    mission.lane = Some(Lane::Full);
    mission.difficulty = Some(Difficulty::Medium);
    mission.model = Some("sonnet".parse::<ModelName>().expect("model"));
    f.store
        .append::<MissionSnapshot>(id, None, &Record::Created(mission), human)
        .expect("mission");
    for (index, milestone) in milestones.iter().enumerate() {
        let position =
            std::num::NonZeroU32::new(u32::try_from(index).expect("small") + 1).expect("one");
        f.store
            .append::<minifactory_model::MilestoneSnapshot>(
                *milestone,
                None,
                &Record::Created(minifactory_model::Milestone::new(
                    *milestone,
                    id,
                    position,
                    "a milestone",
                )),
                human,
            )
            .expect("milestone");
    }
    let first = milestones[0];
    f.declare(
        id,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started { milestone: first }),
            Declaration::Milestone(MilestoneEvent::TestsWritten {
                milestone: first,
                tests: "aa".parse().expect("hash"),
            }),
            Declaration::Milestone(MilestoneEvent::ImplementationDone {
                milestone: first,
                tree: "bb".parse().expect("hash"),
            }),
            Declaration::Milestone(MilestoneEvent::Done {
                milestone: first,
                at: Timestamp::from_unix_seconds(10),
            }),
        ],
    );
    f.session(
        id,
        Role::Coder,
        "laptop",
        now - 400,
        &[SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(now - 300),
            how: Ending::Exited { code: 0 },
        }],
    );
    f.session(
        id,
        Role::Coder,
        "laptop",
        now - 120,
        &[SessionEvent::Heartbeat {
            at: Timestamp::from_unix_seconds(now - 10),
        }],
    );
    let path = crate::logs::path(f.store.common_dir(), SessionId::new(2));
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(path, log).expect("log");
    f
}

fn numbered(lines: usize) -> String {
    (1..=lines).map(|n| format!("log line {n}\n")).collect()
}

#[test]
fn the_top_line_has_the_project_and_branch_on_the_left_and_the_counts_on_the_right() {
    let f = seeded();
    let app = App::new(read(&f.store, f.now).expect("reads"));
    let repo = f
        .store
        .workdir()
        .and_then(|p| p.file_name())
        .expect("name")
        .to_string_lossy()
        .into_owned();
    for (width, height) in SIZES {
        let lines = lines_of(&render(&app, width, height, false));
        let top = &lines[0];
        assert!(top.starts_with(&repo), "{width}x{height}: {top}");
        assert!(top.contains(&app.snapshot.base), "{top}");
        assert!(
            top.ends_with("● 2 running  ◆ 2 need you  ○ 1 queued  ✓ 1 done"),
            "{width}x{height}: {top}"
        );
    }
}

#[test]
fn the_left_panel_lists_the_four_sections_in_order_with_their_counts_and_rows() {
    let f = seeded();
    let app = App::new(read(&f.store, f.now).expect("reads"));
    for (width, height) in SIZES {
        let lines = left_half(&lines_of(&render(&app, width, height, false)), width);
        let at: Vec<usize> = ["NEEDS YOU · 2", "RUNNING · 2", "QUEUED · 1", "DONE · 1"]
            .iter()
            .map(|heading| line_index(&lines, heading))
            .collect();
        assert!(at.windows(2).all(|pair| pair[0] < pair[1]), "{at:?}");
        // Each row: its mark, its identifier, its title and its right column.
        // From under the heading: the right panel's first line names the selected mission.
        let row = |id: &str| lines[at[0] + 1 + line_index(&lines[at[0] + 1..], id)].clone();
        let cases = [
            ("QST-0001", "◆", "Which parser?"),
            ("MIS-0003", "◆", "Held one"),
            ("MIS-0005", "◆", "Draft one"),
            ("MIS-0004", "✓", "Done one"),
        ];
        for (id, mark, title) in cases {
            let line = row(id);
            assert!(line.contains(mark), "{width}x{height} {id}: {line}");
            // A narrow screen cuts a long title; a wide one shows it whole.
            let shown: String = if width >= 120 {
                title.to_owned()
            } else {
                title.chars().take(8).collect()
            };
            assert!(line.contains(&shown), "{width}x{height} {id}: {line}");
        }
        // The running rows are under their mission, with the age of the session.
        let running = lines.get(at[1] + 1).expect("a row").clone();
        assert!(
            running.contains("●") && running.contains("MIS-0001") && running.contains("2m00s"),
            "{running}"
        );
        // The review mission runs: its session row is its only row (NB-0202).
        assert!(row("MIS-0002").contains("2h00m"));
        assert!(
            lines[at[2]..at[3]]
                .iter()
                .all(|line| !line.contains("In review")),
            "{lines:?}"
        );
    }
}

#[test]
fn the_selected_row_is_in_reverse_video_and_the_others_are_not() {
    let f = seeded();
    for (section, id) in [
        (Section::Queued, "MIS-0006"),
        (Section::Waiting, "MIS-0003"),
        (Section::Done, "MIS-0004"),
        (Section::Running, "SES-0001"),
    ] {
        let app = app_at(&f, section, id);
        for (width, height) in SIZES {
            let terminal = render(&app, width, height, false);
            let lines = lines_of(&terminal);
            let buffer = terminal.backend().buffer();
            let reversed = |y: usize, x: u16| {
                buffer[(x, u16::try_from(y).expect("small"))]
                    .style()
                    .add_modifier
                    .contains(Modifier::REVERSED)
            };
            let selected: Vec<usize> = (1..lines.len()).filter(|y| reversed(*y, 3)).collect();
            // The id column, which no mark covers, is reversed on exactly one row.
            assert_eq!(
                selected.len(),
                1,
                "{section:?} {id} {width}x{height}: {selected:?}"
            );
            let label = if section == Section::Running {
                "MIS-0001"
            } else {
                id
            };
            assert!(lines[selected[0]].contains(label), "{}", lines[selected[0]]);
        }
    }
}

#[test]
fn what_waits_on_you_has_its_diamond_in_reverse_video() {
    let f = seeded();
    let app = app_at(&f, Section::Queued, "MIS-0006");
    let terminal = render(&app, 120, 40, false);
    let lines = left_half(&lines_of(&terminal), 120);
    let y = u16::try_from(line_index(&lines, "MIS-0003")).expect("small");
    let buffer = terminal.backend().buffer();
    let diamond = (0..120)
        .find(|x| buffer[(*x, y)].symbol() == "◆")
        .expect("a diamond");
    assert!(
        buffer[(diamond, y)]
            .style()
            .add_modifier
            .contains(Modifier::REVERSED)
    );
}

#[test]
fn the_right_panel_of_a_mission_shows_its_state_milestones_sessions_and_live_log() {
    let f = rich(&numbered(30));
    let app = app_at(&f, Section::Running, "SES-0002");
    for (width, height) in SIZES {
        let terminal = render(&app, width, height, false);
        let lines = lines_of(&terminal);
        let text = lines.join("\n");
        // Identifier and title in bold.
        let y = u16::try_from(line_index(&lines, "Forgeron view")).expect("small");
        let x = u16::try_from(
            lines[usize::from(y)]
                .chars()
                .take_while(|c| *c != 'F')
                .count(),
        )
        .expect("small");
        assert!(
            terminal.backend().buffer()[(x, y)]
                .style()
                .add_modifier
                .contains(Modifier::BOLD),
            "{width}x{height}"
        );
        assert!(
            text.contains("● running · round 0 · full · medium · sonnet"),
            "{width}x{height}\n{text}"
        );
        assert!(text.contains("MILESTONES 1/3"), "{text}");
        assert_eq!(text.matches("a milestone").count(), 3, "{text}");
        assert!(text.contains("SESSIONS"), "{text}");
        let ended = &lines[line_index(&lines, "SES-0001")];
        assert!(
            ended.contains("✓") && ended.contains("coder") && ended.contains("exit 0"),
            "{ended}"
        );
        assert!(ended.contains("1m40s"), "{ended}");
        let running = lines
            .iter()
            .find(|line| line.contains("SES-0002") && line.contains("running"))
            .unwrap_or_else(|| panic!("no running session row\n{text}"));
        assert!(
            running.contains("●") && running.contains("2m00s"),
            "{running}"
        );
        assert!(text.contains("LIVE · SES-0002 CODER"), "{text}");
        // As many of the newest lines as fit, the newest last.
        let shown: Vec<&String> = lines.iter().filter(|l| l.contains("log line")).collect();
        assert!(!shown.is_empty(), "{text}");
        assert!(
            shown.last().expect("a line").contains("log line 30"),
            "{text}"
        );
        assert!(shown.len() < 30);
    }
    // Taller screens show more of it.
    let few = lines_of(&render(&app, 80, 24, false))
        .iter()
        .filter(|l| l.contains("log line"))
        .count();
    let many = lines_of(&render(&app, 120, 40, false))
        .iter()
        .filter(|l| l.contains("log line"))
        .count();
    assert!(many > few, "{many} {few}");
}

#[test]
fn a_long_log_line_is_cut_to_the_panel_and_does_not_push_the_newest_out() {
    let long = "x".repeat(400);
    let log: String = (1..=12).map(|n| format!("log line {n} {long}\n")).collect();
    let f = rich(&log);
    let app = app_at(&f, Section::Running, "SES-0002");
    for (width, height) in SIZES {
        let lines = lines_of(&render(&app, width, height, false));
        let shown: Vec<&String> = lines.iter().filter(|l| l.contains("log line")).collect();
        // One row per line: the newest is there, and the lines run on in order.
        assert!(
            shown.last().is_some_and(|l| l.contains("log line 12")),
            "{width}x{height}\n{}",
            lines.join("\n")
        );
        assert!(shown.len() >= 2, "{width}x{height}");
        for line in lines {
            assert!(line.chars().count() <= usize::from(width), "{line}");
        }
    }
}

#[test]
fn panels_are_drawn_with_plain_lines_and_square_corners() {
    let f = rich(&numbered(5));
    let app = app_at(&f, Section::Running, "SES-0002");
    for (width, height) in SIZES {
        let text = screen_of(&render(&app, width, height, false));
        for corner in ["┌", "┐", "└", "┘", "─", "│"] {
            assert!(text.contains(corner), "{corner} missing\n{text}");
        }
        for round in ["╭", "╮", "╰", "╯", "═", "║"] {
            assert!(!text.contains(round), "{round} found\n{text}");
        }
    }
}

#[test]
fn the_footer_hints_hold_only_the_keys_the_view_has() {
    let f = acting();
    for (section, id, expected) in [
        (Section::Waiting, "QST-0001", "a answer"),
        (Section::Waiting, "MIS-0005", "v validate"),
        (Section::Queued, "MIS-0008", "h hold"),
    ] {
        let app = app_at(&f, section, id);
        for (width, height) in SIZES {
            let lines = lines_of(&render(&app, width, height, false));
            let footer = lines.last().expect("a footer");
            for hint in [expected, "⏎ open", "q quit", "↑↓ move"] {
                assert!(footer.contains(hint), "{width}x{height} {hint}: {footer}");
            }
            for absent in ["l logs", "/ filter", "? help"] {
                assert!(!footer.contains(absent), "{footer}");
            }
        }
    }
    let app = app_at(&f, Section::Waiting, "QST-0001").read_only();
    let footer = lines_of(&render(&app, 120, 40, false))
        .last()
        .cloned()
        .expect("footer");
    assert!(
        footer.contains("read-only") && !footer.contains("a answer"),
        "{footer}"
    );
}

#[test]
fn colour_is_on_the_states_only_and_only_when_the_flag_is_on() {
    let f = seeded();
    let app = App::new(read(&f.store, f.now).expect("reads"));
    let colour_of = |terminal: &Terminal<TestBackend>, row_needle: &str, glyph: &str| {
        let lines = left_half(&lines_of(terminal), 120);
        let y = u16::try_from(line_index(&lines, row_needle)).expect("small");
        let buffer = terminal.backend().buffer();
        let x = (0..buffer.area.width)
            .find(|x| buffer[(*x, y)].symbol() == glyph)
            .unwrap_or_else(|| panic!("no {glyph} on {row_needle}"));
        // A cell that was never styled reads back as `Reset`: no colour.
        buffer[(x, y)]
            .style()
            .fg
            .filter(|colour| *colour != Color::Reset)
    };
    let on = render(&app, 120, 40, true);
    assert_eq!(colour_of(&on, "Done one", "✓"), Some(Color::Green));
    assert_eq!(colour_of(&on, "2m00s", "●"), Some(Color::Yellow));
    // `◆` and the text carry no colour.
    assert_eq!(colour_of(&on, "◆ MIS-0003", "◆"), None);
    let off = render(&app, 120, 40, false);
    for (needle, glyph) in [("Done one", "✓"), ("2m00s", "●")] {
        assert_eq!(colour_of(&off, needle, glyph), None, "{needle}");
    }
    // Without colour no cell has a foreground or a dim modifier.
    let buffer = off.backend().buffer();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            let style = buffer[(x, y)].style();
            assert!(
                style.fg.is_none_or(|colour| colour == Color::Reset),
                "{x},{y}"
            );
            assert!(!style.add_modifier.contains(Modifier::DIM), "{x},{y}");
        }
    }
}

#[test]
fn the_right_panel_of_what_waits_names_the_command_that_settles_it() {
    let f = acting();
    let app = app_at(&f, Section::Waiting, "QST-0001");
    let text = screen_of(&render(&app, 120, 40, false));
    assert!(text.contains("→ minifactory answer QST-0001"), "{text}");
    // A decision has no mission: the panel is about the decision.
    let app = app_at(&f, Section::Waiting, "DEC-0001");
    let text = screen_of(&render(&app, 120, 40, false));
    assert!(text.contains("DEC-0001  Use X"), "{text}");
    assert!(text.contains("◆ proposed"), "{text}");
    assert!(
        text.contains("→ minifactory decision accept DEC-0001"),
        "{text}"
    );
    assert!(!text.contains("MILESTONES"), "{text}");
    // Keys keep moving it: Down on the selected row changes the panel.
    let mut app = app_at(&f, Section::Waiting, "QST-0001");
    app.press(key(KeyCode::Down));
    let again = screen_of(&render(&app, 120, 40, false));
    assert_ne!(again, text);
}

#[test]
fn a_mission_that_stopped_mid_way_is_drawn_under_needs_you_with_its_run_command() {
    let f = super::tests::stopped_for_screen();
    let app = App::new(read(&f.store, f.now).expect("reads"));
    for (width, height) in SIZES {
        let terminal = render(&app, width, height, false);
        let lines = lines_of(&terminal);
        let at = |heading: &str| line_index(&lines, heading);
        let waiting = left_half(&lines, width);
        assert!(waiting[at("NEEDS YOU · 1")].contains("NEEDS YOU · 1"));
        let row = &waiting[at("NEEDS YOU · 1") + 1];
        assert!(row.contains('◆') && row.contains("MIS-0001"), "{row}");
        assert!(row.contains("coder"), "{row}");
        let text = lines.join("\n");
        assert!(text.contains("RUNNING · 0"), "{text}");
        assert!(text.contains("QUEUED · 0"), "{text}");
        assert!(
            text.contains("coder ended mid-way"),
            "{width}x{height}\n{text}"
        );
        assert!(text.contains("→ minifactory run MIS-0001"), "{text}");
        // What acts need a different kind of item: no key is offered.
        let footer = lines.last().expect("footer");
        assert!(
            !footer.contains("answer") && !footer.contains("validate"),
            "{footer}"
        );
    }
}

#[test]
fn the_header_and_the_titles_count_missions_where_a_mission_has_several_rows() {
    // Four RUNNING rows are three missions; the done mission with its merge to do is
    // queued and not under DONE.
    let f = each_once();
    let app = App::new(read(&f.store, f.now).expect("reads"));
    for (width, height) in SIZES {
        let lines = lines_of(&render(&app, width, height, false));
        assert!(
            lines[0].ends_with("● 3 running  ◆ 1 need you  ○ 2 queued  ✓ 0 done"),
            "{width}x{height}: {}",
            lines[0]
        );
        let left = left_half(&lines, width);
        for title in ["RUNNING · 3", "QUEUED · 2", "DONE · 0"] {
            assert!(
                left.iter().any(|line| line.contains(title)),
                "{width}x{height}: {title} missing in {left:?}"
            );
        }
    }
}

/// NB-0215: the mark of a mission in review is `◎`, in the warning colour when colour is on.
#[test]
fn the_review_mark_is_in_the_warning_colour() {
    let f = each_once();
    let app = App::new(read(&f.store, f.now).expect("reads"));
    let colour_of = |terminal: &Terminal<TestBackend>| {
        let lines = lines_of(terminal);
        let y = u16::try_from(line_index(&lines, "Between sessions")).expect("small");
        let buffer = terminal.backend().buffer();
        let x = (0..buffer.area.width)
            .find(|x| buffer[(*x, y)].symbol() == "◎")
            .expect("a review mark on the row");
        buffer[(x, y)]
            .style()
            .fg
            .filter(|colour| *colour != Color::Reset)
    };
    assert_eq!(colour_of(&render(&app, 120, 40, true)), Some(Color::Yellow));
    assert_eq!(colour_of(&render(&app, 120, 40, false)), None);
}
