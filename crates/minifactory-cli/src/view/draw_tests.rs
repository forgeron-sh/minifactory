//! MIS-0040 milestone 2: what the screen shows of the acts, the footer, the strays and
//! the read-only mode, on ratatui's test backend.

use crossterm::event::KeyCode;
use minifactory_model::Resolution;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act::Act;
use super::act_tests::{
    ACT_KEYS, ENTER, act_keys, acting, bound, cat, goto, play, play_as, prompt_shown, typed, with_y,
};
use super::app::App;
use super::draw::draw;
use super::model::{Section, items, read};
use super::screen_tests::{key, refs, screen_of};
use super::tests::{Fixture, seeded};
use crate::actor::Actor;

fn footer_of(screen: &str) -> String {
    screen.lines().last().unwrap_or_default().to_owned()
}

fn status_of(screen: &str) -> String {
    let lines: Vec<&str> = screen.lines().collect();
    lines
        .get(lines.len().saturating_sub(2))
        .copied()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn the_input_line_shows_what_is_typed_and_the_proposed_answers() {
    let f = acting();
    let go = goto(&f, Section::Waiting, "QST-0001");
    let screen = play(&f, cat(vec![go.clone(), typed("a")]));
    let line = status_of(&screen);
    assert!(line.contains("answer QST-0001"), "{line}");
    assert!(line.contains("1 yes"), "{line}");
    assert!(line.contains("2 no"), "{line}");
    assert!(line.contains("(Enter submits, Esc cancels)"), "{line}");
    // A digit fills the line with the answer proposed at its number.
    let screen = play(&f, cat(vec![go, typed("a2")]));
    assert!(
        status_of(&screen).contains("answer QST-0001 [1 yes | 2 no]: no_"),
        "{screen}"
    );
    // A hold asks for its reason.
    let screen = play(
        &f,
        cat(vec![
            goto(&f, Section::Queued, "MIS-0007"),
            typed("hno bud"),
        ]),
    );
    let line = status_of(&screen);
    assert!(line.contains("hold, reason MIS-0007: no bud_"), "{line}");
}

#[test]
fn the_confirmation_line_shows_the_exact_command_with_its_text() {
    let f = acting();
    let expected = [
        ("answer", "minifactory answer QST-0001 \"ship it\""),
        ("ready", "minifactory mission ready MIS-0005"),
        ("accept", "minifactory decision accept DEC-0001"),
        ("reject", "minifactory decision reject DEC-0001"),
        ("release", "minifactory mission release MIS-0003"),
        ("done", "minifactory mission resolve MIS-0006 done"),
        (
            "abandoned",
            "minifactory mission resolve MIS-0006 abandoned",
        ),
        (
            "hold",
            "minifactory mission hold MIS-0007 \"no budget\" --next \"minifactory mission release MIS-0007\"",
        ),
    ];
    for (name, keys) in act_keys(&f) {
        let screen = play(&f, keys);
        let line = status_of(&screen);
        let command = expected.iter().find(|(n, _)| *n == name).expect(name).1;
        assert!(line.contains(command), "{name}: {line}");
        assert!(
            line.contains("[y] run, any other key cancels"),
            "{name}: {line}"
        );
        // The line is the command of the act the model would carry out.
        let act = match name {
            "ready" => Some(Act::Ready {
                id: "MIS-0005".to_owned(),
            }),
            "done" => Some(Act::Resolve {
                id: "MIS-0006".to_owned(),
                resolution: Resolution::Done,
            }),
            _ => None,
        };
        if let Some(act) = act {
            assert_eq!(act.command(), command);
        }
    }
}

#[test]
fn the_result_line_stays_until_the_next_key() {
    let keys_of = |f: &Fixture| with_y(act_keys(f).remove(1).1);
    let f = acting();
    let screen = play(&f, keys_of(&f));
    assert!(
        status_of(&screen).contains("mission MIS-0005 ready Draft one"),
        "{screen}"
    );
    // The next key, whichever, clears it.
    let f = acting();
    let mut more = keys_of(&f);
    more.push(key(KeyCode::Down));
    let screen = play(&f, more);
    assert!(!screen.contains("MIS-0005 ready: Draft one"), "{screen}");
    // An error shows as one line.
    let f = acting();
    let blank = with_y(cat(vec![
        goto(&f, Section::Waiting, "QST-0001"),
        typed("a"),
        vec![key(ENTER)],
    ]));
    let screen = play(&f, blank);
    let line = status_of(&screen);
    assert!(line.starts_with("cannot answer QST-0001"), "{line}");
    assert!(line.contains("an answer cannot be blank"), "{line}");
}

#[test]
fn the_footer_lists_the_keys_valid_for_the_selected_item() {
    let f = acting();
    let cases: [(Section, &str, &[&str]); 7] = [
        (Section::Waiting, "QST-0001", &["a answer"]),
        (Section::Waiting, "MIS-0005", &["v validate"]),
        (Section::Waiting, "DEC-0001", &["v accept", "x reject"]),
        (Section::Waiting, "MIS-0003", &["u release"]),
        (
            Section::Waiting,
            "MIS-0006",
            &["d resolve done", "x resolve abandoned"],
        ),
        (Section::Queued, "MIS-0007", &["h hold"]),
        (Section::Running, "SES-0001", &[]),
    ];
    let all = [
        "a answer",
        "v validate",
        "v accept",
        "x reject",
        "u release",
        "d resolve done",
        "x resolve abandoned",
        "h hold",
    ];
    for (section, id, keys) in cases {
        let screen = play(&f, goto(&f, section, id));
        let footer = footer_of(&screen);
        for key in all {
            assert_eq!(
                footer.contains(key),
                keys.contains(&key),
                "{id} {key}: {footer}"
            );
        }
        // The keys of the screen stay.
        assert!(footer.contains("q quit"), "{footer}");
        assert!(!footer.contains("read-only"), "{footer}");
    }
}

fn plant_strays(f: &Fixture) {
    let dir = f.store.workdir().expect("workdir");
    let target = std::process::Command::new("git")
        .args(["rev-parse", "refs/minifactory/decisions/DEC-0001"])
        .current_dir(dir)
        .output()
        .expect("git");
    let target = String::from_utf8(target.stdout)
        .expect("utf8")
        .trim()
        .to_owned();
    for name in ["decisions/junk", "questions/junk"] {
        let status = std::process::Command::new("git")
            .args(["update-ref", &format!("refs/minifactory/{name}"), &target])
            .current_dir(dir)
            .status()
            .expect("git");
        assert!(status.success());
    }
}

#[test]
fn the_footer_counts_the_strays_of_the_inbox_and_says_nothing_without() {
    let f = acting();
    assert!(!footer_of(&play(&f, Vec::new())).contains("stray"));
    plant_strays(&f);
    let count = crate::status::gather(&f.store)
        .expect("gathers")
        .strays
        .len();
    assert_eq!(count, 2);
    let snapshot = read(&f.store, f.now).expect("reads");
    assert_eq!(snapshot.strays.len(), count);
    let footer = footer_of(&play(&f, Vec::new()));
    assert!(footer.contains("2 strays"), "{footer}");
    assert!(footer.contains("minifactory status"), "{footer}");
}

#[test]
fn read_only_binds_no_act_on_any_item_kind_and_the_footer_says_so() {
    let f = acting();
    let before = refs(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut tried = 0;
    for section in Section::ALL {
        for item in items(&snapshot, section, f.now) {
            for c in ACT_KEYS.chars().chain("123456789".chars()) {
                let keys = cat(vec![goto(&f, section, &item.id), typed(&c.to_string())]);
                let screen = play_as(&f, Actor::Human, true, keys);
                assert!(
                    !prompt_shown(&screen),
                    "{section:?} {} {c}:\n{screen}",
                    item.id
                );
                let footer = footer_of(&screen);
                assert!(footer.contains("read-only"), "{footer}");
                for key in ["a answer", "v validate", "v accept", "u release", "h hold"] {
                    assert!(!footer.contains(key), "{footer}");
                }
                // Even a full script of an act, with its `y`, writes nothing.
                tried += 1;
            }
        }
    }
    assert!(tried > 100, "{tried}");
    for (name, keys) in act_keys(&f) {
        play_as(&f, Actor::Human, true, with_y(keys));
        assert_eq!(refs(&f), before, "{name}");
    }
    // The control: the same keys act when the view is not read-only.
    assert!(bound(Section::Waiting, "QST-0001").contains('a'));
    let screen = play(
        &f,
        cat(vec![goto(&f, Section::Waiting, "QST-0001"), typed("a")]),
    );
    assert!(prompt_shown(&screen), "{screen}");
}

fn detail_screen(f: &Fixture, section: Section, id: &str, read_only: bool) -> String {
    let mut app = App::new(read(&f.store, f.now).expect("reads"));
    if read_only {
        app = app.read_only();
    }
    for event in goto(f, section, id) {
        app.press(event);
    }
    f.here(|| app.press(key(ENTER)));
    let mut terminal = Terminal::new(TestBackend::new(200, 60)).expect("terminal");
    terminal.draw(|frame| draw(frame, &app)).expect("draws");
    screen_of(&terminal)
}

#[test]
fn the_detail_names_the_commands_kept_outside_the_view_and_the_keys_of_the_item() {
    let f = seeded();
    let screen = detail_screen(&f, Section::Queued, "MIS-0002", false);
    for command in [
        "minifactory run MIS-0002",
        "minifactory run MIS-0002 --step",
        "h  minifactory mission hold MIS-0002 \"<reason>\" --next \"minifactory mission release MIS-0002\"",
    ] {
        assert!(screen.contains(command), "{command:?} missing:\n{screen}");
    }
    let screen = detail_screen(&f, Section::Waiting, "QST-0001", false);
    assert!(
        screen.contains("a  minifactory answer QST-0001 \"<answer>\""),
        "{screen}"
    );
    assert!(!screen.contains("the view only reads"), "{screen}");
    // Read-only, the detail goes on naming the commands to type.
    let screen = detail_screen(&f, Section::Waiting, "QST-0001", true);
    assert!(screen.contains("the view only reads"), "{screen}");
    assert!(screen.contains("minifactory answer QST-0001"), "{screen}");
    let screen = detail_screen(&f, Section::Queued, "MIS-0002", true);
    assert!(
        screen.contains("minifactory run MIS-0002 --step"),
        "{screen}"
    );
    // The merge is a step of `run`: no command of its own is named (DEC-0040).
    assert!(!screen.contains("minifactory merge"), "{screen}");
}

/// The detail of the running session SES-0001 on a terminal of `height` lines, its log
/// holding twenty lines.
fn logged_detail(height: u16) -> String {
    let f = super::tests::logged_for_screen(20);
    let mut app = App::new(read(&f.store, f.now).expect("reads"));
    for event in goto(&f, Section::Running, "SES-0001") {
        app.press(event);
    }
    f.here(|| app.press(key(ENTER)));
    let mut terminal = Terminal::new(TestBackend::new(200, height)).expect("terminal");
    terminal.draw(|frame| draw(frame, &app)).expect("draws");
    screen_of(&terminal)
}

#[test]
fn the_detail_screen_shows_the_last_ten_lines_of_the_log_when_there_is_room() {
    let screen = logged_detail(60);
    let shown: Vec<&str> = screen.lines().filter(|l| l.contains("log line")).collect();
    assert_eq!(shown.len(), 10, "{screen}");
    assert!(
        shown[0].contains("log line 11") && shown[9].contains("log line 20"),
        "{screen}"
    );
}

#[test]
fn on_a_short_screen_the_detail_shows_as_many_of_the_newest_lines_as_fit() {
    let tall = logged_detail(60);
    let short = logged_detail(18);
    let shown: Vec<&str> = short.lines().filter(|l| l.contains("log line")).collect();
    assert!(!shown.is_empty() && shown.len() < 10, "{short}");
    assert!(
        shown.last().expect("a line").contains("log line 20"),
        "{short}"
    );
    assert!(tall.lines().count() > short.lines().count());
}
