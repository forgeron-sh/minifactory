//! The `git` source: a repository's commits, merges and reverts, read from
//! `git log` run with [`LOG_ARGS`].
//!
//! The id of each event is a ULID built from the commit's time and hash, so a replay
//! of the same history adds nothing.

use minifactory_model::event::registry::{GIT_COMMIT, GIT_MERGE, GIT_REVERT};
use minifactory_model::event::time::format_rfc3339;
use minifactory_model::event::{Envelope, Ulid};
use serde_json::{Map, Value, json};

use crate::Event;
use crate::source::Adapter;

/// The arguments the input is produced with: fields split by 0x1f, records by 0x1e.
pub const LOG_ARGS: &[&str] = &["log", "--all", "--format=%H%x1f%P%x1f%ct%x1f%s%x1f%b%x1e"];

pub struct GitAdapter;

impl Adapter for GitAdapter {
    fn parse(&self, input: &[u8]) -> Result<Vec<Event>, String> {
        let text = std::str::from_utf8(input).map_err(|err| format!("not UTF-8: {err}"))?;
        text.split('\u{1e}')
            .map(str::trim)
            .filter(|record| !record.is_empty())
            .map(event_of)
            .collect()
    }
}

fn event_of(record: &str) -> Result<Event, String> {
    let mut fields = record.splitn(5, '\u{1f}');
    let mut next = |name: &str| {
        fields
            .next()
            .ok_or_else(|| format!("a commit record has no {name}"))
    };
    let commit = next("hash")?.trim();
    let parents: Vec<&str> = next("parents")?.split_whitespace().collect();
    let seconds: u64 = next("time")?
        .trim()
        .parse()
        .map_err(|_| format!("{commit}: the commit time is not a number"))?;
    let summary = next("subject")?;
    let body = next("body").unwrap_or("");
    let reverts = body
        .split("This reverts commit ")
        .nth(1)
        .map(|rest| {
            rest.chars()
                .take_while(char::is_ascii_hexdigit)
                .collect::<String>()
        })
        .filter(|hash| !hash.is_empty());
    let kind = if parents.len() > 1 {
        GIT_MERGE
    } else if reverts.is_some() || summary.starts_with("Revert \"") {
        GIT_REVERT
    } else {
        GIT_COMMIT
    };
    let ms = seconds.saturating_mul(1000);
    let digits = commit
        .get(..20)
        .ok_or_else(|| format!("{commit:?} is not a commit hash"))?;
    let random =
        u128::from_str_radix(digits, 16).map_err(|_| format!("{commit:?} is not a commit hash"))?;
    let time = format_rfc3339(i64::try_from(ms).map_err(|_| format!("{commit}: time too far"))?);
    let mut event: Event = Envelope::new(Ulid::from_parts(ms, random), "", kind, &time);
    event.subject = Some(commit.to_owned());
    let mut data = Map::new();
    data.insert("commit".to_owned(), json!(commit));
    data.insert("parents".to_owned(), json!(parents));
    data.insert("summary".to_owned(), json!(summary));
    if let Some(hash) = reverts {
        data.insert("reverts".to_owned(), json!(hash));
    }
    event.data = Some(Value::Object(data));
    Ok(event)
}
