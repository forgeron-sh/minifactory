//! The server's part of the flow that closes GitHub issues (DEC-0065): a ticket that came
//! from an issue keeps its number, and the issue is closed when the ticket is `done`. The
//! issue is a view and never the source, so an issue closed by hand while its ticket is
//! open stays as it is, and a failing host never holds the project back: it is said once
//! and the next pass tries again.

use std::collections::BTreeSet;
use std::sync::Arc;

use minifactory_model::{Source, TicketId, TicketStatus};
use minifactory_protocol::{Entity, Kind};
use tokio::task::JoinHandle;

use crate::change_flow::FlowError;
use crate::checks_flow::blocking;
use crate::code::CodeBackend;
use crate::project::Project;

/// Closes the issue of each ticket that is done, and says how many it closed now.
/// `closed` holds the tickets whose issue was closed by an earlier call, so a ticket is
/// closed once while the server runs; closing an issue that is closed is harmless on the
/// host, which is what a restart does once.
pub async fn close_done(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    closed: &mut BTreeSet<TicketId>,
) -> Result<usize, FlowError> {
    let mut count = 0;
    let mut first_failure = None;
    for versioned in project.entities(Kind::Ticket).await? {
        let Entity::Ticket(ticket) = versioned.entity else {
            continue;
        };
        let (TicketStatus::Done, Source::GithubIssue { number }) = (ticket.status, ticket.source)
        else {
            continue;
        };
        if closed.contains(&ticket.id) {
            continue;
        }
        let repository = repository.to_owned();
        let backend = Arc::clone(backend);
        match blocking(move || backend.close_issue(&repository, number)).await {
            Ok(()) => {
                closed.insert(ticket.id);
                count += 1;
            }
            Err(err) => {
                first_failure.get_or_insert(err);
            }
        }
    }
    match first_failure {
        Some(err) => Err(err),
        None => Ok(count),
    }
}

/// Closes the issues of the tickets that are done now, and again at each write the project
/// announces. A failure is said once on stderr.
pub fn watch(
    project: Arc<Project>,
    backend: Arc<dyn CodeBackend>,
    repository: String,
) -> JoinHandle<()> {
    let mut announced = project.subscribe();
    tokio::spawn(async move {
        let mut closed = BTreeSet::new();
        let mut saying: Option<String> = None;
        loop {
            match close_done(&project, &backend, &repository, &mut closed).await {
                Ok(_) => saying = None,
                Err(err) => {
                    let said = err.to_string();
                    if saying.as_ref() != Some(&said) {
                        eprintln!("issues: {said}");
                    }
                    saying = Some(said);
                }
            }
            // Lagging only means writes were missed: the next pass reads the state.
            if let Err(tokio::sync::broadcast::error::RecvError::Closed) = announced.recv().await {
                return;
            }
        }
    })
}
