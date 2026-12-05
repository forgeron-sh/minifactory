//! `minifactory report`: an agent says what slowed it down (DEC-0091).
//!
//! The report is an event of the `report` source, scrubbed like every event and sent
//! through the spool when a server is named. A report that cannot be written is printed
//! as a warning and the command still succeeds: a report never fails a session.

use anyhow::Result;
use minifactory_events::scrub::{Scrubber, load_key};
use minifactory_events::spool::{Sink, Spool};
use minifactory_events::write::Writer;
use minifactory_events::{Event, EventsError, new_id};
use minifactory_model::event::Envelope;
use minifactory_model::event::time::format_rfc3339;
use minifactory_model::friction::{REPORT_EVENT, Report};
use serde_json::json;

use crate::cli::ReportArgs;
use crate::events::send::Target;
use crate::events::{Places, host, now_ms};
use crate::failure::Failure;
use crate::output::Output;

pub fn run(args: &ReportArgs) -> Result<Output> {
    let report = Report {
        kind: args.kind,
        observed: args.observed.clone(),
        workaround: args.workaround.clone(),
        cost: args.cost.clone(),
        evidence: args.evidence.clone(),
        suspected_cause: args.suspected_cause.clone(),
    };
    match write(&report) {
        Ok(id) => Ok(Output::new(
            vec![format!("report {id} written")],
            json!({"written": true, "id": id}),
        )),
        Err(failure) => {
            let mut output = Output::new(
                vec!["report not written".to_owned()],
                json!({"written": false, "reason": failure.plain()}),
            );
            output.warn(format!("report not written: {}", failure.plain()));
            Ok(output)
        }
    }
}

fn write(report: &Report) -> Result<String, Failure> {
    let places = Places::from_env()?;
    let warehouse = places.warehouse();
    let host = host();
    let now = now_ms();
    let key =
        load_key(&warehouse.root().join("key")).map_err(|err| fail("cannot read the key", &err))?;
    let env: Vec<(String, String)> = std::env::vars_os()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            )
        })
        .collect();
    let scrubber = Scrubber::new(env, &key).map_err(|err| fail("cannot scrub", &err))?;

    let id = new_id(now).map_err(|err| fail("cannot make an id", &err))?;
    let source = format!("minifactory://report/{host}");
    let mut event: Event = Envelope::new(id, &source, REPORT_EVENT, &format_rfc3339(now));
    let mut data = serde_json::to_value(report)
        .map_err(|err| Failure::new("cannot encode the report", err, None))?;
    event.scrubbed = scrubber.scrub(&mut data);
    event.data = Some(data);
    event.session = std::env::var("MINIFACTORY_SESSION").ok();
    event.role = std::env::var("MINIFACTORY_ROLE").ok();
    event.cliversion = Some(env!("CARGO_PKG_VERSION").to_owned());
    event.instrversion = Some(
        include_str!("../../../instructions/VERSION")
            .trim()
            .to_owned(),
    );

    let target = Target::from_env()
        .map_err(|why| Failure::new("cannot reach the project server", why, None))?;
    match target {
        Some(target) => {
            let mut spool = Spool::new(places.spool(&target.slug));
            Sink::append(&mut spool, &event, now)
                .map_err(|err| fail("cannot spool the report", &err))?;
            spool
                .close(now)
                .map_err(|err| fail("cannot write the spool", &err))?;
        }
        None => {
            let mut writer = Writer::for_process(&warehouse, &host)
                .map_err(|err| fail("cannot write events", &err))?;
            writer
                .append(&event, now)
                .map_err(|err| fail("cannot write the report", &err))?;
        }
    }
    Ok(event.id)
}

fn fail(what: &str, err: &EventsError) -> Failure {
    Failure::new(what, err, None)
}
