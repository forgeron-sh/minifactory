use std::collections::BTreeMap;

use super::*;

/// A world where everything works; a test breaks one fact.
struct Fake {
    project: Option<String>,
    server: Result<(), String>,
    warehouse: Result<(), String>,
    git: Result<(), String>,
    machine: Result<Vec<PoolFact>, String>,
    programs: BTreeMap<String, Result<String, String>>,
    found: Vec<String>,
    registered: Result<Vec<String>, String>,
}

impl Fake {
    fn working() -> Self {
        Self {
            project: Some("http://s/p/demo".to_owned()),
            server: Ok(()),
            warehouse: Ok(()),
            git: Ok(()),
            machine: Ok(vec![PoolFact {
                name: "local".to_owned(),
                agent: "claude".to_owned(),
            }]),
            programs: BTreeMap::from([("claude".to_owned(), Ok("claude".to_owned()))]),
            found: vec!["claude".to_owned()],
            registered: Ok(vec!["local".to_owned()]),
        }
    }
}

impl Probe for Fake {
    fn project(&self) -> Option<String> {
        self.project.clone()
    }
    fn server(&self) -> Result<(), String> {
        self.server.clone()
    }
    fn warehouse(&self) -> Result<(), String> {
        self.warehouse.clone()
    }
    fn git_remote(&self) -> Result<(), String> {
        self.git.clone()
    }
    fn machine(&self) -> Result<Vec<PoolFact>, String> {
        self.machine.clone()
    }
    fn agent_program(&self, name: &str) -> Result<String, String> {
        self.programs
            .get(name)
            .cloned()
            .unwrap_or_else(|| Err(format!("no agent {name}")))
    }
    fn on_path(&self, program: &str) -> bool {
        self.found.iter().any(|found| found == program)
    }
    fn registered_pools(&self) -> Result<Vec<String>, String> {
        self.registered.clone()
    }
}

fn line<'a>(lines: &'a [Line], name: &str) -> &'a Line {
    lines.iter().find(|line| line.name == name).unwrap()
}

fn fails_with_a_fix(fake: &Fake, name: &str) {
    let lines = checks(fake);
    let found = line(&lines, name);
    assert_eq!(found.status, Status::Fail, "{found:?}");
    assert!(found.fix.is_some(), "{found:?}");
}

#[test]
fn a_working_machine_is_all_ok() {
    let lines = checks(&Fake::working());
    assert!(
        lines.iter().all(|line| line.status == Status::Ok),
        "{lines:?}"
    );
    assert_eq!(report(&lines).failure(), None);
}

#[test]
fn no_project_fails() {
    let fake = Fake {
        project: None,
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "project");
}

#[test]
fn a_server_that_does_not_answer_fails() {
    let fake = Fake {
        server: Err("cannot reach http://s".to_owned()),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "server");
}

#[test]
fn git_without_credentials_fails() {
    let fake = Fake {
        git: Err("Permission denied (publickey)".to_owned()),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "git");
}

#[test]
fn a_server_without_duckdb_fails() {
    let fake = Fake {
        warehouse: Err("duckdb is not on the server's PATH".to_owned()),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "duckdb");
}

#[test]
fn a_missing_or_broken_machine_file_fails() {
    let fake = Fake {
        machine: Err("cannot read machine.toml".to_owned()),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "machine");
}

#[test]
fn an_agent_program_off_path_fails() {
    let fake = Fake {
        found: Vec::new(),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "pool local");
}

#[test]
fn a_pool_whose_agent_is_not_declared_fails() {
    let fake = Fake {
        programs: BTreeMap::new(),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "pool local");
}

#[test]
fn no_registered_runner_fails() {
    let fake = Fake {
        registered: Ok(Vec::new()),
        ..Fake::working()
    };
    fails_with_a_fix(&fake, "runner");
}

#[test]
fn a_declared_pool_that_is_not_registered_warns() {
    let fake = Fake {
        registered: Ok(vec!["other".to_owned()]),
        ..Fake::working()
    };
    let lines = checks(&fake);
    assert_eq!(line(&lines, "runner").status, Status::Warn);
    assert_eq!(report(&lines).failure(), None);
}

#[test]
fn a_failed_check_makes_the_report_fail() {
    let fake = Fake {
        git: Err("no".to_owned()),
        ..Fake::working()
    };
    assert!(report(&checks(&fake)).failure().is_some());
}

#[test]
fn no_pool_running_the_agent_the_jobs_ask_for_fails_naming_it() {
    let fake = Fake {
        machine: Ok(vec![PoolFact {
            name: "local".to_owned(),
            agent: "default".to_owned(),
        }]),
        programs: BTreeMap::from([("default".to_owned(), Ok("claude".to_owned()))]),
        ..Fake::working()
    };
    let lines = checks(&fake);
    let found = line(&lines, "agent");
    assert_eq!(found.status, Status::Fail);
    assert!(found.detail.contains("claude"), "{}", found.detail);
    assert!(found.fix.is_some());
}

#[test]
fn a_pool_of_the_agent_the_jobs_ask_for_makes_that_line_ok() {
    assert_eq!(line(&checks(&Fake::working()), "agent").status, Status::Ok);
}

fn git(dir: &std::path::Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs")
        .success()
}

#[test]
fn a_bare_origin_with_no_head_is_reachable() {
    let origin = tempfile::tempdir().expect("tempdir");
    assert!(git(origin.path(), &["init", "-q", "--bare"]));
    let clone = tempfile::tempdir().expect("tempdir");
    assert!(git(clone.path(), &["init", "-q"]));
    let url = origin.path().display().to_string();
    assert!(git(clone.path(), &["remote", "add", "origin", &url]));
    assert_eq!(world::ls_remote(clone.path()), Ok(()));
}

#[test]
fn an_origin_that_does_not_exist_is_not_reachable() {
    let clone = tempfile::tempdir().expect("tempdir");
    assert!(git(clone.path(), &["init", "-q"]));
    assert!(git(
        clone.path(),
        &["remote", "add", "origin", "/no/such/repository"]
    ));
    assert!(world::ls_remote(clone.path()).is_err());
}
