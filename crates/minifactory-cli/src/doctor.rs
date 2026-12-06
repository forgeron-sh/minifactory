//! `minifactory doctor`: says, one line per check, what this machine lacks to run the
//! factory, before a run fails in the middle. It only looks: nothing is written, no event
//! is sent.
//!
//! Each check asks the [`Probe`] for a fact it observes (a request answered, a program
//! found, a command that ran), never for what is merely configured, so a test can break
//! the world one fact at a time.

use anyhow::Result;
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;

mod world;

/// How a check went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

impl Status {
    const fn word(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
}

/// One line of the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub status: Status,
    pub name: String,
    pub detail: String,
    /// The command or action that mends it; none when the line is ok.
    pub fix: Option<String>,
}

impl Line {
    fn ok(name: &str, detail: impl Into<String>) -> Self {
        Self {
            status: Status::Ok,
            name: name.to_owned(),
            detail: detail.into(),
            fix: None,
        }
    }

    fn warn(name: &str, detail: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            status: Status::Warn,
            name: name.to_owned(),
            detail: detail.into(),
            fix: Some(fix.into()),
        }
    }

    fn fail(name: &str, detail: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            status: Status::Fail,
            name: name.to_owned(),
            detail: detail.into(),
            fix: Some(fix.into()),
        }
    }
}

/// A pool of `machine.toml`, with the agent it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolFact {
    pub name: String,
    pub agent: String,
}

/// What the checks observe. Every error is one line of why.
pub trait Probe {
    /// The project address this repository is a project of.
    fn project(&self) -> Option<String>;
    /// Asks the server for `/health` and for the project with the token: both must answer.
    fn server(&self) -> Result<(), String>;
    /// Runs a query on the server's warehouse, which needs `duckdb` on the server's `PATH`.
    fn warehouse(&self) -> Result<(), String>;
    /// Reaches the code's remote with git, with its credentials, without any prompt.
    fn git_remote(&self) -> Result<(), String>;
    /// The pools of `machine.toml`, read and checked.
    fn machine(&self) -> Result<Vec<PoolFact>, String>;
    /// The program `agent.toml` launches for the agent `name`.
    fn agent_program(&self, name: &str) -> Result<String, String>;
    /// Whether `program` is found as a runner would launch it.
    fn on_path(&self, program: &str) -> bool;
    /// The names of the pools a runner offered the project.
    fn registered_pools(&self) -> Result<Vec<String>, String>;
}

const ADD_FIX: &str = "minifactory project add http(s)://host[:port]/p/<project>";

fn project_added(probe: &dyn Probe) -> Line {
    match probe.project() {
        Some(address) => Line::ok("project", address),
        None => Line::fail("project", "this repository is not a project", ADD_FIX),
    }
}

fn server(probe: &dyn Probe) -> Line {
    if probe.project().is_none() {
        return Line::warn("server", "skipped: no project is added", ADD_FIX);
    }
    match probe.server() {
        Ok(()) => Line::ok("server", "answers, and the token reaches the project"),
        Err(why) => Line::fail(
            "server",
            why,
            "start the server, or minifactory login <server> with a token of the project",
        ),
    }
}

fn git(probe: &dyn Probe) -> Line {
    match probe.git_remote() {
        Ok(()) => Line::ok("git", "the remote answers with these credentials"),
        Err(why) => Line::fail(
            "git",
            why,
            "set up the credentials git uses for origin (ssh key or credential helper)",
        ),
    }
}

fn duckdb(probe: &dyn Probe) -> Line {
    if probe.project().is_none() {
        return Line::warn("duckdb", "skipped: no project is added", ADD_FIX);
    }
    match probe.warehouse() {
        Ok(()) => Line::ok("duckdb", "the server answers a warehouse query"),
        Err(why) => Line::fail(
            "duckdb",
            why,
            "install the duckdb command line on the server's PATH (docs/self-hosting.md)",
        ),
    }
}

fn machine(probe: &dyn Probe) -> (Line, Vec<PoolFact>) {
    match probe.machine() {
        Ok(pools) => (
            Line::ok("machine", format!("{} pool(s) declared", pools.len())),
            pools,
        ),
        Err(why) => (
            Line::fail("machine", why, "minifactory machine setup"),
            Vec::new(),
        ),
    }
}

fn agent(probe: &dyn Probe, pool: &PoolFact) -> Line {
    let name = format!("pool {}", pool.name);
    match probe.agent_program(&pool.agent) {
        Err(why) => Line::fail(&name, why, "declare the agent in agent.toml"),
        Ok(program) if probe.on_path(&program) => {
            Line::ok(&name, format!("{program} found for agent {}", pool.agent))
        }
        Ok(program) => Line::fail(
            &name,
            format!("{program} is not on PATH (agent {})", pool.agent),
            format!("install {program} so that it is on PATH"),
        ),
    }
}

/// What a machine whose pools run none of the agent `claude` is told: the jobs ask for it
/// by that name (`DEFAULT_AGENT_TOOL`), so nothing would be claimed, and nothing says why.
pub(crate) fn agent_asked_for<'a>(agents: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let asked = minifactory_model::schedule::DEFAULT_AGENT_TOOL;
    if agents.into_iter().any(|agent| agent == asked) {
        return None;
    }
    Some(format!(
        "no pool runs the agent `{asked}`, which every job asks for: nothing will be claimed"
    ))
}

fn agent_name(pools: &[PoolFact]) -> Line {
    match agent_asked_for(pools.iter().map(|pool| pool.agent.as_str())) {
        None => Line::ok("agent", "a pool runs the agent the jobs ask for"),
        Some(why) => Line::fail(
            "agent",
            why,
            "name the agent of a pool `claude` in machine.toml and agent.toml",
        ),
    }
}

fn runner(probe: &dyn Probe, declared: &[PoolFact]) -> Line {
    if probe.project().is_none() {
        return Line::warn("runner", "skipped: no project is added", ADD_FIX);
    }
    let registered = match probe.registered_pools() {
        Ok(pools) => pools,
        Err(why) => return Line::fail("runner", why, "check the server line above"),
    };
    let fix = "minifactory runner start";
    if registered.is_empty() {
        return Line::fail("runner", "no runner is registered with the project", fix);
    }
    let missing: Vec<&str> = declared
        .iter()
        .filter(|pool| !registered.contains(&pool.name))
        .map(|pool| pool.name.as_str())
        .collect();
    if missing.is_empty() {
        Line::ok("runner", format!("registered: {}", registered.join(", ")))
    } else {
        Line::warn(
            "runner",
            format!("not registered: {}", missing.join(", ")),
            fix,
        )
    }
}

/// Every check, in the order a run needs them.
pub fn checks(probe: &dyn Probe) -> Vec<Line> {
    let mut lines = vec![
        project_added(probe),
        server(probe),
        git(probe),
        duckdb(probe),
    ];
    let (line, pools) = machine(probe);
    lines.push(line);
    lines.extend(pools.iter().map(|pool| agent(probe, pool)));
    if !pools.is_empty() {
        lines.push(agent_name(&pools));
    }
    lines.push(runner(probe, &pools));
    lines
}

fn plain(line: &Line) -> String {
    let fix = line
        .fix
        .as_ref()
        .map(|fix| format!(" (fix: {fix})"))
        .unwrap_or_default();
    format!(
        "{:<4} {}: {}{fix}",
        line.status.word(),
        line.name,
        line.detail
    )
}

/// The report of `lines`, failing when one of them failed.
pub fn report(lines: &[Line]) -> Output {
    let failed = lines
        .iter()
        .filter(|line| line.status == Status::Fail)
        .count();
    let mut human = Vec::new();
    for line in lines {
        let text = format!("{}  {}", line.name, line.detail);
        human.push(match line.status {
            Status::Ok => crate::ui::ok(&text),
            Status::Warn => crate::ui::warn(&text),
            Status::Fail => crate::ui::fail(&text),
        });
        if let Some(fix) = &line.fix {
            human.push(crate::ui::next(fix));
        }
    }
    let values: Vec<_> = lines
        .iter()
        .map(|line| {
            json!({
                "name": line.name,
                "status": line.status.word(),
                "detail": line.detail,
                "fix": line.fix,
            })
        })
        .collect();
    let output = Output::new(
        lines.iter().map(plain).collect(),
        json!({ "checks": values, "failed": failed }),
    )
    .with_human(human);
    if failed == 0 {
        output
    } else {
        output.failed(Failure::new(
            "doctor",
            format!("{failed} check(s) failed"),
            None,
        ))
    }
}

/// `minifactory doctor`.
pub fn run() -> Result<Output> {
    Ok(report(&checks(&world::World::new())))
}

#[cfg(test)]
mod tests;
