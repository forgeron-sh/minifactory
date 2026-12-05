//! MIS-0159 milestone 1: `project export` and `project import` (DEC-0109), shown on two
//! servers started in the test process.

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_cli::state::Store;
use minifactory_model::{
    DecisionEvent, Drive, DriveId, Layout, MissionId, Role, Scope, Session, SessionId,
};
use minifactory_protocol::{Bundle, BundleFile, ExportManifest, TokenKind};
use minifactory_store::Record;

use crate::common::*;

fn bundle(files: &[(&str, &str)]) -> Bundle {
    Bundle {
        files: files
            .iter()
            .map(|(path, text)| BundleFile {
                path: (*path).to_owned(),
                bytes: text.as_bytes().to_vec(),
            })
            .collect(),
    }
}

fn drive(store: &Store, title: &str) -> DriveId {
    let id = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Drive>(
            id,
            None,
            &Record::Created(Drive::new(id, title, Scope::Project, Layout::Free)),
            HUMAN_ACTOR,
        )
        .unwrap();
    id
}

fn session(store: &Store, mission: MissionId) -> SessionId {
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::start(id, mission, Role::Coder, "laptop", at(5), 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    id
}

/// Missions with milestones and a fix, decisions, a session with a log, and two drives
/// saved twice and once.
fn populate(repo: &Repo) {
    let store = repo.store();
    let (first, _) = mission(&store, "First", 2);
    let (second, milestones) = mission(&store, "Second", 1);
    to_review(&store, second, &milestones);
    round(&store, second, 1);
    let accepted = decision(&store, "Accepted");
    decide(
        &store,
        accepted,
        DecisionEvent::Accepted { decision: accepted },
    );
    decision(&store, "Still proposed");
    let log = session(&store, first);
    store
        .write_log(log, b"line one\nline two\n", HUMAN_ACTOR)
        .unwrap();
    let client = store.client().unwrap();
    let notes = drive(&store, "notes");
    let references = drive(&store, "references");
    client
        .save_drive(
            notes,
            &bundle(&[("a.md", "first"), ("deep/b.md", "bytes")]),
            HUMAN_ACTOR,
            "first save",
            None,
        )
        .unwrap();
    client
        .save_drive(
            notes,
            &bundle(&[("a.md", "second")]),
            HUMAN_ACTOR,
            "second save",
            Some(1),
        )
        .unwrap();
    client
        .save_drive(
            references,
            &bundle(&[("r.md", "ref")]),
            HUMAN_ACTOR,
            "only save",
            None,
        )
        .unwrap();
}

/// A command run as the owner of `repo`'s server.
fn as_owner(repo: &Repo, args: &[&str]) -> Run {
    let token = repo.served.token(TokenKind::Owner, PROJECT);
    let output = minifactory(&repo.path)
        .args(args)
        .env("MINIFACTORY_TOKEN", token)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                files.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(dir, dir, &mut files);
    files
}

fn exported(repo: &Repo, dir: &Path) {
    let run = as_owner(repo, &["project", "export", dir.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn a_project_exports_and_imports_into_an_empty_project_of_another_server_and_reads_back_identical()
{
    let source = Repo::new();
    populate(&source);
    let target = Repo::new();
    let out = tempfile::tempdir().unwrap();
    let dir = out.path().join("export");
    exported(&source, &dir);
    // Plain files a human reads without the server.
    let events = std::fs::read_to_string(dir.join("events.jsonl")).unwrap();
    assert!(events.lines().count() > 10, "{events}");
    assert!(dir.join("manifest.json").is_file());
    assert!(dir.join("drives").is_dir() && dir.join("logs").is_dir());

    let run = as_owner(&target, &["project", "import", dir.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.stderr);

    // The imported project, exported again, is the export: every event with its actor,
    // token and time, every snapshot, every drive file and every log.
    let again = out.path().join("again");
    exported(&target, &again);
    let (first, second) = (tree(&dir), tree(&again));
    assert_eq!(
        first.keys().collect::<Vec<_>>(),
        second.keys().collect::<Vec<_>>()
    );
    for (name, bytes) in &first {
        assert_eq!(
            String::from_utf8_lossy(bytes),
            String::from_utf8_lossy(&second[name]),
            "{name}"
        );
    }
    assert!(first.contains_key("drives/DRV-0001/2/a.md"), "{first:?}");
    assert!(first.keys().any(|name| name.starts_with("logs/SES-")));
    // The imported project is open: a write goes through.
    assert_eq!(
        target
            .run(&["decision", "propose", "--title", "More", "--body", BODY])
            .code,
        0
    );
}

fn first_events(dir: &Path, count: usize) -> Vec<minifactory_protocol::ExportedEvent> {
    std::fs::read_to_string(dir.join("events.jsonl"))
        .unwrap()
        .lines()
        .take(count)
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn an_import_stopped_half_way_leaves_the_project_importing_and_a_second_import_starts_over() {
    let source = Repo::new();
    populate(&source);
    let target = Repo::new();
    let out = tempfile::tempdir().unwrap();
    let dir = out.path().join("export");
    exported(&source, &dir);

    // What an import that was cut after half its events leaves.
    let manifest: ExportManifest =
        serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap();
    let owner = target.served.token(TokenKind::Owner, PROJECT);
    let client = target.served.client(PROJECT, &owner);
    client.import_begin(&manifest).unwrap();
    let half = usize::try_from(manifest.events).unwrap() / 2;
    client.import_events(&first_events(&dir, half)).unwrap();

    // Other commands are refused, on one line.
    let run = target.run(&["decision", "propose", "--title", "More", "--body", BODY]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    assert!(run.stderr.contains("importing"), "{}", run.stderr);
    run.assert_one_line_error();

    // The same command starts over and finishes.
    let run = as_owner(&target, &["project", "import", dir.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let again = out.path().join("again");
    exported(&target, &again);
    assert_eq!(tree(&dir), tree(&again));
}

#[test]
fn an_import_into_a_non_empty_project_is_refused_and_writes_nothing() {
    let source = Repo::new();
    populate(&source);
    let out = tempfile::tempdir().unwrap();
    let dir = out.path().join("export");
    exported(&source, &dir);
    let before = source
        .served
        .client(PROJECT, &source.token)
        .sync_id()
        .unwrap();

    let run = as_owner(&source, &["project", "import", dir.to_str().unwrap()]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    run.assert_one_line_error();
    assert!(run.stderr.contains("not empty"), "{}", run.stderr);
    assert_eq!(
        source
            .served
            .client(PROJECT, &source.token)
            .sync_id()
            .unwrap(),
        before
    );
    // Still open: a write goes through.
    assert_eq!(
        source
            .run(&["decision", "propose", "--title", "More", "--body", BODY])
            .code,
        0
    );
}

#[test]
fn an_export_of_another_schema_version_is_refused_naming_both_and_writes_nothing() {
    let source = Repo::new();
    populate(&source);
    let target = Repo::new();
    let out = tempfile::tempdir().unwrap();
    let dir = out.path().join("export");
    exported(&source, &dir);
    let path = dir.join("manifest.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let manifest: ExportManifest = serde_json::from_str(&text).unwrap();
    let other = manifest.schema + 7;
    std::fs::write(
        &path,
        text.replace(
            &format!("\"schema\": {}", manifest.schema),
            &format!("\"schema\": {other}"),
        ),
    )
    .unwrap();

    let run = as_owner(&target, &["project", "import", dir.to_str().unwrap()]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    run.assert_one_line_error();
    assert!(
        run.stderr.contains(&other.to_string())
            && run.stderr.contains(&manifest.schema.to_string()),
        "{}",
        run.stderr
    );
    assert_eq!(
        target
            .served
            .client(PROJECT, &target.token)
            .sync_id()
            .unwrap(),
        0
    );
    assert_eq!(
        target
            .run(&["decision", "propose", "--title", "More", "--body", BODY])
            .code,
        0
    );
}

#[test]
fn an_export_refuses_a_folder_that_is_not_empty_and_an_import_a_human_token() {
    let source = Repo::new();
    populate(&source);
    let out = tempfile::tempdir().unwrap();
    std::fs::write(out.path().join("keep"), "x").unwrap();
    let run = as_owner(
        &source,
        &["project", "export", out.path().to_str().unwrap()],
    );
    assert_eq!(run.code, 1, "{}", run.stdout);
    run.assert_one_line_error();

    let dir = out.path().join("export");
    exported(&source, &dir);
    let target = Repo::new();
    let run = target.run(&["project", "import", dir.to_str().unwrap()]);
    assert_eq!(run.code, 1, "{}", run.stdout);
    assert!(run.stderr.contains("owner"), "{}", run.stderr);
}
