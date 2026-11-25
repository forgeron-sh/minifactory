//! What every command shows of an entity, whatever its type.

use std::borrow::Cow;

use minifactory_model::{
    Decision, Drive, Ending, EntityId, EntityKind, FixSnapshot, MilestoneSnapshot, MissionSnapshot,
    NumberedId, Question, Session, SessionEnd,
};
use minifactory_store::layout;
use minifactory_store::{Store, StoreError, Stored, StrayReason};
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::time::utc;

/// An entity type as the CLI shows it.
pub trait Shown: Stored {
    /// A session has no title of its own: its title is made from its fields.
    fn title(&self) -> Cow<'_, str>;
    /// The state name its snapshot writes, or that the reader computes for a session;
    /// `None` for a type without states.
    fn state(&self) -> Option<&'static str>;
    fn body(&self) -> Option<&str>;
}

impl Shown for MissionSnapshot {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.mission.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.mission.body)
    }
}

impl Shown for MilestoneSnapshot {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.milestone.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.name())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.milestone.body)
    }
}

impl Shown for FixSnapshot {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.item.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.name())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.item.body)
    }
}

impl Shown for Decision {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.title)
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.body)
    }
}

impl Shown for Drive {
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.name)
    }
    fn state(&self) -> Option<&'static str> {
        None
    }
    fn body(&self) -> Option<&str> {
        None
    }
}

impl Shown for Session {
    fn title(&self) -> Cow<'_, str> {
        Cow::Owned(format!("{} on {}", self.role, self.mission))
    }
    /// At the time of the call: `stale` is computed by the reader, never written.
    fn state(&self) -> Option<&'static str> {
        Some(Session::state(self, crate::write::now()).as_str())
    }
    fn body(&self) -> Option<&str> {
        None
    }
}

impl Shown for Question {
    /// Its first line: the rest of its text is its body.
    fn title(&self) -> Cow<'_, str> {
        Cow::Borrowed(self.first_line())
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state().as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.text)
    }
}

/// The plural a type is listed under, which is also its folder of refs.
pub const fn plural(kind: EntityKind) -> &'static str {
    layout::folder(kind)
}

/// One entity on one line, and as a JSON object.
#[derive(Debug, Clone)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub state: Option<&'static str>,
    /// What a type shows beyond its state, such as a drive's head and size: text at the
    /// end of its line, and fields of its JSON object.
    pub detail: Option<(String, serde_json::Map<String, Value>)>,
}

impl Row {
    pub fn of<S: Shown>(snapshot: &S) -> Self {
        Self {
            id: snapshot.id().to_string(),
            title: snapshot.title().into_owned(),
            state: snapshot.state(),
            detail: None,
        }
    }

    pub fn state_text(&self) -> &'static str {
        self.state.unwrap_or("-")
    }

    pub fn line(&self) -> String {
        let line = format!("{}  {:<20} {}", self.id, self.state_text(), self.title);
        match &self.detail {
            Some((text, _)) => format!("{line}  {text}"),
            None => line,
        }
    }

    pub fn json(&self) -> Value {
        let mut value = json!({ "id": self.id, "title": self.title, "state": self.state });
        if let (Some((_, fields)), Value::Object(map)) = (&self.detail, &mut value) {
            map.extend(fields.clone());
        }
        value
    }
}

/// A drive's head and size, for its row and its `show`: never saved, saved, or a
/// content ref that cannot be read, which is shown and not a failure (NB-0021).
pub fn drive_detail(
    store: &Store,
    id: minifactory_model::DriveId,
) -> (String, serde_json::Map<String, Value>) {
    let mut fields = serde_json::Map::new();
    let read = store
        .drive_head(id)
        .and_then(|head| Ok((head, store.drive_size(id)?)));
    let text = match read {
        Ok((Some(head), Some(size))) => {
            fields.insert("head".to_owned(), json!(head.to_string()));
            fields.insert("files".to_owned(), json!(size.files));
            fields.insert("bytes".to_owned(), json!(size.bytes));
            format!("head {head}  {} files  {} bytes", size.files, size.bytes)
        }
        Ok((None, _) | (Some(_), None)) => {
            fields.insert("head".to_owned(), Value::Null);
            fields.insert("files".to_owned(), json!(0));
            fields.insert("bytes".to_owned(), json!(0));
            "never saved".to_owned()
        }
        Err(err) => {
            fields.insert("head".to_owned(), Value::Null);
            fields.insert("unreadable".to_owned(), json!(err.to_string()));
            format!("content unreadable: {err}")
        }
    };
    (text, fields)
}

/// A session's mission, role, host and times, for its row, its `show` and its board:
/// times as text in UTC, and as Unix seconds in JSON like the snapshot.
pub fn session_detail(session: &Session) -> (String, serde_json::Map<String, Value>) {
    let mut fields = serde_json::Map::new();
    fields.insert("mission".to_owned(), json!(session.mission.to_string()));
    fields.insert("role".to_owned(), json!(session.role.as_str()));
    fields.insert("host".to_owned(), json!(session.host));
    fields.insert(
        "started_at".to_owned(),
        json!(session.started_at.as_unix_seconds()),
    );
    fields.insert(
        "last_heartbeat".to_owned(),
        json!(session.last_heartbeat.as_unix_seconds()),
    );
    fields.insert(
        "interval_seconds".to_owned(),
        json!(session.interval_seconds),
    );
    fields.insert("end".to_owned(), json!(session.end));
    let mut text = format!(
        "host {}  started {}  heartbeat {}",
        session.host,
        utc(session.started_at),
        utc(session.last_heartbeat)
    );
    match session.end {
        Some(SessionEnd::Ended { at, how }) => {
            let how = match how {
                Ending::Exited { code } => format!("exited {code}"),
                Ending::TimedOut => "timed out".to_owned(),
                Ending::Interrupted => "interrupted".to_owned(),
            };
            text.push_str(&format!("  ended {}  {how}", utc(at)));
        }
        Some(SessionEnd::Lost { at }) => text.push_str(&format!("  lost {}", utc(at))),
        None => {}
    }
    (text, fields)
}

pub const fn stray_reason(reason: StrayReason) -> &'static str {
    match reason {
        StrayReason::Misnamed => "its name is not one the store writes",
        StrayReason::Symbolic => "it is a symbolic ref",
        StrayReason::OtherEntity => "it holds another entity",
        StrayReason::Unreadable => "it holds no entity",
    }
}

/// A model identifier, or a failure that names the input and the command to find one.
pub fn parse<I: NumberedId>(input: &str, kind: EntityKind) -> Result<I, Failure> {
    input.parse::<I>().map_err(|err| {
        Failure::new(
            format!("cannot read identifier {input:?}"),
            err,
            Some(format!(
                "give a {kind} identifier such as {}; minifactory list {}",
                I::from_number(1),
                plural(kind)
            )),
        )
    })
}

/// Any entity's identifier.
pub fn parse_any(input: &str) -> Result<EntityId, Failure> {
    input.parse::<EntityId>().map_err(|err| {
        Failure::new(
            format!("cannot read identifier {input:?}"),
            err,
            Some("give an identifier such as MIS-0001; minifactory list missions".to_owned()),
        )
    })
}

/// The failure for an identifier that names nothing.
pub fn missing(id: &dyn std::fmt::Display, kind: EntityKind) -> Failure {
    Failure::new(
        format!("cannot read {id}"),
        "it does not exist in this repository",
        Some(format!(
            "minifactory list {}, or minifactory sync to fetch it",
            plural(kind)
        )),
    )
}

/// An entity read from its ref, or the failure that says why it cannot be.
pub fn read<S: Shown>(store: &Store, id: S::Id) -> Result<S, Failure> {
    match store.read::<S>(id) {
        Ok(Some(entry)) => Ok(entry.snapshot),
        Ok(None) => Err(missing(&id, <S::Id as NumberedId>::KIND)),
        Err(err) => Err(unreadable(&id, &err)),
    }
}

pub fn unreadable(id: &dyn std::fmt::Display, err: &StoreError) -> Failure {
    Failure::store(format!("cannot read {id}"), err)
}
