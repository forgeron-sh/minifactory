//! MIS-0043 milestone 2: `minifactory view --all` without a terminal prints one line per
//! project of `projects.toml`, and writes nothing.

use std::path::{Path, PathBuf};

use minifactory_model::Declaration;
use serde_json::Value;
use tempfile::TempDir;

use crate::common::*;

/// A configuration directory of its own, and the places the projects live.
struct World {
    root: TempDir,
    /// One server for every project of the world, a project of its own for each.
    served: crate::support::Served,
    token: String,
    next: std::cell::Cell<u32>,
}

impl World {
    fn new() -> Self {
        let served = crate::support::Served::start("w1");
        let slugs: Vec<String> = (1..=8).map(|n| format!("w{n}")).collect();
        for slug in &slugs[1..] {
            served.server.create_project(slug, None).unwrap();
        }
        let token = served
            .server
            .mint(
                minifactory_protocol::TokenKind::Human,
                "world",
                &slugs,
                None,
            )
            .unwrap()
            .token;
        crate::common::remember_token(&served.url, &token);
        Self {
            root: tempfile::tempdir().unwrap(),
            served,
            token,
            next: std::cell::Cell::new(1),
        }
    }

    fn config_dir(&self) -> PathBuf {
        self.root.path().join("config")
    }

    fn file(&self) -> PathBuf {
        self.config_dir().join("minifactory").join("projects.toml")
    }

    fn write(&self, text: &str) {
        std::fs::create_dir_all(self.file().parent().unwrap()).unwrap();
        std::fs::write(self.file(), text).unwrap();
    }

    /// Makes the repository at `path` a project of the world's server, under a slug of its
    /// own.
    fn connect(&self, path: &Path) {
        let slug = format!("w{}", self.next.get());
        self.next.set(self.next.get() + 1);
        git(
            path,
            &[
                "config",
                "minifactory.server",
                &format!("{}/p/{slug}", self.served.url),
            ],
        );
    }

    /// A repository with `ready` missions validated and `drafts` left as drafts.
    fn project(&self, name: &str, ready: u32, drafts: u32) -> PathBuf {
        let path = self.root.path().join(name);
        std::fs::create_dir(&path).unwrap();
        git(&path, &["init", "-q"]);
        self.connect(&path);
        let store = crate::common::open(&path);
        for n in 0..ready + drafts {
            let (id, _) = mission(&store, &format!("mission {n}"), 1);
            if n < ready {
                declare(&store, id, vec![Declaration::Validate]);
            }
        }
        path
    }

    /// `minifactory <args>` in `dir`, with this world's configuration directory.
    fn run(&self, dir: &Path, args: &[&str]) -> Run {
        let output = minifactory(dir)
            .args(args)
            .env("XDG_CONFIG_HOME", self.config_dir())
            .env("HOME", self.root.path())
            .env("MINIFACTORY_TOKEN", &self.token)
            .output()
            .unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn projects(&self, entries: &[(&str, &Path)]) {
        let text: String = entries
            .iter()
            .map(|(name, path)| {
                format!(
                    "[[projects]]\nname = \"{name}\"\npath = \"{}\"\n\n",
                    path.display()
                )
            })
            .collect();
        self.write(&text);
    }
}

#[test]
fn it_prints_one_line_per_project_in_file_order_with_each_projects_own_counts() {
    let world = World::new();
    let alpha = world.project("alpha", 2, 0);
    let beta = world.project("beta", 0, 1);
    let gone = world.root.path().join("gone");
    world.projects(&[("alpha", &alpha), ("beta", &beta), ("gone", &gone)]);
    let run = world.run(world.root.path(), &["view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let lines: Vec<&str> = run.stdout.lines().collect();
    // The unreadable project has an `error` line after its own.
    assert_eq!(lines.len(), 4, "{}", run.stdout);
    assert_eq!(
        lines[0],
        format!(
            "project alpha running 0 waiting 0 queued 2 done 0 strays 0 {}",
            alpha.display()
        )
    );
    assert_eq!(
        lines[1],
        format!(
            "project beta running 0 waiting 1 queued 0 done 0 strays 0 {}",
            beta.display()
        )
    );
    assert_eq!(
        lines[2],
        format!("project gone unreadable {}", gone.display())
    );
    assert!(lines[3].starts_with("error "), "{}", lines[3]);
}

#[test]
fn json_gives_one_object_per_project_with_its_counts_and_its_error() {
    let world = World::new();
    let alpha = world.project("alpha", 2, 1);
    let gone = world.root.path().join("gone");
    world.projects(&[("alpha", &alpha), ("gone", &gone)]);
    let run = world.run(world.root.path(), &["--json", "view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    let list = value["projects"].as_array().unwrap();
    assert_eq!(list.len(), 2, "{value}");
    assert_eq!(list[0]["name"], "alpha");
    assert_eq!(list[0]["path"], alpha.display().to_string());
    assert_eq!(list[0]["running"], 0);
    assert_eq!(list[0]["waiting"], 1);
    assert_eq!(list[0]["queued"], 2);
    assert_eq!(list[0]["strays"], 0);
    assert_eq!(list[0]["error"], Value::Null);
    assert_eq!(list[1]["name"], "gone");
    assert!(
        list[1]["error"].as_str().is_some_and(|e| !e.is_empty()),
        "{value}"
    );
    for key in [
        "name", "path", "running", "waiting", "queued", "strays", "error",
    ] {
        assert!(list[1].get(key).is_some(), "{key} in {}", list[1]);
    }
}

#[test]
fn a_path_outside_any_repository_is_one_unreadable_line_and_the_others_are_shown() {
    let world = World::new();
    let alpha = world.project("alpha", 1, 0);
    let plain = world.root.path().join("plain");
    std::fs::create_dir(&plain).unwrap();
    world.projects(&[("plain", &plain), ("alpha", &alpha)]);
    let run = world.run(world.root.path(), &["view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{}", run.stdout);
    assert_eq!(
        lines[0],
        format!("project plain unreadable {}", plain.display())
    );
    assert!(lines[1].starts_with("error "), "{}", lines[1]);
    assert!(
        lines[2].starts_with("project alpha running 0 waiting 0 queued 1 "),
        "{}",
        lines[2]
    );
}

#[test]
fn it_runs_from_a_directory_outside_any_repository_and_opens_no_store_from_it() {
    let world = World::new();
    let alpha = world.project("alpha", 2, 0);
    world.projects(&[("alpha", &alpha)]);
    let outside = tempfile::tempdir().unwrap();
    let run = world.run(outside.path(), &["view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "project alpha running 0 waiting 0 queued 2 done 0 strays 0 {}\n",
            alpha.display()
        )
    );
    // From inside another repository, that repository is not listed either.
    let other = world.project("other", 0, 3);
    let run = world.run(&other, &["view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
    assert!(!run.stdout.contains("other"), "{}", run.stdout);
}

#[test]
fn each_refusal_of_the_file_is_one_line_naming_it_and_prints_nothing() {
    let world = World::new();
    let file = world.file().display().to_string();
    // A file that is not there.
    let run = world.run(world.root.path(), &["view", "--all"]);
    let line = run.assert_one_line_error();
    assert!(line.contains(&file), "{line}");
    assert!(line.contains("[[projects]]"), "{line}");
    assert!(line.contains("path = \"/"), "{line}");
    assert_eq!(run.stdout, "");
    for (text, needle) in [
        ("", "no project"),
        ("[[projects]]\npath = \"relative/dir\"\n", "not absolute"),
        ("[[projects]]\npath = \"/a\"\nbranch = \"x\"\n", "branch"),
        (
            "[[projects]]\npath = \"/a/app\"\n\n[[projects]]\npath = \"/b/app\"\n",
            "/b/app",
        ),
        ("[[projects\n", "not valid TOML"),
    ] {
        world.write(text);
        for args in [&["view", "--all"][..], &["--json", "view", "--all"][..]] {
            let run = world.run(world.root.path(), args);
            let line = run.assert_one_line_error();
            assert!(line.contains(&file), "{text:?}: {line}");
            assert!(line.contains(needle), "{text:?}: {line}");
            assert!(!run.stdout.contains("running"), "{}", run.stdout);
        }
    }
}

/// Every file under `dir` with its bytes.
fn files_of(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in std::fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                found.push(format!(
                    "{} {}",
                    path.display(),
                    String::from_utf8_lossy(&bytes)
                ));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn it_writes_nothing_in_any_project_or_in_the_configuration_directory() {
    let world = World::new();
    let alpha = world.project("alpha", 2, 1);
    let beta = world.project("beta", 0, 1);
    let plain = world.root.path().join("plain");
    std::fs::create_dir(&plain).unwrap();
    world.projects(&[("alpha", &alpha), ("beta", &beta), ("plain", &plain)]);
    let before = (
        state_of(&alpha),
        state_of(&beta),
        refs(&alpha),
        refs(&beta),
        files_of(&world.config_dir()),
        files_of(&plain),
    );
    assert!(!before.2.is_empty(), "the projects hold refs");
    for args in [&["view", "--all"][..], &["--json", "view", "--all"][..]] {
        let run = world.run(world.root.path(), args);
        assert_eq!(run.code, 0, "{}", run.stderr);
    }
    let after = (
        state_of(&alpha),
        state_of(&beta),
        refs(&alpha),
        refs(&beta),
        files_of(&world.config_dir()),
        files_of(&plain),
    );
    assert_eq!(before, after);
}

// MIS-0056 milestone 3: a done mission whose branch is merged is not queued.

/// A project with one commit and MIS-0001 done, with its branch holding `own` commits
/// the base lacks.
fn done_project(world: &World, own: bool) -> PathBuf {
    let path = world.root.path().join("done");
    std::fs::create_dir(&path).unwrap();
    git(&path, &["init", "-q"]);
    world.connect(&path);
    write_file(&path, "README.md", "code\n");
    git(&path, &["add", "README.md"]);
    git(&path, &["commit", "-q", "-m", "code"]);
    let store = crate::common::open(&path);
    let (id, milestones) = mission(&store, "done", 1);
    to_review(&store, id, &milestones);
    declare(&store, id, vec![Declaration::Valid]);
    git(&path, &["branch", "minifactory/MIS-0001"]);
    if own {
        git(&path, &["checkout", "-q", "minifactory/MIS-0001"]);
        write_file(&path, "work.txt", "work\n");
        git(&path, &["add", "work.txt"]);
        git(&path, &["commit", "-q", "-m", "work"]);
        git(&path, &["checkout", "-q", "-"]);
    }
    path
}

#[test]
fn a_done_mission_merged_into_the_base_is_not_queued_and_one_with_work_of_its_own_is() {
    let world = World::new();
    let merged = done_project(&world, false);
    world.projects(&[("merged", &merged)]);
    let run = world.run(world.root.path(), &["view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("queued 0"), "{}", run.stdout);
    std::fs::remove_dir_all(&merged).unwrap();
    let ahead = done_project(&world, true);
    world.projects(&[("ahead", &ahead)]);
    let run = world.run(world.root.path(), &["view", "--all"]);
    assert!(run.stdout.contains("queued 1"), "{}", run.stdout);
}

#[test]
fn a_project_on_an_unborn_base_is_listed_with_its_counts_and_the_mission_queued() {
    let world = World::new();
    let ahead = done_project(&world, true);
    git(&ahead, &["checkout", "-q", "--orphan", "unborn"]);
    world.projects(&[("ahead", &ahead)]);
    let run = world.run(world.root.path(), &["view", "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("queued 1"), "{}", run.stdout);
    assert!(!run.stdout.contains("unreadable"), "{}", run.stdout);
}
