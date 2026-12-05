//! The server's tick (MIS-0251): every `sweep.every` seconds each project writes what has
//! come due. The server is the orchestrator (DEC-0110), so a project with no runner still
//! assumes its questions. What is due is the model's to say; this file only reads the
//! project, asks, and writes each answer as the policy (DEC-0074) through the project's
//! writer, one transaction per write.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use minifactory_model::sweep::{Due, due};
use minifactory_model::{EntityId, Question, Timestamp};
use minifactory_protocol::{Append, Command, Entity, Event, Kind, Refusal, TokenKind};
use tokio::task::JoinHandle;

use crate::project::Project;
use crate::writer::{Caller, FLOW_TOKEN, Work};

/// The shortest time between two sweeps a configuration may ask for.
pub const MIN_EVERY: Duration = Duration::from_secs(5);

/// The time between two sweeps when `server.toml` says nothing.
pub const DEFAULT_EVERY: Duration = Duration::from_secs(60);

/// The wall clock, as the model counts time.
pub fn system_now() -> Timestamp {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    Timestamp::from_unix_seconds(seconds)
}

/// Writes what has come due on `project` at `now`, and says how many writes it made. A
/// write that fails does not hide the others: the first failure is returned once they have
/// all been tried, and the next sweep tries again.
pub async fn sweep(project: &Project, now: Timestamp) -> Result<usize, Refusal> {
    let settings = project.settings().await?.settings;
    let versioned = project.entities(Kind::Question).await?;
    let mut questions = Vec::new();
    let mut sequences = std::collections::HashMap::new();
    for item in versioned {
        if let Entity::Question(question) = item.entity {
            sequences.insert(question.id, item.sequence);
            questions.push(question);
        }
    }
    let mut written = 0;
    let mut first_failure = None;
    for write in due(&questions as &[Question], &settings, now) {
        let Due::AssumeQuestion { question, .. } = write;
        let Some(sequence) = sequences.get(&question).copied() else {
            continue;
        };
        let work = Work::Command(Command::Append(Append {
            actor: write.actor(),
            id: EntityId::Question(question),
            sequence,
            event: Event::Question(write.question_event()),
        }));
        match project
            .write(Caller::new(FLOW_TOKEN, TokenKind::Runner), work)
            .await
        {
            Ok(_) => written += 1,
            // Moved since it was read, e.g. answered: the next sweep reads it again.
            Err(Refusal::Moved { .. }) => {}
            Err(err) => {
                first_failure.get_or_insert(err);
            }
        }
    }
    // The leases that lapsed put their jobs back and mark their sessions lost (DEC-0102).
    // Not counted: they are no question assumed, and a claim does the same on its own.
    if let Err(err) = project
        .write(
            Caller::new(FLOW_TOKEN, TokenKind::Runner),
            Work::Expire {
                at: now.as_unix_seconds(),
            },
        )
        .await
    {
        first_failure.get_or_insert(err);
    }
    match first_failure {
        Some(err) => Err(err),
        None => Ok(written),
    }
}

/// Runs `once` every `every`, the first time at once, so a server that restarts catches up
/// before anything else. A failure is said once through `say` and the next tick tries
/// again, as the checks poll does; the same failure on the next tick is not said again.
pub async fn run<F, Fut>(every: Duration, mut once: F, say: impl Fn(&str))
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<usize, Refusal>>,
{
    let mut ticks = tokio::time::interval(every);
    let mut saying: Option<String> = None;
    loop {
        ticks.tick().await;
        match once().await {
            Ok(_) => saying = None,
            Err(err) => {
                let said = err.to_string();
                if saying.as_ref() != Some(&said) {
                    say(&said);
                }
                saying = Some(said);
            }
        }
    }
}

/// Sweeps `project` every `every` for as long as the server runs.
pub fn tick(project: Arc<Project>, every: Duration) -> JoinHandle<()> {
    tokio::spawn(async move {
        run(
            every,
            || {
                let project = Arc::clone(&project);
                async move { sweep(&project, system_now()).await }
            },
            |said| eprintln!("sweep: {said}"),
        )
        .await;
    })
}
