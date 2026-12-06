//! What a session's agent exported, scrubbed and stamped like every other source, and put
//! in the spool for the server (DEC-0106).

use std::collections::HashSet;
use std::path::Path;

use minifactory_events::scrub::{Scrubber, load_key};
use minifactory_events::source::{Adapter, Stamp, ingest};
use minifactory_events::spool::Spool;
use minifactory_events::{Event, EventsError};

use crate::events::{Places, host, now_ms};
use crate::failure::Failure;

/// Events the receiver already decoded, handed to the pipeline as if an adapter had parsed
/// them.
struct Heard(Vec<Event>);

impl Adapter for Heard {
    fn parse(&self, _input: &[u8]) -> Result<Vec<Event>, String> {
        Ok(self.0.clone())
    }
}

/// Scrubs, stamps and spools `events` under `dir`. Returns the lines of the events the
/// envelope refused.
pub fn spool(dir: &Path, events: Vec<Event>) -> Result<Vec<String>, Failure> {
    let fail = |what: &str, err: &EventsError| Failure::new(what, err, None);
    let places = Places::from_env()?;
    let key = load_key(&places.warehouse().root().join("key"))
        .map_err(|err| fail("cannot read the key", &err))?;
    let scrubber =
        Scrubber::new(std::env::vars(), &key).map_err(|err| fail("cannot scrub", &err))?;
    let now = now_ms();
    let stamp = Stamp {
        name: "claude-code".to_owned(),
        source: format!("minifactory://claude-code/{}", host()),
        project: None,
        cliversion: Some(env!("CARGO_PKG_VERSION").to_owned()),
        instrversion: Some(
            include_str!("../../../../instructions/VERSION")
                .trim()
                .to_owned(),
        ),
        now_ms: now,
    };
    let mut spool = Spool::new(dir);
    let done = ingest(
        &Heard(events),
        &[],
        &stamp,
        &scrubber,
        &HashSet::new(),
        &mut spool,
        &now_ms,
    )
    .map_err(|err| fail("cannot spool the events", &err))?;
    spool
        .close(now)
        .map_err(|err| fail("cannot write the spool", &err))?;
    Ok(done.refused)
}
