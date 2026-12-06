//! The real [`Probe`](super::Probe): the server, git, the files and the `PATH` of this
//! machine. Nothing here writes.

use std::path::Path;
use std::process::{Command, Stdio};

use minifactory_cli::client::Client;
use minifactory_cli::connection::{self, ProjectUrl};

use super::{PoolFact, Probe};

pub struct World;

impl World {
    pub const fn new() -> Self {
        Self
    }

    fn client(&self) -> Result<Client, String> {
        let address = self.project().ok_or("no project is added")?;
        let url = ProjectUrl::parse(&address).map_err(|err| err.to_string())?;
        let token = connection::token_for(&url.server).map_err(|err| err.to_string())?;
        Client::new(&url.server, &url.project, &token).map_err(|err| err.to_string())
    }
}

fn first_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether `origin` of the repository at `dir` answers, with these credentials and no
/// prompt. No ref is asked for: a bare repository nobody pushed to has no `HEAD`, and is
/// reachable all the same.
pub(super) fn ls_remote(dir: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .args(["ls-remote", "origin"])
        .current_dir(dir)
        // A credential prompt would hang the report.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "true")
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("cannot run git: {err}"))?;
    if output.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&output.stderr);
    let why = first_line(&why);
    Err(if why.is_empty() {
        "git ls-remote origin failed".to_owned()
    } else {
        why
    })
}

fn runnable(path: &Path) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

impl Probe for World {
    fn project(&self) -> Option<String> {
        let dir = std::env::current_dir().ok()?;
        let store = minifactory_store::Store::discover(&dir).ok()?;
        store.config_value(connection::SERVER_KEY).ok().flatten()
    }

    fn server(&self) -> Result<(), String> {
        let client = self.client()?;
        client.health().map_err(|err| err.to_string())?;
        client.sync_id().map(|_| ()).map_err(|err| err.to_string())
    }

    fn warehouse(&self) -> Result<(), String> {
        self.client()?
            .events_query("select 1")
            .map(|_| ())
            .map_err(|err| err.to_string())
    }

    fn git_remote(&self) -> Result<(), String> {
        ls_remote(Path::new("."))
    }

    fn machine(&self) -> Result<Vec<PoolFact>, String> {
        let machine = crate::machine::load("doctor").map_err(|failure| failure.to_string())?;
        Ok(machine
            .pools
            .into_iter()
            .map(|pool| PoolFact {
                name: pool.name,
                agent: pool.agent,
            })
            .collect())
    }

    fn agent_program(&self, name: &str) -> Result<String, String> {
        let file = crate::run::agent_file("doctor").map_err(|failure| failure.to_string())?;
        let config = file
            .get(name)
            .ok_or_else(|| format!("agent.toml declares no agent {name}"))?;
        config
            .command
            .first()
            .cloned()
            .ok_or_else(|| format!("agent {name} has an empty command"))
    }

    fn on_path(&self, program: &str) -> bool {
        if program.contains(std::path::MAIN_SEPARATOR) || program.contains('/') {
            return runnable(Path::new(program));
        }
        let Some(path) = std::env::var_os("PATH") else {
            return false;
        };
        std::env::split_paths(&path).any(|dir| {
            runnable(&dir.join(program)) || runnable(&dir.join(format!("{program}.exe")))
        })
    }

    fn registered_pools(&self) -> Result<Vec<String>, String> {
        let known = self.client()?.machines().map_err(|err| err.to_string())?;
        Ok(known.into_iter().map(|known| known.pool.name).collect())
    }
}
