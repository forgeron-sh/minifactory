//! The `transcript` and `git` adapters, through the whole ingest pipeline.

#[expect(
    dead_code,
    reason = "the replay needs only the warehouse and the clock"
)]
mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use minifactory_events::git_source::{GitAdapter, LOG_ARGS};
use minifactory_events::scrub::Scrubber;
use minifactory_events::source::{Adapter, Ingested, Stamp, ingest};
use minifactory_events::transcript_source::TranscriptAdapter;
use minifactory_events::write::Writer;
use minifactory_events::{Event, Warehouse};

const NOW: &str = "2026-12-05T12:00:00Z";
const TRANSCRIPT: &str = include_str!("fixtures/transcript.jsonl");

fn stamp(kind: &str) -> Stamp {
    Stamp {
        name: kind.to_owned(),
        source: format!("minifactory://{kind}/host"),
        project: Some("demo".to_owned()),
        cliversion: None,
        instrversion: None,
        now_ms: common::ms(NOW),
    }
}

fn run(
    warehouse: &Warehouse,
    adapter: &dyn Adapter,
    kind: &str,
    input: &[u8],
    env: &[(&str, &str)],
) -> Ingested {
    let scrubber = Scrubber::new(env.iter().copied(), b"key").expect("a scrubber");
    let source = stamp(kind).source;
    let known = warehouse.known_ids(&source).expect("the known ids");
    let mut writer = Writer::new(warehouse, "test");
    ingest(
        adapter,
        input,
        &stamp(kind),
        &scrubber,
        &known,
        &mut writer,
        &|| common::ms(NOW),
    )
    .expect("ingested")
}

fn written(warehouse: &Warehouse) -> Vec<Event> {
    let text = fs::read_to_string(Writer::new(warehouse, "test").file("2026-12-05"))
        .expect("the day's file");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("an event"))
        .collect()
}

#[test]
fn a_transcript_yields_the_humans_sentences_only_and_masks_the_environment() {
    let (_dir, warehouse) = common::warehouse();
    let report = run(
        &warehouse,
        &TranscriptAdapter,
        "transcript",
        TRANSCRIPT.as_bytes(),
        &[("DEPLOY_SECRET", "s3cr3t-value-for-test-9999")],
    );
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    assert_eq!(
        report.written, 2,
        "tool results and the assistant are not the human's"
    );
    let events = written(&warehouse);
    let first = events
        .first()
        .and_then(|event| event.data.as_ref())
        .expect("data");
    assert_eq!(
        first["text"],
        "The deploy keeps failing, can you look at it?\n\nHere is the log:\n\nAnd my attempt:\n\nMy token is [masked:env] by the way."
    );
    assert_eq!(first["stripped"], 1);
    assert!(
        events
            .iter()
            .all(|event| event.session.as_deref() == Some("S1"))
    );
    let second = events
        .get(1)
        .and_then(|event| event.data.as_ref())
        .expect("data");
    assert_eq!(second["text"], "Thanks, ship it.");
    assert!(events.first().is_some_and(|event| event.scrubbed >= 1));
}

#[test]
fn a_transcript_replayed_adds_nothing() {
    let (_dir, warehouse) = common::warehouse();
    run(
        &warehouse,
        &TranscriptAdapter,
        "transcript",
        TRANSCRIPT.as_bytes(),
        &[],
    );
    let again = run(
        &warehouse,
        &TranscriptAdapter,
        "transcript",
        TRANSCRIPT.as_bytes(),
        &[],
    );
    assert_eq!((again.written, again.duplicates), (0, 2));
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .env("GIT_COMMITTER_DATE", "2026-12-05T10:00:00Z")
        .env("GIT_AUTHOR_DATE", "2026-12-05T10:00:00Z")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

#[test]
fn a_repository_yields_a_commit_a_merge_and_a_revert_once() {
    let repo = tempfile::tempdir().expect("a repository directory");
    let dir = repo.path();
    git(dir, &["init", "-q"]);
    fs::write(dir.join("a"), "1").expect("written");
    git(dir, &["add", "a"]);
    git(dir, &["commit", "-q", "-m", "first"]);
    git(dir, &["checkout", "-q", "-b", "side"]);
    fs::write(dir.join("b"), "2").expect("written");
    git(dir, &["add", "b"]);
    git(dir, &["commit", "-q", "-m", "side work"]);
    git(dir, &["checkout", "-q", "main"]);
    git(dir, &["merge", "-q", "--no-ff", "-m", "merge side", "side"]);
    git(dir, &["revert", "--no-edit", "-m", "1", "HEAD"]);
    let log = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(LOG_ARGS)
        .output()
        .expect("git log");
    assert!(log.status.success());

    let (_dir, warehouse) = common::warehouse();
    let first = run(&warehouse, &GitAdapter, "git", &log.stdout, &[]);
    assert!(first.refused.is_empty(), "{:?}", first.refused);
    let kinds: Vec<String> = written(&warehouse).into_iter().map(|e| e.kind).collect();
    let count = |name: &str| kinds.iter().filter(|kind| kind.as_str() == name).count();
    assert_eq!(count("dev.minifactory.git.merge.v1"), 1);
    assert_eq!(count("dev.minifactory.git.revert.v1"), 1);
    assert_eq!(count("dev.minifactory.git.commit.v1"), 2);

    let second = run(&warehouse, &GitAdapter, "git", &log.stdout, &[]);
    assert_eq!((second.written, second.duplicates), (0, first.written));
}
