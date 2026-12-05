//! Sending the spool (DEC-0106): the closed files, oldest first, each as one `events`
//! message, deleted once the server has acknowledged it.

use std::path::Path;

use minifactory_events::EventsError;
use minifactory_events::spool;
use minifactory_protocol::EventsBatch;

use minifactory_cli::client::{Client, ClientError};

/// Where the events go. Until `project add` (MIS-0147) keeps a project's address and
/// token, they come from the environment.
#[derive(Debug, Clone)]
pub struct Target {
    pub url: String,
    pub slug: String,
    pub token: String,
}

impl Target {
    /// The target the environment names, if it names one. The three variables go
    /// together: a partial one is an error that names the missing variable.
    pub fn from_env() -> Result<Option<Self>, String> {
        let url = std::env::var("MINIFACTORY_SERVER").ok();
        let slug = std::env::var("MINIFACTORY_PROJECT").ok();
        let token = std::env::var("MINIFACTORY_TOKEN").ok();
        match (url, slug, token) {
            (None, None, None) => Ok(None),
            (Some(url), Some(slug), Some(token)) => Ok(Some(Self { url, slug, token })),
            (url, slug, token) => {
                let missing: Vec<&str> = [
                    ("MINIFACTORY_SERVER", url.is_none()),
                    ("MINIFACTORY_PROJECT", slug.is_none()),
                    ("MINIFACTORY_TOKEN", token.is_none()),
                ]
                .into_iter()
                .filter_map(|(name, absent)| absent.then_some(name))
                .collect();
                Err(format!("{} is not set", missing.join(", ")))
            }
        }
    }

    pub fn client(&self) -> Result<Client, ClientError> {
        Client::new(&self.url, &self.slug, &self.token)
    }
}

/// What a run of the sender did.
#[derive(Debug, Default)]
pub struct Sent {
    pub files: usize,
    pub accepted: u64,
    pub duplicates: u64,
    pub refused: Vec<String>,
    /// Files still in the spool because the server could not be reached or refused one,
    /// and why. The files after the first that failed wait too, so order is kept.
    pub waiting: usize,
    pub stopped: Option<String>,
}

/// Sends every closed file of `dir`. A file whose events cannot be read is an error of
/// the machine, not of the server, and stops the run as one.
pub fn send(dir: &Path, client: &Client) -> Result<Sent, EventsError> {
    let files = spool::closed(dir)?;
    let mut sent = Sent::default();
    for (index, file) in files.iter().enumerate() {
        // A file that cannot be read stops the run with the reason, and the files after
        // it wait: sending them first would break the order.
        let events = match spool::read(file) {
            Ok(events) => events,
            Err(err) => {
                sent.waiting = files.len() - index;
                sent.stopped = Some(err.to_string());
                break;
            }
        };
        match client.events(&EventsBatch { events }) {
            Ok(ack) => {
                sent.files += 1;
                sent.accepted += ack.accepted;
                sent.duplicates += ack.duplicates;
                sent.refused.extend(ack.refused);
                // A concurrent run may have removed it after the same acknowledgement.
                match spool::remove(file) {
                    Ok(()) => {}
                    Err(EventsError::Io { cause, .. })
                        if cause.kind() == std::io::ErrorKind::NotFound => {}
                    Err(err) => return Err(err),
                }
            }
            Err(err) => {
                sent.waiting = files.len() - index;
                sent.stopped = Some(err.to_string());
                break;
            }
        }
    }
    Ok(sent)
}
