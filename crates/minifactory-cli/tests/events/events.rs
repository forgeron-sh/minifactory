//! `minifactory events`: the binary over a repository whose store holds a reviewed
//! mission, with the user's directories in a temporary folder.

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use assert_cmd::Command;
use minifactory_cli::state::Store;
use minifactory_model::{
    Declaration, Finding, FixEvent, FixId, FixItem, HumanForm, MilestoneEvent, MilestoneId,
    MilestoneSnapshot, Mission, MissionId, MissionSnapshot, Role, Timestamp,
};
use minifactory_protocol::TokenKind;
use minifactory_store::Record;
use serde_json::Value;
use tempfile::TempDir;

use crate::support::Served;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
/// Nine characters, in the mission's title and in the environment of `ingest`.
const SECRET: &str = "qz7xk2mvw";

fn git(dir: &Path, args: &[&str]) {
    let status = Process::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "commit.gpgsign")
        .env("GIT_CONFIG_VALUE_0", "false")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

struct Setup {
    _dir: TempDir,
    repo: PathBuf,
    config: PathBuf,
    data: PathBuf,
    home: PathBuf,
    _served: Served,
    token: String,
}

impl Setup {
    /// A repository with a mission written, validated, coded, refused once, fixed and
    /// found valid, and a `cli` source declared.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("demo");
        let config = dir.path().join("config");
        let data = dir.path().join("data");
        let home = dir.path().join("home");
        for path in [&repo, &config, &data, &home] {
            std::fs::create_dir_all(path).unwrap();
        }
        git(&repo, &["init", "-q"]);
        let served = Served::start("demo");
        let token = served.token(TokenKind::Human, "demo");
        let address = format!("{}/p/demo", served.url);
        git(&repo, &["config", "minifactory.server", &address]);
        let client = served.client("demo", &token);
        reviewed_mission(&Store::open(&repo).unwrap().with_client(client));
        std::fs::create_dir_all(config.join("minifactory")).unwrap();
        std::fs::write(
            config.join("minifactory").join("sources.toml"),
            "[source.cli]\nkind = \"cli\"\n",
        )
        .unwrap();
        Self {
            _dir: dir,
            repo,
            config,
            data,
            home,
            _served: served,
            token,
        }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::cargo_bin("minifactory").unwrap();
        command
            .current_dir(&self.repo)
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .env("MINIFACTORY_TOKEN", &self.token)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("XDG_DATA_HOME", &self.data)
            .env("HOME", &self.home)
            .args(args);
        command
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.command(args).output().unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(args);
        serde_json::from_str(&self.ok(&all)).unwrap()
    }

    fn views(&self) -> PathBuf {
        self.config.join("minifactory").join("views")
    }
}

fn reviewed_mission(store: &Store) {
    let id = store.allocate::<MissionId>(HUMAN).unwrap();
    let milestone = store.allocate::<MilestoneId>(HUMAN).unwrap();
    let mut definition = Mission::new(id, format!("Ship the {SECRET} warehouse"))
        .with_body("## Objective\n\nEvents.\n");
    definition.milestones = vec![milestone];
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), HUMAN)
        .unwrap();
    store
        .append::<MilestoneSnapshot>(
            milestone,
            None,
            &Record::Created(
                minifactory_model::Milestone::new(milestone, id, NonZeroU32::MIN, "the envelope")
                    .with_body("Types.\n"),
            ),
            HUMAN,
        )
        .unwrap();
    let declare = |declarations: Vec<Declaration>, actor: Role| {
        for declaration in declarations {
            let read = store.read_board(id).unwrap();
            let group = read.board().decide(&declaration).unwrap();
            store.write_group(&read, &group, actor).unwrap();
        }
    };
    declare(vec![Declaration::Validate], HUMAN);
    declare(
        vec![
            Declaration::Milestone(MilestoneEvent::Started { milestone }),
            Declaration::Milestone(MilestoneEvent::TestsWritten {
                milestone,
                tests: "aa".parse().unwrap(),
            }),
            Declaration::Milestone(MilestoneEvent::ImplementationDone {
                milestone,
                tree: "bb".parse().unwrap(),
            }),
            Declaration::Milestone(MilestoneEvent::Done {
                milestone,
                at: Timestamp::from_unix_seconds(10),
            }),
        ],
        Role::Coder,
    );
    let item = store.allocate::<FixId>(HUMAN).unwrap();
    let finding =
        FixItem::new(item, id, 1, "the test does not test it").with_body("Assert the count.\n");
    declare(
        vec![Declaration::NotValid {
            fixes: vec![item],
            findings: vec![Finding {
                title: finding.title.clone(),
                body: finding.body.clone(),
            }],
        }],
        Role::Reviewer,
    );
    declare(
        vec![
            Declaration::Fix(FixEvent::Started { item }),
            Declaration::Fix(FixEvent::Done {
                item,
                at: Timestamp::from_unix_seconds(20),
            }),
        ],
        Role::Fixer,
    );
    declare(vec![Declaration::Valid], Role::Reviewer);
}

#[test]
fn ingest_then_query_counts_every_commit_of_the_store_once() {
    let setup = Setup::new();
    let log = setup.json(&["log"]);
    let entries = log.as_array().unwrap().len();
    if std::env::var_os("MINIFACTORY_UPDATE_FIXTURES").is_some() {
        std::fs::write(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../minifactory-events/tests/fixtures/store-log.json"
            ),
            serde_json::to_string_pretty(&log).unwrap() + "\n",
        )
        .unwrap();
    }
    let first = setup.ok(&["events", "ingest"]);
    assert!(
        first.contains(&format!(
            "source cli: {entries} read, {entries} written, 0 already held"
        )),
        "{first}"
    );
    let second = setup.ok(&["events", "ingest"]);
    assert!(
        second.contains(&format!(
            "source cli: {entries} read, 0 written, {entries} already held"
        )),
        "{second}"
    );
    let count = setup.json(&["events", "query", "select count(*) as n from events"]);
    assert_eq!(count["rows"][0]["n"], Value::from(entries));
    let text = setup.ok(&["events", "query", "select count(*) as n from events"]);
    assert_eq!(text, format!("n\n{entries}\n"));
}

#[test]
fn a_named_view_answers_and_an_unknown_one_names_its_directory() {
    let setup = Setup::new();
    setup.ok(&["events", "ingest"]);
    let per_type = setup.json(&["events", "query", "per_type"]);
    let rows = per_type["rows"].as_array().unwrap();
    assert!(
        rows.iter()
            .any(|row| row["type"] == "dev.minifactory.mission.recorded.v1"),
        "{per_type}"
    );
    let verdicts = setup.json(&["events", "query", "verdicts"]);
    assert_eq!(verdicts["rows"][0]["mission"], "MIS-0001");
    assert_eq!(verdicts["rows"][0]["valid"], 1);
    assert_eq!(verdicts["rows"][0]["not_valid"], 1);
    std::fs::create_dir_all(setup.views()).unwrap();
    std::fs::write(setup.views().join("mine.sql"), "select 42 as answer").unwrap();
    assert_eq!(setup.ok(&["events", "query", "mine"]), "answer\n42\n");
    let output = setup
        .command(&["events", "query", "nowhere"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("nowhere"), "{stderr}");
    assert!(
        stderr.contains(&setup.views().display().to_string()),
        "{stderr}"
    );
}

#[test]
fn an_environment_value_never_reaches_the_warehouse() {
    let setup = Setup::new();
    let output = setup
        .command(&["events", "ingest"])
        .env("MINIFACTORY_TEST_SECRET", SECRET)
        .output()
        .unwrap();
    assert!(output.status.success());
    let raw = setup.data.join("minifactory").join("events").join("raw");
    let mut seen = 0;
    for day in std::fs::read_dir(&raw).unwrap() {
        for file in std::fs::read_dir(day.unwrap().path()).unwrap() {
            let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
            assert!(!text.contains(SECRET), "{text}");
            seen += text.lines().count();
        }
    }
    assert!(seen > 0);
    let masked = setup.json(&[
        "events",
        "query",
        "select sum(scrubbed) as masked from events where type = 'dev.minifactory.mission.recorded.v1'",
    ]);
    assert!(
        masked["rows"][0]["masked"].as_i64().unwrap() >= 1,
        "{masked}"
    );
}

#[test]
fn ingest_without_sources_names_the_file_to_write() {
    let setup = Setup::new();
    std::fs::remove_file(setup.config.join("minifactory").join("sources.toml")).unwrap();
    let output = setup.command(&["events", "ingest"]).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("sources.toml"), "{stderr}");
    assert!(stderr.contains("kind = \"cli\""), "{stderr}");
}
