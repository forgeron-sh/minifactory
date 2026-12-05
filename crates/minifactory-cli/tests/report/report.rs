//! `minifactory report`: a valid report writes an event, an unknown kind is refused, and
//! a warehouse that cannot be written never fails the session (DEC-0091).

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;
use tempfile::TempDir;

fn report(data: &Path, args: &[&str]) -> Command {
    let mut command = Command::cargo_bin("minifactory").unwrap();
    command
        .env_remove("MINIFACTORY_SERVER")
        .env_remove("MINIFACTORY_PROJECT")
        .env_remove("MINIFACTORY_TOKEN")
        .env("MINIFACTORY_ROLE", "coder")
        .env("MINIFACTORY_SESSION", "SES-0001")
        .env("XDG_DATA_HOME", data)
        .env("XDG_CONFIG_HOME", data.join("config"))
        .env("HOME", data)
        .arg("report")
        .args(args);
    command
}

fn lines(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(lines(&path));
        } else if path.extension().is_some_and(|ext| ext == "jsonl") {
            found.push(path);
        }
    }
    found
}

#[test]
fn a_valid_report_writes_one_event_of_the_report_source() {
    let dir = TempDir::new().unwrap();
    let output = report(
        dir.path(),
        &[
            "--kind",
            "tool-slow",
            "--observed",
            "cargo test took 9 minutes",
            "--suspected-cause",
            "cold cache",
        ],
    )
    .output()
    .unwrap();
    assert!(output.status.success(), "{output:?}");
    let files = lines(&dir.path().join("minifactory").join("events"));
    assert_eq!(files.len(), 1, "{files:?}");
    let text = std::fs::read_to_string(&files[0]).unwrap();
    let event: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert!(
        event["source"]
            .as_str()
            .unwrap()
            .starts_with("minifactory://report/")
    );
    assert_eq!(event["type"], "dev.minifactory.report.v1");
    assert_eq!(event["session"], "SES-0001");
    assert_eq!(event["role"], "coder");
    assert_eq!(event["data"]["kind"], "tool-slow");
    assert_eq!(event["data"]["suspected-cause"], "cold cache");
}

#[test]
fn an_unknown_kind_is_refused_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let output = report(dir.path(), &["--kind", "slow", "--observed", "x"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("tool-slow"), "{stderr}");
    assert!(!dir.path().join("minifactory").exists());
}

#[test]
fn an_unwritable_warehouse_prints_why_and_exits_zero() {
    let dir = TempDir::new().unwrap();
    // A file where the data directory should be: nothing can be created under it.
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let output = report(&blocked, &["--kind", "other", "--observed", "x"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("report not written"), "{stderr}");
}

#[test]
fn a_report_with_a_server_named_and_away_waits_in_the_spool_and_exits_zero() {
    let dir = TempDir::new().unwrap();
    // Port 9 (discard) on loopback: nothing listens, so any attempt to send would fail.
    let output = report(dir.path(), &["--kind", "other", "--observed", "x"])
        .env("MINIFACTORY_SERVER", "http://127.0.0.1:9")
        .env("MINIFACTORY_PROJECT", "demo")
        .env("MINIFACTORY_TOKEN", "t")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let spooled = lines(&dir.path().join("minifactory").join("spool").join("demo"));
    assert_eq!(spooled.len(), 1, "{spooled:?}");
    let text = std::fs::read_to_string(&spooled[0]).unwrap();
    let event: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(event["type"], "dev.minifactory.report.v1");
    assert_eq!(event["session"], "SES-0001");
    // Nothing went to the machine's own warehouse.
    assert!(lines(&dir.path().join("minifactory").join("events")).is_empty());
}
