//! MIS-0101 milestone 3: the project selector, played with scripted keys through the loop
//! and the `Live` world, over temporary repositories and a temporary `projects.toml`.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_model::MissionState;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act_tests::{goto, k, state_of, typed};
use super::app::App;
use super::look::Look;
use super::model::{Section, read};
use super::screen_tests::{Script, key, refs, screen_of};
use super::shell_tests::{press_all, render};
use super::tests::{Fixture, seeded};
use super::{Context, Live, Next, event_loop};
use crate::actor::Actor;
use crate::session::Raised;

fn name_of(f: &Fixture) -> String {
    f.path()
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .expect("a name")
}

/// A configuration directory holding `projects.toml` with `entries`, as name and path.
struct Config {
    dir: tempfile::TempDir,
}

impl Config {
    fn with(entries: &[(&str, &Path)]) -> Self {
        let dir = tempfile::tempdir().expect("config dir");
        let text: String = entries
            .iter()
            .map(|(name, path)| {
                format!(
                    "[[projects]]\nname = \"{name}\"\npath = \"{}\"\n\n",
                    path.display()
                )
            })
            .collect();
        std::fs::write(dir.path().join("projects.toml"), text).expect("written");
        Self { dir }
    }

    /// A configuration directory with no file in it.
    fn empty() -> Self {
        Self {
            dir: tempfile::tempdir().expect("config dir"),
        }
    }

    fn file(&self) -> PathBuf {
        self.dir.path().join("projects.toml")
    }
}

/// Plays `keys` in the loop on the `Live` world of `f`, and returns the last screen.
fn play_live(f: &Fixture, config: &Config, read_only: bool, keys: Vec<KeyEvent>) -> String {
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut input = Script(VecDeque::from_iter(keys.into_iter().map(Next::Key)));
    // The look the screens of these tests assume, in `view.toml` beside `projects.toml`.
    std::fs::write(
        config.file().with_file_name("view.toml"),
        "icons = \"unicode\"\nmotion = false\n",
    )
    .expect("written");
    let raised = || Raised::NONE;
    let mut world = Live::new(&f.store, Actor::Human, Ok(config.file()), &raised);
    event_loop(&mut terminal, &mut input, &mut world, read_only).expect("quits");
    screen_of(&terminal)
}

/// `<`, which moves the focus between the sidebar and the content (DEC-0082).
fn tab() -> KeyEvent {
    key(KeyCode::Char('<'))
}
fn up() -> KeyEvent {
    key(KeyCode::Up)
}
fn down() -> KeyEvent {
    key(KeyCode::Down)
}
fn enter() -> KeyEvent {
    key(KeyCode::Enter)
}

/// From the start: Tab to the sidebar, Up from its first entry to the project's row, Enter
/// for the list.
fn open_list() -> Vec<KeyEvent> {
    vec![tab(), up(), enter()]
}

fn cat(parts: Vec<Vec<KeyEvent>>) -> Vec<KeyEvent> {
    parts.concat()
}

/// A repository with one draft mission titled `title`.
fn project(title: &str) -> Fixture {
    let f = Fixture::empty();
    f.mission(title, 1);
    f
}

fn last_line(screen: &str) -> &str {
    screen.lines().last().unwrap_or_default()
}

#[test]
fn up_from_the_first_entry_takes_the_focus_to_the_project_row_which_shows_a_chevron() {
    let f = seeded();
    let config = Config::empty();
    // The project's row is the third row of the sidebar, under the top margin, 32 columns
    // wide at this size.
    let row = |screen: &str| -> String {
        screen
            .lines()
            .nth(4)
            .map(|line| line.chars().take(32).collect::<String>())
            .unwrap_or_default()
            .trim_end()
            .to_owned()
    };
    let rest = play_live(&f, &config, false, vec![tab()]);
    assert!(row(&rest).contains(&name_of(&f)), "{rest}");
    assert!(
        !row(&rest).ends_with('⌄'),
        "no chevron in the sidebar: {rest}"
    );
    let on = play_live(&f, &config, false, vec![tab(), up()]);
    assert!(row(&on).ends_with('⌄'), "a chevron on its right:\n{on}");
    assert!(row(&on).contains(&name_of(&f)), "{on}");
    // Down gives the focus back to the first entry, and the chevron goes.
    let back = play_live(&f, &config, false, vec![tab(), up(), down()]);
    assert!(!row(&back).ends_with('⌄'), "{back}");
    // Tab goes to the content.
    let content = play_live(&f, &config, false, vec![tab(), up(), tab()]);
    assert!(!row(&content).ends_with('⌄'), "{content}");
}

#[test]
fn enter_lists_the_starting_repository_then_the_projects_of_the_file_with_their_paths() {
    let f = seeded();
    let (a, b) = (project("A work"), project("B work"));
    let config = Config::with(&[("alpha", a.path()), ("beta", b.path())]);
    let screen = play_live(&f, &config, false, open_list());
    let at = |word: &str| {
        screen
            .lines()
            .position(|line| line.contains(word))
            .unwrap_or_else(|| panic!("{word:?} missing:\n{screen}"))
    };
    let first = format!("{}", f.path().display());
    assert!(
        at(&first) < at("alpha") && at("alpha") < at("beta"),
        "{screen}"
    );
    for (name, project) in [("alpha", &a), ("beta", &b)] {
        let line = screen.lines().nth(at(name)).expect("line");
        assert!(
            line.contains(&project.path().display().to_string()),
            "{line}"
        );
        assert!(!line.contains("unreadable"), "{line}");
    }
    // Nothing was opened, and nothing is said of a missing file.
    assert!(!screen.contains("projects.toml"), "{screen}");
}

#[test]
fn choosing_another_project_shows_its_missions_read_only_and_none_of_the_act_keys_writes() {
    let f = seeded();
    let (a, b) = (project("Alpha only mission"), project("Beta mission"));
    let config = Config::with(&[("alpha", a.path()), ("beta", b.path())]);
    let choose_alpha = cat(vec![open_list(), vec![down(), enter()]]);
    // The Missions page of the second project: its mission, not the first's.
    let screen = play_live(
        &f,
        &config,
        false,
        cat(vec![choose_alpha.clone(), typed("7")]),
    );
    assert!(screen.contains("Alpha only mission"), "{screen}");
    assert!(!screen.contains("Running one"), "{screen}");
    assert!(!screen.contains("Beta mission"), "{screen}");
    // The sidebar names the project, and the key line says it is only read.
    let side: String = screen
        .lines()
        .nth(4)
        .map(|line| line.chars().take(32).collect())
        .unwrap_or_default();
    assert!(side.contains("alpha"), "{side}");
    let keys = last_line(&screen);
    assert!(
        keys.contains("alpha") && keys.contains("read-only"),
        "{keys}"
    );
    // Not one act key writes in either repository, from Missions or from Inbox, with and
    // without the confirmation.
    let before = (refs(&f), refs(&a), refs(&b));
    for act in ['a', 'v', 'x', 'u', 'd', 'h'] {
        for page in ["4", "2"] {
            let mut keys = choose_alpha.clone();
            keys.extend(typed(page));
            keys.push(k(act));
            keys.push(k('y'));
            let screen = play_live(&f, &config, false, keys);
            assert!(!screen.contains("[y] run"), "{act} on {page}:\n{screen}");
        }
    }
    assert_eq!(
        (refs(&f), refs(&a), refs(&b)),
        before,
        "nothing was written"
    );
    // The mission of the second project is a draft, which `v` would make ready at home.
    assert_eq!(read(&a.store, a.now).expect("reads").missions.len(), 1);
}

#[test]
fn coming_back_to_the_starting_repository_restores_its_acts() {
    let f = seeded();
    let a = project("Alpha only mission");
    let config = Config::with(&[("alpha", a.path())]);
    // Out to alpha, then the list again, Up to the starting repository, Enter.
    let there_and_back = cat(vec![
        open_list(),
        vec![down(), enter()],
        open_list(),
        vec![up(), enter()],
    ]);
    // At home again: the draft mission of the starting repository confirms and acts.
    let mut keys = there_and_back.clone();
    keys.extend(goto(&f, Section::Waiting, "MIS-0005"));
    keys.push(k('v'));
    let asked = play_live(&f, &config, false, keys.clone());
    // The Inbox row shows the command too: the confirmation is the last row.
    assert!(
        last_line(&asked).contains("minifactory mission ready MIS-0005  [y] run"),
        "{asked}"
    );
    assert!(!last_line(&asked).contains("read-only"), "{asked}");
    keys.push(k('y'));
    let screen = play_live(&f, &config, false, keys);
    assert_eq!(state_of(&f, 5), MissionState::Ready, "{screen}");
    // The project it came from was not touched.
    assert_eq!(read(&a.store, a.now).expect("reads").missions.len(), 1);
}

#[test]
fn a_view_started_read_only_stays_read_only_after_the_round_trip() {
    let f = seeded();
    let a = project("Alpha only mission");
    let config = Config::with(&[("alpha", a.path())]);
    let mut keys = cat(vec![
        open_list(),
        vec![down(), enter()],
        open_list(),
        vec![up(), enter()],
    ]);
    keys.extend(goto(&f, Section::Waiting, "MIS-0005"));
    keys.push(k('v'));
    let screen = play_live(&f, &config, true, keys);
    assert!(!screen.contains("[y] run"), "{screen}");
    assert!(last_line(&screen).contains("read-only"), "{screen}");
}

#[test]
fn without_a_projects_file_the_list_has_the_starting_repository_and_one_line_naming_the_file() {
    let f = seeded();
    let config = Config::empty();
    let screen = play_live(&f, &config, false, open_list());
    let named: Vec<&str> = screen
        .lines()
        .filter(|line| line.contains(&config.file().display().to_string()))
        .collect();
    assert_eq!(named.len(), 1, "one line names the file:\n{screen}");
    assert!(named[0].contains("projects.toml"), "{}", named[0]);
    assert!(screen.contains(&f.path().display().to_string()), "{screen}");
    // Enter on the only choice closes the list; the acts of the repository stay bound.
    let mut keys = open_list();
    keys.push(enter());
    keys.extend(goto(&f, Section::Waiting, "MIS-0005"));
    keys.push(k('v'));
    let screen = play_live(&f, &config, false, keys);
    assert!(
        last_line(&screen).contains("minifactory mission ready MIS-0005  [y] run"),
        "{screen}"
    );
    assert!(
        !screen.contains("no projects.toml"),
        "the list is closed:\n{screen}"
    );
}

#[test]
fn an_unreadable_entry_is_listed_with_its_error_and_does_not_open() {
    let f = seeded();
    let a = project("Alpha only mission");
    let gone = tempfile::tempdir().expect("dir").path().join("gone");
    let config = Config::with(&[("broken", &gone), ("alpha", a.path())]);
    let listed = play_live(&f, &config, false, open_list());
    let line = listed
        .lines()
        .find(|line| line.contains("broken"))
        .unwrap_or_else(|| panic!("broken is listed:\n{listed}"));
    assert!(line.contains("unreadable"), "{line}");
    assert!(line.contains("the path does not exist"), "{line}");
    // Enter on it opens nothing: the list stays, with the entry and its error, and once it
    // is closed the starting repository is still the one read.
    let stayed = play_live(
        &f,
        &config,
        false,
        cat(vec![open_list(), vec![down(), enter()]]),
    );
    assert!(stayed.contains("unreadable"), "{stayed}");
    assert!(!last_line(&stayed).contains("read-only"), "{stayed}");
    let closed = play_live(
        &f,
        &config,
        false,
        cat(vec![
            open_list(),
            vec![down(), enter(), key(KeyCode::Esc)],
            typed("7"),
        ]),
    );
    assert!(closed.contains("Running one"), "{closed}");
    assert!(!closed.contains("Alpha only mission"), "{closed}");
    assert!(!last_line(&closed).contains("read-only"), "{closed}");
    // The next entry opens.
    let screen = play_live(
        &f,
        &config,
        false,
        cat(vec![open_list(), vec![down(), down(), enter()], typed("7")]),
    );
    assert!(screen.contains("Alpha only mission"), "{screen}");
}

#[test]
fn a_project_of_view_all_has_no_selector_and_its_key_line_says_q_back() {
    let f = seeded();
    let snapshot = read(&f.store, f.now).expect("reads");
    let nested = Context {
        selector: false,
        back: true,
    };
    let mut app = App::new(snapshot)
        .with_look(Look::still())
        .with_context(nested)
        .read_only();
    let at_rest = screen_of(&render(&app, 140, 40, false));
    let keys = last_line(&at_rest);
    assert!(keys.contains("q back"), "{keys}");
    assert!(!keys.contains("q quit"), "{keys}");
    // Up from the first entry does not reach a selector, and no chevron is drawn.
    press_all(&mut app, vec![tab(), up()]);
    let screen = screen_of(&render(&app, 140, 40, false));
    assert!(!screen.contains('⌄'), "{screen}");
    // A view of the repository itself has the selector and says quit.
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut own = App::new(snapshot)
        .with_look(Look::still())
        .with_context(Context {
            selector: true,
            back: false,
        });
    let screen = screen_of(&render(&own, 140, 40, false));
    assert!(last_line(&screen).contains("q quit"), "{screen}");
    press_all(&mut own, vec![tab(), up()]);
    let screen = screen_of(&render(&own, 140, 40, false));
    assert!(screen.contains('⌄'), "{screen}");
}
