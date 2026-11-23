//! What every command shows of an entity, whatever its type.

use minifactory_model::{
    Decision, Drive, EntityId, EntityKind, FixSnapshot, MilestoneSnapshot, MissionSnapshot,
    NumberedId,
};
use minifactory_store::layout;
use minifactory_store::{Store, StoreError, Stored, StrayReason};
use serde_json::{Value, json};

use crate::failure::Failure;

/// An entity type as the CLI shows it.
pub trait Shown: Stored {
    fn title(&self) -> &str;
    /// The state name its snapshot writes; `None` for a type without states.
    fn state(&self) -> Option<&'static str>;
    fn body(&self) -> Option<&str>;
}

impl Shown for MissionSnapshot {
    fn title(&self) -> &str {
        &self.mission.title
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.mission.body)
    }
}

impl Shown for MilestoneSnapshot {
    fn title(&self) -> &str {
        &self.milestone.title
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.name())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.milestone.body)
    }
}

impl Shown for FixSnapshot {
    fn title(&self) -> &str {
        &self.item.title
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.state.name())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.item.body)
    }
}

impl Shown for Decision {
    fn title(&self) -> &str {
        &self.title
    }
    fn state(&self) -> Option<&'static str> {
        Some(self.status.as_str())
    }
    fn body(&self) -> Option<&str> {
        Some(&self.body)
    }
}

impl Shown for Drive {
    fn title(&self) -> &str {
        &self.name
    }
    fn state(&self) -> Option<&'static str> {
        None
    }
    fn body(&self) -> Option<&str> {
        None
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
}

impl Row {
    pub fn of<S: Shown>(snapshot: &S) -> Self {
        Self {
            id: snapshot.id().to_string(),
            title: snapshot.title().to_owned(),
            state: snapshot.state(),
        }
    }

    pub fn state_text(&self) -> &'static str {
        self.state.unwrap_or("-")
    }

    pub fn line(&self) -> String {
        format!("{}  {:<20} {}", self.id, self.state_text(), self.title)
    }

    pub fn json(&self) -> Value {
        json!({ "id": self.id, "title": self.title, "state": self.state })
    }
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
