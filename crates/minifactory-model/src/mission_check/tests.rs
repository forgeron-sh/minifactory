use super::*;

const MISSION: &str = r#"+++
id = "MIS-0001"
title = "T"
touches = [
  "crates/a/src/**",
  "crates/a/tests/**",
  "Cargo.lock",
]
+++

## Objective

Something.

## Milestones

1. **First.** One.
2. **Second.** Two.

## Checklist

- [ ] 1. not a milestone
"#;

fn touches() -> Vec<String> {
    parse_mission(MISSION).unwrap().touches
}

fn changed(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        from: None,
    }
}

fn commit(id: &str, subject: &str, paths: &[&str]) -> LoggedCommit {
    LoggedCommit {
        id: id.to_owned(),
        subject: subject.to_owned(),
        paths: paths.iter().map(|path| (*path).to_owned()).collect(),
    }
}

/// Two milestones, each with its tests committed before its code.
fn good_log() -> Vec<LoggedCommit> {
    vec![
        commit(
            "c1",
            "MIS-0001 milestone 1 tests: x",
            &["crates/a/tests/x.rs"],
        ),
        commit("c2", "MIS-0001 milestone 1: x", &["crates/a/src/x.rs"]),
        commit(
            "c3",
            "MIS-0001 milestone 2 tests: y",
            &["crates/a/src/y/tests.rs", "crates/a/src/y.rs"],
        ),
        commit("c4", "MIS-0001 milestone 2: y", &["crates/a/src/y.rs"]),
        commit(
            "c5",
            "MIS-0001: report",
            &["work/missions/MIS-0001-t/report.md"],
        ),
    ]
}

struct World {
    folder: String,
    touches: Vec<String>,
    milestones: usize,
    changed: Vec<Changed>,
    commits: Vec<LoggedCommit>,
    sources: Vec<SourcePair>,
    lock_before: Option<String>,
    lock_after: Option<String>,
    report: Option<String>,
}

impl World {
    fn good() -> Self {
        Self {
            folder: "work/missions/MIS-0001-t".to_owned(),
            touches: touches(),
            milestones: 2,
            changed: vec![
                changed("crates/a/src/x.rs"),
                changed("crates/a/tests/x.rs"),
                changed("crates/a/src/y.rs"),
                changed("crates/a/src/y/tests.rs"),
            ],
            commits: good_log(),
            sources: vec![SourcePair {
                path: "crates/a/tests/x.rs".to_owned(),
                before: Some("#[test]\nfn old() {}\n".to_owned()),
                after: Some("#[test]\nfn old() {}\n\n#[test]\nfn new() {}\n".to_owned()),
            }],
            lock_before: Some(LOCK.to_owned()),
            lock_after: Some(LOCK.to_owned()),
            report: Some("# Report\n\nAll good.\n".to_owned()),
        }
    }

    fn check(&self) -> Vec<Breach> {
        check(&MissionCheck {
            folder: &self.folder,
            touches: &self.touches,
            milestones: self.milestones,
            changed: &self.changed,
            commits: &self.commits,
            sources: &self.sources,
            lock_before: self.lock_before.as_deref(),
            lock_after: self.lock_after.as_deref(),
            report: self.report.as_deref(),
        })
    }
}

const LOCK: &str = r#"version = 4

[[package]]
name = "minifactory-model"
version = "0.1.0"

[[package]]
name = "serde"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;

#[test]
fn the_mission_file_gives_its_touches_and_the_number_of_its_milestones() {
    let mission = parse_mission(MISSION).unwrap();
    assert_eq!(
        mission.touches,
        ["crates/a/src/**", "crates/a/tests/**", "Cargo.lock"]
    );
    assert_eq!(mission.milestones, 2);
    for bad in [
        "no front matter",
        "+++\ntouches = 3\n+++\n",
        "+++\nid = \"x\"\n",
    ] {
        assert!(parse_mission(bad).is_err(), "{bad}");
    }
    // A mission without touches touches nothing.
    assert_eq!(
        parse_mission("+++\nid = \"MIS-0002\"\n+++\n").unwrap(),
        MissionFile {
            touches: Vec::new(),
            milestones: 0
        }
    );
}

#[test]
fn a_mission_branch_that_breaks_no_rule_passes() {
    assert_eq!(World::good().check(), []);
}

#[test]
fn a_file_outside_touches_is_named() {
    let mut world = World::good();
    world.changed.push(changed("crates/b/src/lib.rs"));
    let found = world.check();
    assert_eq!(
        found,
        [Breach::OutsideTouches {
            path: "crates/b/src/lib.rs".to_owned()
        }]
    );
    assert_eq!(
        found[0].to_string(),
        "crates/b/src/lib.rs: changed, and outside the mission's touches"
    );
}

/// The coder writes its report and notes in the mission's folder (CLAUDE.md), which no
/// mission lists in its touches.
#[test]
fn the_missions_own_folder_is_inside_whatever_touches_says() {
    let mut world = World::good();
    world
        .changed
        .push(changed("work/missions/MIS-0001-t/report.md"));
    world
        .changed
        .push(changed("work/missions/MIS-0001-t/notes/checks.md"));
    assert_eq!(world.check(), []);
    // Another mission's folder, or one whose name only starts the same, is not.
    world
        .changed
        .push(changed("work/missions/MIS-0001-tx/report.md"));
    world
        .changed
        .push(changed("work/missions/MIS-0002-u/report.md"));
    assert_eq!(world.check().len(), 2);
}

#[test]
fn a_rename_whose_new_path_is_outside_touches_is_named() {
    let mut world = World::good();
    world.changed.push(Changed {
        path: "docs/x.rs".to_owned(),
        from: Some("crates/a/src/old.rs".to_owned()),
    });
    assert_eq!(
        world.check(),
        [Breach::OutsideTouches {
            path: "docs/x.rs".to_owned()
        }]
    );
    // Moving a file in from outside changes the outside too.
    let mut world = World::good();
    world.changed.push(Changed {
        path: "crates/a/src/new.rs".to_owned(),
        from: Some("docs/old.rs".to_owned()),
    });
    assert_eq!(
        world.check(),
        [Breach::OutsideTouches {
            path: "docs/old.rs".to_owned()
        }]
    );
}

#[test]
fn a_milestone_whose_first_commit_changes_code_and_no_test_is_named() {
    let mut world = World::good();
    world.commits.swap(0, 1);
    let found = world.check();
    assert_eq!(
        found,
        [Breach::CodeBeforeTests {
            milestone: 1,
            commit: "c2".to_owned()
        }]
    );
    assert!(
        found[0].to_string().starts_with("milestone 1: c2 "),
        "{}",
        found[0]
    );
}

/// A commit with no code first does not open a way around the rule: what counts is the
/// first commit of the milestone that changes code.
#[test]
fn code_before_tests_is_named_after_a_first_commit_with_no_code() {
    let mut world = World::good();
    world.commits.splice(
        0..2,
        [
            commit("c0", "MIS-0001 milestone 1: docs", &["docs/a.md"]),
            commit("c2", "MIS-0001 milestone 1: x", &["crates/a/src/x.rs"]),
            commit(
                "c1",
                "MIS-0001 milestone 1 tests: x",
                &["crates/a/tests/x.rs"],
            ),
        ],
    );
    assert_eq!(
        world.check(),
        [Breach::CodeBeforeTests {
            milestone: 1,
            commit: "c2".to_owned()
        }]
    );
    // Code that never gets a test fails the same way.
    world.commits.remove(2);
    assert_eq!(
        world.check(),
        [Breach::CodeBeforeTests {
            milestone: 1,
            commit: "c2".to_owned()
        }]
    );
}

/// An attribute wrapped over several lines between `#[test]` and the `fn` keeps the test
/// seen.
#[test]
fn a_test_with_a_wrapped_attribute_is_still_seen() {
    let mut world = World::good();
    world.sources[0].before =
        Some("#[test]\n#[should_panic(\n    expected = \"boom\"\n)]\nfn old() {}\n".to_owned());
    world.sources[0].after = Some(
        "#[test]\n#[ignore = \"slow\"]\n#[should_panic(\n    expected = \"boom\"\n)]\nfn old() {}\n#[test]\nfn new() {}\n".to_owned(),
    );
    assert_eq!(
        world.check(),
        [Breach::TestIgnored {
            name: "old".to_owned(),
            path: "crates/a/tests/x.rs".to_owned()
        }]
    );
}

#[test]
fn a_milestone_squashed_into_one_commit_is_named() {
    let mut world = World::good();
    world.commits = vec![
        commit(
            "c1",
            "MIS-0001 milestone 1 tests: x",
            &["crates/a/tests/x.rs"],
        ),
        commit("c2", "MIS-0001 milestone 1: x", &["crates/a/src/x.rs"]),
        commit(
            "c3",
            "MIS-0001 milestone 2: all of it",
            &["crates/a/src/y/tests.rs", "crates/a/src/y.rs"],
        ),
    ];
    assert_eq!(
        world.check(),
        [Breach::TestsAndCodeInOneCommit {
            milestone: 2,
            commit: "c3".to_owned()
        }]
    );
}

#[test]
fn a_milestone_no_commit_names_is_named() {
    let mut world = World::good();
    world.milestones = 3;
    assert_eq!(
        world.check(),
        [Breach::MilestoneWithoutCommit { milestone: 3 }]
    );
}

#[test]
fn a_milestone_with_no_code_needs_no_test() {
    let mut world = World::good();
    world.milestones = 3;
    world.commits.push(commit(
        "c6",
        "MIS-0001 milestone 3: the instructions",
        &["docs/a.md"],
    ));
    assert_eq!(world.check(), []);
}

#[test]
fn a_removed_test_is_named() {
    let mut world = World::good();
    world.sources[0].after = Some("#[test]\nfn new() {}\n".to_owned());
    let found = world.check();
    assert_eq!(
        found,
        [Breach::TestRemoved {
            name: "old".to_owned(),
            path: "crates/a/tests/x.rs".to_owned()
        }]
    );
    // A deleted file takes its tests with it.
    world.sources[0].after = None;
    assert_eq!(world.check().len(), 1);
}

fn removed_old(world: &mut World, report: &str) -> Vec<Breach> {
    world.sources[0].after = Some("#[test]\nfn new() {}\n".to_owned());
    world.report = Some(report.to_owned());
    world.check()
}

#[test]
fn a_removed_test_the_report_lists_with_a_reason_is_accepted() {
    let mut world = World::good();
    let report = "# Report\n\n## Tests removed\n\n- `old`: the git-refs state it covered is gone.\n\n## Next\n";
    assert_eq!(removed_old(&mut world, report), []);
    // Any heading level, any case.
    let report = "# Report\n\n### tests REMOVED\n\nold: retired with its behaviour\n";
    assert_eq!(removed_old(&mut world, report), []);
    // A deleted file takes its tests with it.
    world.sources[0].after = None;
    assert_eq!(world.check(), []);
}

#[test]
fn a_removed_test_with_no_usable_line_is_refused_with_the_hint() {
    let mut world = World::good();
    let reports = [
        "# Report\n\nAll good.\n",
        "# Report\n\n## Tests removed\n\n- `old`\n",
        "# Report\n\n## Tests removed\n\n- old: old\n",
        "# Report\n\n## Tests removed\n\nNone.\n\n## Other\n\n- old: it goes.\n",
        "# Report\n\n- old: it goes.\n\n## Tests removed\n\nNone.\n",
    ];
    for report in reports {
        let found = removed_old(&mut world, report);
        assert_eq!(
            found,
            [Breach::TestRemoved {
                name: "old".to_owned(),
                path: "crates/a/tests/x.rs".to_owned()
            }],
            "{report}"
        );
        assert!(found[0].to_string().contains("Tests removed"));
    }
    world.report = None;
    assert_eq!(world.check().len(), 1);
}

#[test]
fn a_listed_name_that_is_part_of_a_longer_test_name_accepts_nothing() {
    let mut world = World::good();
    let report = "## Tests removed\n\n- old_extra: it goes.\n- older: it goes.\n";
    assert_eq!(removed_old(&mut world, report).len(), 1);
    // The listed short name does not hide the removal of the longer one.
    world.sources[0].before = Some("#[test]\nfn old() {}\n#[test]\nfn old_extra() {}\n".to_owned());
    world.sources[0].after = Some("#[test]\nfn old() {}\n".to_owned());
    world.report = Some("## Tests removed\n\n- old: it goes.\n".to_owned());
    assert_eq!(
        world.check(),
        [Breach::TestRemoved {
            name: "old_extra".to_owned(),
            path: "crates/a/tests/x.rs".to_owned()
        }]
    );
}

#[test]
fn one_line_accepts_a_removed_test_of_the_same_name_in_two_files() {
    let mut world = World::good();
    world.sources = ["crates/a/tests/x.rs", "crates/a/tests/z.rs"]
        .map(|path| SourcePair {
            path: path.to_owned(),
            before: Some("#[test]\nfn old() {}\n".to_owned()),
            after: Some(String::new()),
        })
        .to_vec();
    world.report = Some("## Tests removed\n\n- old: it goes.\n".to_owned());
    assert_eq!(world.check(), []);
    world.report = Some("## Tests removed\n\n- other: it goes.\n".to_owned());
    assert_eq!(world.check().len(), 2);
}

#[test]
fn a_newly_ignored_test_is_refused_even_when_listed() {
    let mut world = World::good();
    world.sources[0].after = Some("#[test]\n#[ignore]\nfn old() {}\n".to_owned());
    world.report = Some("## Tests removed\n\n- old: it goes.\n".to_owned());
    assert_eq!(
        world.check(),
        [Breach::TestIgnored {
            name: "old".to_owned(),
            path: "crates/a/tests/x.rs".to_owned()
        }]
    );
}

#[test]
fn a_test_moved_to_another_changed_file_is_not_removed() {
    let mut world = World::good();
    world.sources[0].after = Some(String::new());
    world.sources.push(SourcePair {
        path: "crates/a/tests/y.rs".to_owned(),
        before: None,
        after: Some("#[cfg(test)]\nmod t {\n    #[test]\n    fn old() {}\n}\n".to_owned()),
    });
    assert_eq!(world.check(), []);
}

#[test]
fn a_test_that_gains_ignore_is_named() {
    let mut world = World::good();
    world.sources[0].after = Some(
        "#[test]\n#[ignore = \"slow\"]\nfn old() {}\n\n#[ignore]\n#[tokio::test]\nasync fn new() {}\n"
            .to_owned(),
    );
    assert_eq!(
        world.check(),
        [
            Breach::TestIgnored {
                name: "new".to_owned(),
                path: "crates/a/tests/x.rs".to_owned()
            },
            Breach::TestIgnored {
                name: "old".to_owned(),
                path: "crates/a/tests/x.rs".to_owned()
            },
        ]
    );
    // One that was ignored already is not new.
    world.sources[0].before = world.sources[0].after.clone();
    assert_eq!(world.check(), []);
}

#[test]
fn an_added_package_the_report_does_not_name_is_named() {
    let mut world = World::good();
    let added = format!(
        "{LOCK}\n[[package]]\nname = \"left-pad\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n[[package]]\nname = \"minifactory-events\"\nversion = \"0.1.0\"\n"
    );
    world.lock_after = Some(added);
    let found = world.check();
    assert_eq!(
        found,
        [Breach::DependencyWithoutReason {
            package: "left-pad".to_owned()
        }]
    );
    assert_eq!(
        found[0].to_string(),
        "Cargo.lock: left-pad is added, and the report's dependencies section does not name it"
    );
    // Named elsewhere in the report is not enough.
    world.report = Some("# Report\n\nleft-pad is used.\n\n## Dependencies\n\nNone.\n".to_owned());
    assert_eq!(world.check().len(), 1);
    // Named in its section, with a reason, it passes; a longer name does not count.
    world.report = Some(
        "# Report\n\n## Dependencies\n\n- `left-pad-extra`: no.\n- `left-pad`: pads the column.\n\n## Next\n".to_owned(),
    );
    assert_eq!(world.check(), []);
    world.report = Some(
        "# Report\n\n## Dependencies\n\n- `left-pad-extra`: no.\n\n## Next\n\nleft-pad\n"
            .to_owned(),
    );
    assert_eq!(world.check().len(), 1);
    // No report at all.
    world.report = None;
    assert_eq!(world.check().len(), 1);
}

#[test]
fn test_and_code_paths_are_told_apart() {
    for test in [
        "crates/a/tests/cli/run.rs",
        "crates/a/src/run/tests.rs",
        "crates/a/src/view/draw_tests.rs",
        "tests/x.rs",
    ] {
        assert_eq!(kind_of(test), PathKind::Test, "{test}");
    }
    for code in ["crates/a/src/run.rs", "src/main.rs", "build.rs"] {
        assert_eq!(kind_of(code), PathKind::Code, "{code}");
    }
    for other in ["README.md", "Cargo.toml", ".github/workflows/ci.yml"] {
        assert_eq!(kind_of(other), PathKind::Other, "{other}");
    }
}
