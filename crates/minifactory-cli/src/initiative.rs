//! `minifactory initiative`: create an initiative (DEC-0063), the result aimed at over a
//! period, and move it. Every move is the human's (DEC-0010) but a reading of the
//! measure, and the server judges each, so a refused move is the server's own failure.
//! `show` and `list` are the generic reads.

use anyhow::Result;
use minifactory_model::{
    Authorizes, EntityKind, Initiative, InitiativeEvent, InitiativeId, Timestamp,
};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::Actor;
use crate::delivery::{move_of, planned, propose_plan};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{now, retried, writer};

/// The output of an initiative written by a command.
fn written(initiative: &Initiative) -> Output {
    Output::new(
        vec![format!(
            "initiative {} {} {}",
            initiative.id,
            initiative.status.as_str(),
            initiative.title
        )],
        json!({
            "id": initiative.id.to_string(),
            "state": initiative.status.as_str(),
            "title": initiative.title,
            "measure": initiative.measure,
            "target": initiative.target,
            "current": initiative.current(),
        }),
    )
}

/// A time given as seconds since the Unix epoch, or as `YYYY-MM-DD` at midnight UTC.
fn when(flag: &str, text: &str) -> Result<Timestamp, Failure> {
    let wrong = || {
        Failure::new(
            format!("cannot read {flag} {text:?}"),
            "a time is a date such as 2026-12-31, or seconds since the Unix epoch",
            Some("minifactory initiative new --help".to_owned()),
        )
        .usage_error()
    };
    if let Ok(seconds) = text.parse::<u64>() {
        return Ok(Timestamp::from_unix_seconds(seconds));
    }
    let mut parts = text.split('-').map(str::parse::<i64>);
    let (Some(Ok(year)), Some(Ok(month)), Some(Ok(day)), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(wrong());
    };
    // Days from the civil date, by Howard Hinnant's algorithm: the inverse of the one
    // `time` prints dates with.
    let shifted_year = if month <= 2 { year - 1 } else { year };
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year - era * 400;
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    let seconds = days
        .checked_mul(86_400)
        .and_then(|seconds| u64::try_from(seconds).ok())
        .ok_or_else(wrong)?;
    let at = Timestamp::from_unix_seconds(seconds);
    // A date that does not exist, such as 2026-02-31, prints as another one.
    if !crate::time::utc(at).starts_with(&format!("{year:04}-{month:02}-{day:02}T")) {
        return Err(wrong());
    }
    Ok(at)
}

#[expect(
    clippy::too_many_arguments,
    reason = "one argument for each field of the record"
)]
pub fn new(
    title: &str,
    why: &str,
    measure: &str,
    target: i64,
    from: Option<&str>,
    to: &str,
) -> Result<Output> {
    let what = "cannot create an initiative";
    let fix = "minifactory initiative new --title <one line> --why <a few lines> --measure <what and unit> --target <number> --to <date>";
    let from = match from {
        Some(text) => when("--from", text)?,
        None => now(),
    };
    let to = when("--to", to)?;
    // Checked before an identifier is allocated: the model refuses the same when the
    // initiative is written, which would burn the number.
    Initiative::check(title, why, measure, from, to)
        .map_err(|err| Failure::new(what, err, Some(fix.to_owned())))?;
    // Open to every role but the steward, which the server refuses (DEC-0063): a draft
    // waits on the human, which is the gate.
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let initiative = retried(what, "minifactory list initiatives", || {
        let id = writer.allocate::<InitiativeId>(actor)?;
        let initiative = Initiative::new(id, title, why, measure, target, (from, to))
            .map_err(|err| Failure::new(what, err, Some(fix.to_owned())))?;
        writer.append::<Initiative>(id, None, &Record::Created(initiative.clone()), actor)?;
        Ok(initiative)
    })?;
    let mut output = written(&initiative);
    output.push_line(format!(
        "next minifactory initiative plan {}",
        initiative.id
    ));
    Ok(output)
}

pub fn plan(input: &str) -> Result<Output> {
    let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
    let store = crate::init::open()?;
    let initiative = shown::read::<Initiative>(&store, id)?;
    let decision = propose_plan(
        Authorizes::Initiative(id),
        EntityKind::Initiative,
        &initiative.title,
        &initiative.why,
    )?;
    Ok(planned(&id, &decision))
}

fn moved(
    input: &str,
    verb: &str,
    make: impl Fn(InitiativeId) -> InitiativeEvent,
) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
    let event = Record::Event(make(id));
    let after = move_of::<Initiative>(actor, id, EntityKind::Initiative, verb, &event)?;
    Ok(written(&after))
}

pub fn start(input: &str) -> Result<Output> {
    moved(input, "start", |initiative| InitiativeEvent::Activated {
        initiative,
    })
}

pub fn review(input: &str) -> Result<Output> {
    moved(input, "review", |initiative| {
        InitiativeEvent::ReviewRequested { initiative }
    })
}

pub fn achieve(input: &str) -> Result<Output> {
    moved(input, "achieve", |initiative| InitiativeEvent::Achieved {
        initiative,
    })
}

pub fn drop(input: &str) -> Result<Output> {
    moved(input, "drop", |initiative| InitiativeEvent::Dropped {
        initiative,
    })
}

/// A reading of the measure: the one write an agent role makes on an initiative.
pub fn measure(input: &str, value: i64) -> Result<Output> {
    moved(input, "measure", |initiative| InitiativeEvent::Measured {
        initiative,
        value,
        at: now(),
    })
}

/// A new target, the human's to set: an agent records readings and never moves the goal
/// they are read against.
pub fn retarget(input: &str, target: i64) -> Result<Output> {
    moved(input, "retarget", |initiative| {
        InitiativeEvent::Retargeted { initiative, target }
    })
}

pub fn list(state: Option<&str>, json: bool) -> Result<Output> {
    crate::read::list(EntityKind::Initiative, state, None, json)
}

pub fn show(input: &str) -> Result<Output> {
    let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
    crate::read::show(&id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_a_date_or_seconds() {
        for (text, seconds) in [
            ("0", 0),
            ("1700000000", 1_700_000_000),
            ("1970-01-01", 0),
            ("2000-02-29", 951_782_400),
            ("2023-11-14", 1_699_920_000),
        ] {
            assert_eq!(
                when("--to", text).unwrap().as_unix_seconds(),
                seconds,
                "{text}"
            );
        }
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused() {
        for text in [
            "2026-02-31",
            "2026-13-01",
            "2026-00-10",
            "soon",
            "2026-01",
            "1969-12-31",
        ] {
            assert!(when("--to", text).is_err(), "{text}");
        }
    }
}
