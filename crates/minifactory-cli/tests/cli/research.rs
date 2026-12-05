//! MIS-0252: `minifactory research new`, `list` and `show` (DEC-0071).

use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_model::research::{Research, ResearchKind, Revision, Source};
use minifactory_model::{ResearchId, Timestamp};
use minifactory_store::Record;

use crate::common::*;

const DAY: u64 = 86_400;

fn repo() -> Repo {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    repo
}

/// Research written straight into the store, last checked `days` days ago: the clock of
/// the binary is the real one, so age is controlled by writing the check time.
fn aged(repo: &Repo, kind: ResearchKind, title: &str, days: u64) -> ResearchId {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let store = repo.store();
    let id = store.allocate::<ResearchId>(HUMAN_ACTOR).unwrap();
    let research = Research::new(
        id,
        title,
        "Found out.",
        kind,
        vec![Source::Path {
            path: "crates".to_owned(),
        }],
        HUMAN_ACTOR,
        Timestamp::from_unix_seconds(now - days * DAY),
        Vec::new(),
    )
    .unwrap();
    store
        .append::<Research>(id, None, &Record::Created(research), HUMAN_ACTOR)
        .unwrap();
    id
}

#[test]
fn a_benchmark_is_written_and_shown_with_its_source() {
    let repo = repo();
    let run = step(
        &repo.path,
        &[
            "research",
            "new",
            "--kind",
            "benchmark",
            "--title",
            "Sync speed",
            "--finding",
            "Two thousand writes a second.",
            "--path",
            "crates/minifactory-server",
        ],
    );
    assert_eq!(run.stdout, "research RES-0001 benchmark Sync speed\n");
    let shown = repo.run(&["research", "show", "RES-0001"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("Two thousand writes a second."));
    assert!(shown.stdout.contains("crates/minifactory-server"));
    let json = repo.run(&["research", "show", "RES-0001", "--json"]).json();
    assert_eq!(json["sources"][0], "crates/minifactory-server");
    assert_eq!(json["kind"], "research");
    assert_eq!(json["research_kind"], "benchmark");
}

#[test]
fn an_unknown_kind_is_refused_naming_the_allowed_ones_and_writes_nothing() {
    let repo = repo();
    let run = repo.run(&[
        "research",
        "new",
        "--kind",
        "rumour",
        "--title",
        "T",
        "--finding",
        "F",
        "--web",
        "https://example.com",
    ]);
    assert_ne!(run.code, 0);
    assert!(
        run.stderr.contains("benchmark, survey, study, watch"),
        "{}",
        run.stderr
    );
    assert_eq!(repo.run(&["research", "list"]).stdout, "");
}

#[test]
fn research_with_no_source_is_refused_and_writes_nothing() {
    let repo = repo();
    let run = repo.run(&[
        "research",
        "new",
        "--kind",
        "study",
        "--title",
        "T",
        "--finding",
        "F",
    ]);
    assert_ne!(run.code, 0);
    assert!(run.stderr.contains("at least one source"), "{}", run.stderr);
    assert_eq!(repo.run(&["research", "list"]).stdout, "");
}

#[test]
fn stale_lists_a_watch_past_its_period_and_not_a_survey_within_its_own() {
    let repo = repo();
    let watch = aged(&repo, ResearchKind::Watch, "Rival moves", 40);
    let survey = aged(&repo, ResearchKind::Survey, "Store options", 40);
    let run = repo.run(&["research", "list", "--stale"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!("{watch} watch 40d stale older than 30 days Rival moves\n")
    );
    assert!(!run.stdout.contains(&survey.to_string()));
}

#[test]
fn list_prints_the_kind_the_age_and_the_staleness_on_one_line() {
    let repo = repo();
    let watch = aged(&repo, ResearchKind::Watch, "Rival moves", 40);
    let survey = aged(&repo, ResearchKind::Survey, "Store options", 10);
    let run = repo.run(&["research", "list"]);
    assert_eq!(
        run.stdout,
        format!(
            "{watch} watch 40d stale older than 30 days Rival moves\n{survey} survey 10d current Store options\n"
        )
    );
}

#[test]
fn show_and_research_show_print_the_same_sources_and_history() {
    let repo = repo();
    let store = repo.store();
    let id = store.allocate::<ResearchId>(HUMAN_ACTOR).unwrap();
    let old = Revision {
        finding: "Older finding.".to_owned(),
        sources: vec![Source::Path {
            path: "crates/old".to_owned(),
        }],
        checked: Timestamp::from_unix_seconds(1_000_000),
        by: HUMAN_ACTOR,
    };
    let research = Research::new(
        id,
        "Sync speed",
        "Current finding.",
        ResearchKind::Benchmark,
        vec![Source::Path {
            path: "crates/minifactory-server".to_owned(),
        }],
        HUMAN_ACTOR,
        Timestamp::from_unix_seconds(2_000_000),
        vec![old],
    )
    .unwrap();
    store
        .append::<Research>(id, None, &Record::Created(research), HUMAN_ACTOR)
        .unwrap();
    let generic = repo.run(&["show", "RES-0001"]);
    let alias = repo.run(&["research", "show", "RES-0001"]);
    assert_eq!(generic.code, 0, "{}", generic.stderr);
    assert!(generic.stdout.contains("sources crates/minifactory-server"));
    assert!(generic.stdout.contains("replaced"));
    assert!(generic.stdout.contains("Older finding."));
    assert_eq!(generic.stdout, alias.stdout);
    let json = repo.run(&["show", "RES-0001", "--json"]).json();
    assert_eq!(json["sources"][0], "crates/minifactory-server");
    assert_eq!(json["history"][0]["finding"], "Older finding.");
    assert_eq!(json["kind"], "research");
    assert_eq!(json["research_kind"], "benchmark");
}
