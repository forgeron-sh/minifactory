//! The binary over a repository with one mission, with the user's directories in a
//! temporary folder and a server started in the test process.

#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use assert_cmd::Command;
use minifactory_model::{HumanForm, Mission, MissionId, MissionSnapshot, Role};
use minifactory_protocol::TokenKind;
use minifactory_store::{Record, Store};
use support::Served;
use tempfile::TempDir;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const SLUG: &str = "demo";
/// Nine characters, in the mission's title and in the environment of `ingest`.
const SECRET: &str = "qz7xk2mvw";

struct Machine {
    _dir: TempDir,
    repo: PathBuf,
    data: PathBuf,
    entries: usize,
}

impl Machine {
    /// A repository with one mission titled `title`, and a `cli` source declared.
    fn new(title: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("demo");
        let config = dir.path().join("config");
        let data = dir.path().join("data");
        for path in [&repo, &config, &data, &dir.path().join("home")] {
            std::fs::create_dir_all(path).unwrap();
        }
        let status = Process::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(status.success());
        let store = Store::open(&repo).unwrap();
        let id = store.allocate::<MissionId>(HUMAN).unwrap();
        store
            .append::<MissionSnapshot>(
                id,
                None,
                &Record::Created(Mission::new(id, title).with_body("## Objective\n\nEvents.\n")),
                HUMAN,
            )
            .unwrap();
        std::fs::create_dir_all(config.join("minifactory")).unwrap();
        std::fs::write(
            config.join("minifactory").join("sources.toml"),
            "[source.cli]\nkind = \"cli\"\n",
        )
        .unwrap();
        let mut machine = Self {
            _dir: dir,
            repo,
            data,
            entries: 0,
        };
        let log = machine.ok(&["log"], &[]);
        machine.entries = serde_json::from_str::<Vec<serde_json::Value>>(&log)
            .unwrap()
            .len();
        machine
    }

    fn command(&self, args: &[&str]) -> Command {
        let root = self._dir.path();
        let mut command = Command::cargo_bin("minifactory").unwrap();
        command
            .current_dir(&self.repo)
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_DATA_HOME", &self.data)
            .env("HOME", root.join("home"))
            .args(["--json"])
            .args(args);
        command
    }

    fn ok(&self, args: &[&str], env: &[(&str, &str)]) -> String {
        let mut command = self.command(args);
        command.envs(env.iter().copied());
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// `events ingest` sending to `url` as the project `SLUG`.
    fn ingest(&self, url: &str, token: &str, secret: Option<&str>) -> String {
        let mut env = vec![
            ("MINIFACTORY_SERVER", url),
            ("MINIFACTORY_PROJECT", SLUG),
            ("MINIFACTORY_TOKEN", token),
        ];
        if let Some(secret) = secret {
            env.push(("MINIFACTORY_TEST_SECRET", secret));
        }
        self.ok(&["events", "ingest"], &env)
    }

    fn spool(&self) -> PathBuf {
        self.data.join("minifactory").join("spool").join(SLUG)
    }
}

/// Every line the server's warehouse holds for the project.
fn stored(served: &Served) -> Vec<String> {
    let project = served.server.project(SLUG).unwrap();
    let mut lines = Vec::new();
    for file in project.warehouse().files().raw_files().unwrap() {
        lines.extend(
            std::fs::read_to_string(file)
                .unwrap()
                .lines()
                .map(str::to_owned),
        );
    }
    lines
}

fn spooled(path: &Path) -> usize {
    std::fs::read_dir(path)
        .map(|entries| entries.count())
        .unwrap_or(0)
}

#[test]
fn a_value_that_matches_a_scrubber_rule_leaves_the_machine_masked() {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    served.client(SLUG, &token).sync_id().unwrap();
    let machine = Machine::new(&format!("Ship the {SECRET} warehouse"));
    machine.ingest(&served.url, &token, Some(SECRET));
    let lines = stored(&served);
    assert_eq!(lines.len(), machine.entries);
    assert!(lines.iter().all(|line| !line.contains(SECRET)), "{lines:?}");
    assert!(lines.iter().any(|line| line.contains("\"scrubbed\":")));
    assert_eq!(spooled(&machine.spool()), 0);
}

#[test]
fn events_wait_in_the_spool_while_the_server_is_away_and_arrive_when_it_returns() {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    let machine = Machine::new("Ship the warehouse");
    // Nothing listens on port 1.
    let output = machine.ingest("http://127.0.0.1:1", &token, None);
    let sent = &serde_json::from_str::<serde_json::Value>(&output).unwrap()["sent"];
    assert_eq!(sent["waiting"], 1, "{output}");
    assert_eq!(spooled(&machine.spool()), 1);
    assert!(stored(&served).is_empty());
    machine.ingest(&served.url, &token, None);
    assert_eq!(spooled(&machine.spool()), 0);
    assert_eq!(stored(&served).len(), machine.entries);
}

#[test]
fn a_run_repeated_sends_its_events_again_and_the_server_stores_them_once() {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    let machine = Machine::new("Ship the warehouse");
    machine.ingest(&served.url, &token, None);
    let again = machine.ingest(&served.url, &token, None);
    let sent = &serde_json::from_str::<serde_json::Value>(&again).unwrap()["sent"];
    assert_eq!(sent["duplicates"], machine.entries, "{again}");
    assert_eq!(sent["accepted"], 0, "{again}");
    assert_eq!(stored(&served).len(), machine.entries);
    assert_eq!(spooled(&machine.spool()), 0);
}

#[test]
fn two_machines_of_one_project_fill_the_same_warehouse() {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    let first = Machine::new("Ship the first warehouse");
    let second = Machine::new("Ship the second warehouse");
    first.ingest(&served.url, &token, None);
    second.ingest(&served.url, &token, None);
    assert_eq!(stored(&served).len(), first.entries + second.entries);
}
