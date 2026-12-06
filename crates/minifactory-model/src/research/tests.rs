//! MIS-0206: the research entry, its staleness with a fixed clock, and its recheck.

use super::*;
use crate::role::Role;
use crate::stored::{Record, Stored};

const DAY: u64 = 86_400;

fn res() -> ResearchId {
    ResearchId::new(1)
}

fn at(days: u64) -> Timestamp {
    Timestamp::from_unix_seconds(days * DAY)
}

fn entry(kind: ResearchKind, sources: Vec<Source>) -> Research {
    Research::new(
        res(),
        "Queue throughput",
        "The queue holds 2k jobs per second.",
        kind,
        sources,
        Role::Author,
        at(0),
        Vec::new(),
    )
    .unwrap()
}

fn web() -> Source {
    Source::Web {
        url: "https://example.org/report".to_owned(),
    }
}

fn path(path: &str) -> Source {
    Source::Path {
        path: path.to_owned(),
    }
}

fn nothing() -> Changed {
    Changed::default()
}

#[test]
fn a_watch_past_its_period_is_stale_and_a_survey_within_its_period_is_current() {
    let periods = Periods::default();
    let age = periods.days(ResearchKind::Watch) + 1;
    assert!(periods.days(ResearchKind::Watch) < periods.days(ResearchKind::Survey));

    let watch = entry(ResearchKind::Watch, vec![web()]);
    assert!(matches!(
        watch.staleness(at(age), &periods, &nothing()),
        Staleness::Stale(StaleReason::Period { .. })
    ));

    let survey = entry(ResearchKind::Survey, vec![web()]);
    assert_eq!(
        survey.staleness(at(age), &periods, &nothing()),
        Staleness::Current
    );
}

#[test]
fn the_period_ends_after_its_last_day() {
    let periods = Periods::default();
    let days = periods.days(ResearchKind::Study);
    let study = entry(ResearchKind::Study, vec![web()]);
    assert_eq!(
        study.staleness(at(days), &periods, &nothing()),
        Staleness::Current
    );
    assert!(
        study
            .staleness(at(days + 1), &periods, &nothing())
            .is_stale()
    );
}

#[test]
fn a_benchmark_whose_cited_path_changed_is_stale_within_its_period() {
    let benchmark = entry(ResearchKind::Benchmark, vec![path("crates/queue/src")]);
    let changed = Changed {
        paths: vec!["crates/queue/src/lib.rs".to_owned()],
        ..Changed::default()
    };
    assert_eq!(
        benchmark.staleness(at(1), &Periods::default(), &changed),
        Staleness::Stale(StaleReason::SourceChanged {
            source: "crates/queue/src".to_owned()
        })
    );
}

#[test]
fn a_cited_path_that_was_renamed_is_a_changed_source() {
    let benchmark = entry(
        ResearchKind::Benchmark,
        vec![path("crates/queue/src/lib.rs")],
    );
    let changed = Changed {
        renamed: vec![(
            "crates/queue/src/lib.rs".to_owned(),
            "crates/jobs/src/lib.rs".to_owned(),
        )],
        ..Changed::default()
    };
    assert!(
        benchmark
            .staleness(at(1), &Periods::default(), &changed)
            .is_stale()
    );
}

#[test]
fn a_path_that_only_shares_a_prefix_is_not_a_changed_source() {
    let benchmark = entry(ResearchKind::Benchmark, vec![path("crates/queue")]);
    let changed = Changed {
        paths: vec!["crates/queue-extra/src/lib.rs".to_owned()],
        ..Changed::default()
    };
    assert_eq!(
        benchmark.staleness(at(1), &Periods::default(), &changed),
        Staleness::Current
    );
}

#[test]
fn a_cited_entry_that_changed_makes_the_research_stale() {
    let cited = EntityId::Research(ResearchId::new(2));
    let study = entry(ResearchKind::Study, vec![Source::Entry { id: cited }]);
    let changed = Changed {
        entries: vec![cited],
        ..Changed::default()
    };
    assert_eq!(
        study.staleness(at(1), &Periods::default(), &changed),
        Staleness::Stale(StaleReason::SourceChanged {
            source: cited.to_string()
        })
    );
}

#[test]
fn a_web_source_never_changes_by_itself() {
    let changed = Changed {
        paths: vec!["https://example.org/report".to_owned()],
        ..Changed::default()
    };
    let survey = entry(ResearchKind::Survey, vec![web()]);
    assert_eq!(
        survey.staleness(at(1), &Periods::default(), &changed),
        Staleness::Current
    );
}

#[test]
fn the_stale_among_cited_research_are_named() {
    let periods = Periods::default();
    let old = Research {
        id: ResearchId::new(3),
        ..entry(ResearchKind::Watch, vec![web()])
    };
    let fresh = Research {
        id: ResearchId::new(4),
        checked: at(100),
        ..entry(ResearchKind::Watch, vec![web()])
    };
    let now = at(100);
    assert_eq!(
        stale_among([&old, &fresh], now, &periods, &nothing()),
        vec![ResearchId::new(3)]
    );
}

#[test]
fn a_recheck_sets_current_and_keeps_the_old_finding_in_history() {
    let periods = Periods::default();
    let before = entry(ResearchKind::Watch, vec![web()]);
    let late = at(periods.days(ResearchKind::Watch) + 5);
    assert!(before.staleness(late, &periods, &nothing()).is_stale());

    let after = before
        .apply(&ResearchEvent::Rechecked {
            commit: None,
            research: res(),
            finding: "The queue holds 3k jobs per second.".to_owned(),
            sources: vec![web(), path("crates/queue")],
            at: late,
            by: Role::Steward,
        })
        .unwrap();

    assert_eq!(after.finding, "The queue holds 3k jobs per second.");
    assert_eq!(after.checked, late);
    assert_eq!(after.sources.len(), 2);
    assert_eq!(
        after.staleness(late, &periods, &nothing()),
        Staleness::Current
    );
    assert_eq!(after.history.len(), 1);
    assert_eq!(
        after.history[0].finding,
        "The queue holds 2k jobs per second."
    );
    assert_eq!(after.history[0].checked, at(0));
    assert_eq!(after.history[0].by, Role::Author);
}

#[test]
fn a_recheck_with_a_blank_finding_or_no_source_is_refused() {
    let before = entry(ResearchKind::Watch, vec![web()]);
    let event = |finding: &str, sources: Vec<Source>| ResearchEvent::Rechecked {
        commit: None,
        research: res(),
        finding: finding.to_owned(),
        sources,
        at: at(1),
        by: Role::Steward,
    };
    assert!(before.apply(&event(" ", vec![web()])).is_err());
    assert!(before.apply(&event("Still true.", Vec::new())).is_err());
}

#[test]
fn a_recheck_cannot_go_back_in_time() {
    let before = Research {
        checked: at(10),
        ..entry(ResearchKind::Watch, vec![web()])
    };
    let event = ResearchEvent::Rechecked {
        commit: None,
        research: res(),
        finding: "Same.".to_owned(),
        sources: vec![web()],
        at: at(9),
        by: Role::Steward,
    };
    assert!(before.apply(&event).is_err());
}

#[test]
fn an_event_of_another_research_is_refused() {
    let event = ResearchEvent::Rechecked {
        commit: None,
        research: ResearchId::new(2),
        finding: "Same.".to_owned(),
        sources: vec![web()],
        at: at(1),
        by: Role::Steward,
    };
    assert!(matches!(
        entry(ResearchKind::Watch, vec![web()]).apply(&event),
        Err(Refusal::OtherEntity { .. })
    ));
}

#[test]
fn a_new_entry_needs_a_title_a_finding_and_a_source() {
    let make = |title: &str, finding: &str, sources: Vec<Source>| {
        Research::new(
            res(),
            title,
            finding,
            ResearchKind::Study,
            sources,
            Role::Author,
            at(0),
            Vec::new(),
        )
    };
    assert!(make("T", "F", vec![web()]).is_ok());
    assert!(make(" ", "F", vec![web()]).is_err());
    assert!(make("T", " ", vec![web()]).is_err());
    assert!(make("T", "F", Vec::new()).is_err());
    assert!(make("T", "F", vec![path(" ")]).is_err());
}

#[test]
fn the_prefix_is_res_and_an_identifier_reads_back() {
    assert_eq!(res().to_string(), "RES-0001");
    assert_eq!(
        "RES-0007".parse::<EntityId>().unwrap(),
        EntityId::Research(ResearchId::new(7))
    );
}

#[test]
fn every_role_may_write_research() {
    let record = Record::Created(entry(ResearchKind::Study, vec![web()]));
    for role in Role::ALL {
        assert_eq!(Research::refused_for(&record, role), None, "{role:?}");
    }
}

#[test]
fn the_kinds_are_the_four_of_the_decision() {
    let names: Vec<_> = ResearchKind::ALL.iter().map(|k| k.as_str()).collect();
    assert_eq!(names, ["benchmark", "survey", "study", "watch"]);
}

#[test]
fn a_recheck_records_the_commit_it_read() {
    let after = entry(ResearchKind::Watch, vec![web()])
        .apply(&ResearchEvent::Rechecked {
            commit: Some("abc123".to_owned()),
            research: res(),
            finding: "Still true.".to_owned(),
            sources: vec![web()],
            at: at(3),
            by: Role::Steward,
        })
        .unwrap();
    assert_eq!(after.commit.as_deref(), Some("abc123"));
}
