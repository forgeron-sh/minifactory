//! MIS-0043 milestone 2: each project read on its own, on stores made as the view's tests
//! make them.

use std::path::Path;
use std::process::Command;

use minifactory_model::Timestamp;
use serde_json::json;

use super::model::{Counts, Line, read_all};
use super::projects::Project;
use crate::view::tests::{Fixture, seeded};

fn project(name: &str, path: &Path) -> Project {
    Project {
        name: name.to_owned(),
        path: path.to_path_buf(),
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8(output.stdout)
        .expect("utf8")
        .trim()
        .to_owned()
}

/// Makes the project of `f` fail to read: its repository records a server nobody answers.
pub(super) fn lose(f: &Fixture, _id: &str) {
    f.served.cut_off();
    git(
        f.path(),
        &["config", "minifactory.server", "http://127.0.0.1:1/p/demo"],
    );
}

fn corrupt(f: &Fixture) {
    f.mission("Lost", 1);
    lose(f, "MIS-0001");
}

fn counts(line: &Line) -> Counts {
    line.state.clone().expect("readable")
}

#[test]
fn a_readable_project_has_the_counts_view_reads() {
    let f = seeded();
    let lines = read_all(&[project("seeded", f.path())], f.now);
    let snapshot = crate::view::model::read(&f.store, f.now).expect("reads");
    assert_eq!(lines.len(), 1);
    assert_eq!(
        counts(&lines[0]),
        Counts {
            running: snapshot.running_count(),
            waiting: crate::view::model::count(&snapshot, crate::view::model::Section::Waiting),
            queued: snapshot.queued.len(),
            done: snapshot.done_total,
            strays: snapshot.strays.len(),
        }
    );
    // The fixture's own words: two sessions run, two missions wait (a held one with a question, and a draft), one mission queues.
    assert_eq!(
        (
            counts(&lines[0]).running,
            counts(&lines[0]).waiting,
            counts(&lines[0]).queued
        ),
        (2, 2, 1)
    );
    assert_eq!(lines[0].name, "seeded");
    assert_eq!(lines[0].path, f.path());
}

#[test]
fn the_text_of_a_readable_line_has_the_counts_then_the_path() {
    let line = Line {
        name: "app".to_owned(),
        path: "/src/app".into(),
        state: Ok(Counts {
            running: 2,
            waiting: 3,
            queued: 1,
            done: 0,
            strays: 0,
        }),
    };
    assert_eq!(
        line.text(),
        "app  ● 2 running  ◆ 3 waiting  1 queued  0 done  /src/app"
    );
    let stray = Line {
        state: Ok(Counts {
            strays: 4,
            ..counts(&line)
        }),
        ..line
    };
    assert_eq!(
        stray.text(),
        "app  ● 2 running  ◆ 3 waiting  1 queued  0 done  ! 4 strays  /src/app"
    );
}

#[test]
fn the_text_of_an_unreadable_line_has_the_error_on_one_line_then_the_path() {
    let line = Line {
        name: "gone".to_owned(),
        path: "/src/gone".into(),
        state: Err("the path does not exist".to_owned()),
    };
    assert_eq!(
        line.text(),
        "gone  ✗ unreadable: the path does not exist  /src/gone"
    );
}

#[test]
fn the_json_of_a_line_has_every_field_and_a_null_error_when_readable() {
    let line = Line {
        name: "app".to_owned(),
        path: "/src/app".into(),
        state: Ok(Counts {
            running: 2,
            waiting: 3,
            queued: 1,
            done: 0,
            strays: 5,
        }),
    };
    assert_eq!(
        line.json(),
        json!({"name": "app", "path": "/src/app", "running": 2, "waiting": 3,
               "queued": 1, "strays": 5, "error": null})
    );
    let bad = Line {
        state: Err("boom".to_owned()),
        ..line
    };
    let value = bad.json();
    assert_eq!(value["error"], "boom");
    assert_eq!(value["name"], "app");
    assert_eq!(value["running"], serde_json::Value::Null);
}

#[test]
fn a_missing_path_a_path_outside_a_repository_and_a_corrupt_store_are_unreadable_and_the_others_are_read()
 {
    let good = seeded();
    let broken = Fixture::empty();
    corrupt(&broken);
    let outside = tempfile::tempdir().expect("tempdir");
    let gone = outside.path().join("gone");
    let projects = [
        project("missing", &gone),
        project("good", good.path()),
        project("outside", outside.path()),
        project("broken", broken.path()),
        project("good-again", good.path()),
    ];
    let lines = read_all(&projects, good.now);
    let names: Vec<&str> = lines.iter().map(|line| line.name.as_str()).collect();
    assert_eq!(
        names,
        ["missing", "good", "outside", "broken", "good-again"]
    );
    for at in [0, 2, 3] {
        let line = &lines[at];
        let error = line.state.clone().expect_err("unreadable");
        assert!(!error.is_empty() && !error.contains('\n'), "{error:?}");
        let text = line.text();
        assert!(
            text.starts_with(&format!("{}  ✗ unreadable: ", line.name)),
            "{text}"
        );
        assert!(text.ends_with(&line.path.display().to_string()), "{text}");
        assert_eq!(text.lines().count(), 1, "{text}");
    }
    assert!(
        lines[0].text().contains("does not exist"),
        "{}",
        lines[0].text()
    );
    assert!(
        lines[2].text().contains("git repository"),
        "{}",
        lines[2].text()
    );
    for at in [1, 4] {
        assert_eq!(counts(&lines[at]).queued, 1);
    }
}

#[test]
fn the_store_is_opened_again_at_each_reading() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("later");
    let list = [project("later", &path)];
    let now = Timestamp::from_unix_seconds(1_000);
    assert!(read_all(&list, now)[0].state.is_err());
    std::fs::create_dir(&path).expect("mkdir");
    assert!(
        read_all(&list, now)[0].state.is_err(),
        "not a repository yet"
    );
    git(&path, &["init", "-q"]);
    let served = crate::support::Served::start("demo");
    served.connect(&path, "demo");
    assert_eq!(
        counts(&read_all(&list, now)[0]),
        Counts {
            running: 0,
            waiting: 0,
            queued: 0,
            done: 0,
            strays: 0
        }
    );
}

#[test]
fn the_first_read_of_a_project_of_200_entities_takes_a_few_seconds_at_most() {
    let f = seeded();
    for n in 0..100 {
        f.mission(&format!("Mission {n}"), 1);
    }
    let started = std::time::Instant::now();
    let snapshot = crate::view::model::read(&f.store, f.now).expect("reads");
    let took = started.elapsed();
    eprintln!("first read of 200+ entities: {took:?}");
    assert!(!snapshot.missions.is_empty());
    assert!(took < std::time::Duration::from_secs(5), "{took:?}");
}
