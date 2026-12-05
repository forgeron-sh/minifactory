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

    /// Like `command`, with the server named as `project add` will (MIS-0147).
    fn on_server(&self, args: &[&str]) -> Command {
        let mut command = self.command(args);
        command
            .env("MINIFACTORY_SERVER", &self._served.url)
            .env("MINIFACTORY_PROJECT", "demo");
        command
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
fn ingest_without_sources_names_the_file_to_write() {
    let setup = Setup::new();
    std::fs::remove_file(setup.config.join("minifactory").join("sources.toml")).unwrap();
    let output = setup.command(&["events", "ingest"]).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("sources.toml"), "{stderr}");
    assert!(stderr.contains("kind = \"cli\""), "{stderr}");
}

#[test]
fn events_sent_by_ingest_are_answered_by_the_server() {
    let setup = Setup::new();
    let ingest = setup.on_server(&["events", "ingest"]).output().unwrap();
    assert!(ingest.status.success(), "{ingest:?}");
    let output = setup
        .on_server(&["events", "query", "select count(*) as n from events"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let count: u64 = stdout.lines().last().unwrap().trim().parse().unwrap();
    assert!(count > 0, "{stdout}");
    // Nothing of the warehouse is kept on this machine: there is no local engine.
    assert!(
        !setup
            .data
            .join("minifactory")
            .join("events")
            .join("raw")
            .exists()
    );
}

#[test]
fn every_builtin_view_answers_on_an_empty_server_warehouse() {
    let setup = Setup::new();
    for view in ["per_type", "per_day", "verdicts"] {
        let output = setup
            .on_server(&["events", "query", view])
            .output()
            .unwrap();
        assert!(output.status.success(), "{view}: {output:?}");
    }
}

#[test]
fn a_query_that_writes_is_refused_by_the_server_in_one_line() {
    let setup = Setup::new();
    let output = setup
        .on_server(&["events", "query", "insert into events select * from events"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.trim().lines().count(), 1, "{stderr}");
}

#[test]
fn a_query_without_a_server_says_which_variable_is_missing() {
    let setup = Setup::new();
    let output = setup
        .command(&["events", "query", "select 1"])
        .env_remove("MINIFACTORY_SERVER")
        .env_remove("MINIFACTORY_PROJECT")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("MINIFACTORY_SERVER"), "{stderr}");
}
