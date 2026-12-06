//! The triage job's session (DEC-0114): it belongs to the project, so it has no worktree
//! and no drives to keep in step. It runs in a scratch folder that holds the project pack
//! `start` writes, and the folder goes with the session.

use std::path::{Path, PathBuf};

use minifactory_cli::client::Client;
use minifactory_model::Role;
use minifactory_protocol::{Job, Outcome};

use super::launch::{self, Fill};
use super::session::{Context, agent_session, end, execute, label, settle};
use crate::failure::Failure;
use crate::output::warn_now;

/// A folder made for one session and removed when it ends, whichever way it ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(job: u64, what: &str) -> Result<Self, Failure> {
        // A counter, not the job's number: two projects of one runner can both hand out job 1.
        static FOLDERS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "minifactory-triage-{}-{}-{job}",
            std::process::id(),
            FOLDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path)
            .map_err(|err| Failure::new(what, format!("{}: {err}", path.display()), None))?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(err) = std::fs::remove_dir_all(&self.0) {
            warn_now(&format!("cannot remove {}: {err}", self.0.display()));
        }
    }
}

/// Runs the triage job `job`: its pack in a scratch folder, the agent launched there with
/// the job's token, and the end written with its log. The session's end is the exit of the
/// agent: no branch or drive is there to hold it to.
pub(super) fn run(
    ctx: &Context<'_>,
    job: &Job,
    own: &Client,
    token: &str,
) -> Result<Outcome, Failure> {
    let role = Role::Triage;
    let what = format!("cannot prepare {}", label(job));
    let scratch = Scratch::new(job.id, &what)?;
    crate::start::prepare_project(own, scratch.path(), Some(ctx.agent), &what)?;
    let model = job
        .needs
        .model
        .as_ref()
        .map(ToString::to_string)
        .or_else(|| ctx.pool.models.first().cloned())
        .unwrap_or_default();
    let effort = job.needs.effort.map_or("", launch::effort_word);
    let agent_session = agent_session();
    let fill = Fill {
        mission: "project",
        role,
        difficulty: "",
        model: &model,
        effort,
        agent_session: &agent_session,
    };
    let command = launch::command(ctx.agent, &fill, token, job.session, scratch.path())
        .ok_or_else(|| Failure::new(&what, "the agent has no command", None))?;
    let mut notes: Vec<String> = Vec::new();
    let mut say = |line: &str| {
        warn_now(line);
        notes.push(line.to_owned());
    };
    let (ending, outcome, mut bytes, heard) =
        execute(ctx, job, own, command, None, &mut say, &what)?;
    settle(ctx, job, own, role, heard, &mut bytes);
    for note in &notes {
        bytes.extend_from_slice(format!("minifactory: {note}\n").as_bytes());
    }
    end(ctx, own, job, role, ending, outcome, &bytes)?;
    Ok(outcome)
}
