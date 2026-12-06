//! MIS-0187 milestone 1: the Checks page and a run opened over it, drawn on ratatui's test
//! backend and played with scripted keys. The code host is never called: what the server
//! would answer is handed to the run by hand.

use crossterm::event::KeyCode;
use minifactory_model::{
    ChangeId, CheckJob, CheckRun, FixId, Head, Led, LogWindow, MissionId, RunRecord, RunState,
    Timestamp,
};
use minifactory_protocol::RunWorkflow;
use ratatui::style::Color;

use super::act::Act;
use super::app::{App, Flow, Focus};
use super::checks::{Fetched, Wanted, tabs_of};
use super::icons::{Icon, IconSet};
use super::look::Look;
use super::model::read;
use super::pages::{Page, inbox};
use super::screen_tests::{key, screen_of};
use super::shell_tests::render;
use super::tests::Fixture;

fn job(name: &str, state: RunState) -> CheckJob {
    CheckJob {
        name: name.to_owned(),
        state,
    }
}

fn record(mission: MissionId, number: u64, at: u64, jobs: Vec<CheckJob>, led: Led) -> RunRecord {
    RunRecord {
        mission,
        change: Some(ChangeId::new("7").unwrap()),
        run: CheckRun {
            run: number,
            head: Head("abcdef1234".to_owned()),
            jobs,
        },
        at: Timestamp::from_unix_seconds(at),
        led,
    }
}

/// An app with a mission and these runs, as the server would have recorded them.
fn app_with(f: &Fixture, runs: impl FnOnce(MissionId) -> Vec<RunRecord>) -> (App, MissionId) {
    let (mission, _) = f.mission("Add the checks page", 1);
    let mut snapshot = read(&f.store, f.now).expect("reads");
    snapshot.runs = runs(mission);
    snapshot
        .runs
        .sort_by_key(|run| std::cmp::Reverse((run.at, run.run.run)));
    let mut app = App::new(snapshot).with_look(Look::still());
    app.page = Page::Checks;
    app.focus = Focus::Content;
    (app, mission)
}

fn screen(app: &App) -> String {
    screen_of(&render(app, 160, 40, false))
}

fn glyph(icon: Icon) -> &'static str {
    icon.glyph(IconSet::Unicode)
}

#[test]
fn the_page_lists_runs_newest_first_counts_the_running_and_failed_and_strips_the_jobs() {
    let f = Fixture::empty();
    let (app, _) = app_with(&f, |m| {
        vec![
            record(m, 5, 100, vec![job("a", RunState::Passed)], Led::Review),
            record(
                m,
                6,
                200,
                vec![
                    job("check", RunState::Passed),
                    job("lint", RunState::Failed),
                    job("e2e", RunState::Pending),
                ],
                Led::SentBack(vec![FixId::new(1)]),
            ),
            record(
                m,
                7,
                300,
                vec![job("check", RunState::Pending)],
                Led::Nothing,
            ),
        ]
    });
    assert_eq!(super::checks::count(&app.snapshot), 2);
    let shown = screen(&app);
    let at = |id: &str| shown.lines().position(|line| line.contains(id)).unwrap();
    assert!(at("#7") < at("#6") && at("#6") < at("#5"), "{shown}");
    let row = shown.lines().find(|line| line.contains("#6")).unwrap();
    let strip = [Icon::Check, Icon::Fail, Icon::Running].map(glyph).concat();
    assert!(row.contains(&strip), "{row}");
    assert!(row.contains("Add the checks page"), "{row}");
    assert!(row.contains("#7"), "the pull request: {row}");
    assert!(row.contains("fix round"), "what it led to: {row}");
    let side = shown
        .lines()
        .filter_map(|line| line.split('│').next())
        .find(|side| side.contains("Checks"))
        .unwrap();
    assert!(
        side.trim_end().ends_with('2'),
        "the sidebar's count: {side}"
    );
}

fn failing_log() -> LogWindow {
    let raw = "\u{1b}[32mCompiling a\u{1b}[0m\nerror: boom\nlast line\n";
    LogWindow::of("lint", raw, 0, 200)
}

fn open_logs(app: &mut App) {
    app.press(key(KeyCode::Enter));
    app.press(key(KeyCode::Tab));
    // Down to the failed job.
    app.press(key(KeyCode::Right));
    while let Some((_, _, wanted)) = app.take_wanted() {
        if let Wanted::Log { job, .. } = &wanted {
            let window = LogWindow::of(job, "ok\n", 0, 200);
            let window = if job == "lint" { failing_log() } else { window };
            app.loaded(&wanted, Ok(Fetched::Log(window)));
        }
    }
}

#[test]
fn the_logs_frame_names_the_job_counts_its_lines_and_shows_no_raw_escape() {
    let f = Fixture::empty();
    let (mut app, _) = app_with(&f, |m| {
        vec![record(
            m,
            6,
            200,
            vec![
                job("check", RunState::Passed),
                job("lint", RunState::Failed),
            ],
            Led::Nothing,
        )]
    });
    open_logs(&mut app);
    let shown = screen(&app);
    assert!(!shown.contains('\u{1b}'), "{shown}");
    assert!(shown.contains("Compiling a"), "{shown}");
    let top = shown.lines().find(|line| line.contains("Jobs")).unwrap();
    assert!(top.contains(" lint "), "the job in the top border: {top}");
    let bottom = shown.lines().find(|line| line.contains("3 lines")).unwrap();
    assert!(
        bottom.contains("failed"),
        "the state in the bottom border: {bottom}"
    );
}

#[test]
fn a_failing_line_is_red_and_the_others_are_not() {
    let f = Fixture::empty();
    let (mut app, _) = app_with(&f, |m| {
        vec![record(
            m,
            6,
            200,
            vec![
                job("check", RunState::Passed),
                job("lint", RunState::Failed),
            ],
            Led::Nothing,
        )]
    });
    open_logs(&mut app);
    let terminal = render(&app, 160, 40, true);
    let screen = screen_of(&terminal);
    let buffer = terminal.backend().buffer();
    let colour_of = |text: &str| {
        let (y, line) = screen
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(text))
            .unwrap();
        let x = line[..line.find(text).unwrap()].chars().count();
        buffer[(u16::try_from(x).unwrap(), u16::try_from(y).unwrap())].fg
    };
    let failing = colour_of("error: boom");
    assert_ne!(failing, Color::Reset);
    assert_ne!(failing, colour_of("last line"));
}

#[test]
fn sent_back_shows_only_on_a_run_that_made_a_fix_round() {
    let f = Fixture::empty();
    let (app, _) = app_with(&f, |m| {
        vec![
            record(
                m,
                1,
                100,
                vec![job("check", RunState::Failed)],
                Led::SentBack(vec![FixId::new(3)]),
            ),
            record(
                m,
                2,
                200,
                vec![job("check", RunState::Failed)],
                Led::Stopped,
            ),
        ]
    });
    let [newer, older] = [&app.snapshot.runs[0], &app.snapshot.runs[1]];
    assert_eq!(tabs_of(older), ["Graph", "Logs", "Sent back", "ci.yml"]);
    assert_eq!(tabs_of(newer), ["Graph", "Logs", "ci.yml"]);
}

const WORKFLOW: &str = "name: ci
jobs:
  build:
    runs-on: ubuntu-latest
  test:
    needs: build
    strategy:
      matrix:
        os: [linux, mac]
    name: test (${{ matrix.os }})
  deploy:
    needs: test
    if: false
";

#[test]
fn the_graph_shows_stages_a_matrix_per_value_a_skipped_job_with_its_if_and_the_failing_line() {
    let f = Fixture::empty();
    let (mut app, _) = app_with(&f, |m| {
        vec![record(
            m,
            6,
            200,
            vec![
                job("build", RunState::Passed),
                job("test (linux)", RunState::Failed),
                job("test (mac)", RunState::Passed),
            ],
            Led::Nothing,
        )]
    });
    app.press(key(KeyCode::Enter));
    let mut pulled = Vec::new();
    while let Some((_, _, wanted)) = app.take_wanted() {
        let answer = match &wanted {
            Wanted::Workflow => Fetched::Workflow(RunWorkflow {
                path: ".github/workflows/ci.yml".to_owned(),
                text: WORKFLOW.to_owned(),
            }),
            Wanted::Log { job, .. } => {
                pulled.push(job.clone());
                Fetched::Log(failing_log())
            }
        };
        app.loaded(&wanted, Ok(answer));
    }
    assert_eq!(
        pulled,
        ["test (linux)"],
        "only a failed job's log is read for the graph"
    );
    let shown = screen(&app);
    for label in ["build", "test (linux)", "test (mac)", "deploy"] {
        assert!(shown.contains(label), "{label}:\n{shown}");
    }
    assert!(shown.contains("if false"), "{shown}");
    assert!(shown.contains("error: boom"), "{shown}");
    // In characters: the sidebar's glyphs on a row are wider than a byte.
    let column = |label: &str| {
        shown
            .lines()
            .find_map(|line| line.find(label).map(|at| line[..at].chars().count()))
            .unwrap()
    };
    assert!(column("build") < column("test (linux)"));
    assert_eq!(column("test (linux)"), column("test (mac)"));
    assert!(column("test (mac)") < column("deploy"));
}

#[test]
fn the_workflow_tab_frames_the_file_with_its_path_and_length() {
    let f = Fixture::empty();
    let (mut app, _) = app_with(&f, |m| {
        vec![record(
            m,
            6,
            200,
            vec![job("build", RunState::Passed)],
            Led::Nothing,
        )]
    });
    app.press(key(KeyCode::Enter));
    while let Some((_, _, wanted)) = app.take_wanted() {
        if wanted == Wanted::Workflow {
            app.loaded(
                &wanted,
                Ok(Fetched::Workflow(RunWorkflow {
                    path: ".github/workflows/ci.yml".to_owned(),
                    text: WORKFLOW.to_owned(),
                })),
            );
        }
    }
    app.press(key(KeyCode::BackTab));
    let shown = screen(&app);
    assert!(shown.contains(".github/workflows/ci.yml"), "{shown}");
    assert!(shown.contains("13 lines"), "{shown}");
    assert!(shown.contains("runs-on: ubuntu-latest"), "{shown}");
}

#[test]
fn r_reruns_a_failed_run_refreshes_a_passing_one_and_only_refreshes_when_read_only() {
    let f = Fixture::empty();
    let (mut app, mission) = app_with(&f, |m| {
        vec![
            record(m, 1, 100, vec![job("check", RunState::Passed)], Led::Review),
            record(
                m,
                2,
                200,
                vec![job("check", RunState::Failed)],
                Led::Stopped,
            ),
        ]
    });
    // The newest, failed run is selected.
    let rerun = Flow::Carry(Act::Rerun {
        mission: mission.to_string(),
        run: 2,
    });
    assert_eq!(app.press(key(KeyCode::Char('r'))), rerun);
    app.press(key(KeyCode::Down));
    assert_eq!(app.press(key(KeyCode::Char('r'))), Flow::Reread);
    app.press(key(KeyCode::Up));
    app.read_only = true;
    assert_eq!(app.press(key(KeyCode::Char('r'))), Flow::Reread);
    app.read_only = false;
    // Inside the run the same key does the same.
    app.press(key(KeyCode::Enter));
    assert_eq!(app.press(key(KeyCode::Char('r'))), rerun);
    assert_eq!(
        Act::Rerun {
            mission: "MIS-0001".to_owned(),
            run: 2
        }
        .command(),
        "rerun the failed jobs of run #2 of MIS-0001"
    );
}

#[test]
fn a_run_whose_failure_found_no_round_is_in_the_inbox_and_one_sent_back_is_not() {
    let f = Fixture::empty();
    let (mut app, mission) = app_with(&f, |m| {
        vec![record(
            m,
            4,
            400,
            vec![job("check", RunState::Failed)],
            Led::Stopped,
        )]
    });
    let rows = inbox(&app.snapshot, app.snapshot.read_at);
    let row = rows
        .iter()
        .find(|row| row.id == mission.to_string())
        .unwrap();
    assert!(row.reason.contains("run #4 failed"), "{}", row.reason);

    app.snapshot.runs = vec![record(
        mission,
        3,
        300,
        vec![job("check", RunState::Failed)],
        Led::SentBack(vec![FixId::new(1)]),
    )];
    let rows = inbox(&app.snapshot, app.snapshot.read_at);
    assert!(
        rows.iter().all(|row| !row.reason.contains("run #")),
        "{rows:?}"
    );
}

#[test]
fn a_running_jobs_log_is_read_again_when_the_run_is_read_again() {
    let f = Fixture::empty();
    let (mut app, _) = app_with(&f, |m| {
        vec![record(
            m,
            8,
            100,
            vec![job("build", RunState::Pending)],
            Led::Nothing,
        )]
    });
    app.press(key(KeyCode::Enter));
    app.press(key(KeyCode::Tab));
    let first = app.take_wanted().map(|(_, _, wanted)| wanted);
    assert_eq!(first, Some(Wanted::Workflow));
    let log = app.take_wanted().map(|(_, _, wanted)| wanted);
    assert!(matches!(log, Some(Wanted::Log { start: None, .. })));
    let mut again = read(&f.store, f.now).expect("reads");
    again.runs = app.snapshot.runs.clone();
    app.refresh(again);
    assert!(matches!(
        app.take_wanted().map(|(_, _, wanted)| wanted),
        Some(Wanted::Log { start: None, .. })
    ));
}

/// The mission's ticket opened on the tab `name`.
fn on_tab(app: &mut App, mission: MissionId, name: &str) {
    let ticket =
        super::ticket::Ticket::open(&app.snapshot, &mission.to_string()).expect("the mission");
    app.tickets.push(ticket);
    for _ in 0..12 {
        if app.tickets.last().is_some_and(|t| t.tab_name() == name) {
            return;
        }
        app.press(key(KeyCode::Tab));
    }
    panic!("no tab {name}");
}

#[test]
fn a_mission_has_the_pr_and_checks_tabs_and_the_pr_tab_says_what_minifactory_wrote() {
    let f = Fixture::empty();
    let (mut app, mission) = app_with(&f, |m| {
        vec![record(
            m,
            6,
            200,
            vec![job("check", RunState::Pending)],
            Led::Nothing,
        )]
    });
    on_tab(&mut app, mission, "PR");
    let shown = screen(&app);
    assert!(shown.contains("MIS-0001: Add the checks page"), "{shown}");
    assert!(shown.contains("minifactory"), "the label: {shown}");
    assert!(shown.contains("State"), "{shown}");
    assert!(shown.contains("Review"), "{shown}");
    for tab in ["PR", "Checks"] {
        assert!(
            app.tickets.last().unwrap().tabs().contains(&tab),
            "{tab} is a tab"
        );
    }
}

#[test]
fn the_checks_tab_lists_the_runs_of_the_mission_and_enter_opens_the_selected_one() {
    let f = Fixture::empty();
    let (mut app, mission) = app_with(&f, |m| {
        vec![
            record(m, 5, 100, vec![job("check", RunState::Passed)], Led::Review),
            record(
                m,
                6,
                200,
                vec![job("check", RunState::Failed)],
                Led::Stopped,
            ),
        ]
    });
    on_tab(&mut app, mission, "Checks");
    let shown = screen(&app);
    let at = |id: &str| shown.lines().position(|line| line.contains(id)).unwrap();
    assert!(at("#6") < at("#5"), "{shown}");
    app.press(key(KeyCode::Down));
    app.press(key(KeyCode::Enter));
    let run = app.run.as_ref().expect("a run opened over the ticket");
    assert_eq!(run.record.run.run, 5);
    app.press(key(KeyCode::Esc));
    assert!(app.run.is_none());
    assert_eq!(app.tickets.len(), 1, "the ticket stays under the run");
}
