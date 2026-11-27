//! `notebook`: the notes of the drive named `notebook` (DEC-0005), read from its last
//! save under its readers rule, open ones by default, and with `--for` only those a
//! mission's touches match (DEC-0015). It writes nothing. A note that cannot be read is
//! always listed with its reason: a finding silently dropped is what DEC-0005 warns of.

use anyhow::Result;
use minifactory_model::{Drive, DriveId, EntityKind, MissionId, MissionSnapshot, glob};
use minifactory_store::{Store, StoreError};
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;

/// The name of the drive that holds the notebook (DEC-0005).
const NAME: &str = "notebook";

/// The command that creates the notebook, as DEC-0005 describes it.
const CREATE: &str = "minifactory drive create --name notebook --scope shared --lifetime permanent --layout free --writer reviewer";

/// The line that opens and closes a note's front matter.
const FENCE: &str = "+++";

/// A note's status (DEC-0005).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Open,
    Fixed,
    Obsolete,
}

impl Status {
    const fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Fixed => "fixed",
            Status::Obsolete => "obsolete",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [Status::Open, Status::Fixed, Status::Obsolete]
            .into_iter()
            .find(|status| status.as_str() == text)
    }
}

/// A note whose front matter could be read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Note {
    path: String,
    id: String,
    status: Status,
    file: String,
    /// The first line of its text that is not blank; empty when it has none.
    text: String,
}

impl Note {
    fn line(&self) -> String {
        format!(
            "{}  {}  {}  {}",
            self.id,
            self.status.as_str(),
            self.file,
            self.text
        )
    }

    fn json(&self) -> Value {
        json!({
            "path": self.path,
            "id": self.id,
            "status": self.status.as_str(),
            "file": self.file,
            "text": self.text,
        })
    }
}

/// A file of the notebook that is not a note it can list, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Unreadable {
    path: String,
    reason: String,
}

impl Unreadable {
    fn line(&self) -> String {
        format!("unreadable {}: {}", self.path, self.reason)
    }

    fn json(&self) -> Value {
        json!({ "path": self.path, "reason": self.reason })
    }
}

/// The front matter of `text` and the text after it, or why there is none.
fn split(text: &str) -> Result<(&str, &str), String> {
    let no_front_matter = || format!("no front matter between {FENCE} lines");
    let rest = text
        .strip_prefix(FENCE)
        .and_then(|rest| {
            rest.strip_prefix("\r\n")
                .or_else(|| rest.strip_prefix('\n'))
        })
        .ok_or_else(no_front_matter)?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == FENCE {
            let front = rest.get(..offset).ok_or_else(no_front_matter)?;
            let after = rest.get(offset + line.len()..).unwrap_or("");
            return Ok((front, after));
        }
        offset += line.len();
    }
    Err(no_front_matter())
}

/// A string field of the front matter, or why it cannot be used.
fn field<'a>(table: &'a toml::Table, key: &str) -> Result<&'a str, String> {
    match table.get(key) {
        None => Err(format!("no {key} in its front matter")),
        Some(toml::Value::String(value)) => Ok(value),
        Some(_) => Err(format!("its {key} is not a string")),
    }
}

/// The note in file `path`, or why it cannot be listed.
fn parse(path: &str, bytes: &[u8]) -> Result<Note, Unreadable> {
    let unreadable = |reason: String| Unreadable {
        path: path.to_owned(),
        reason,
    };
    let text =
        std::str::from_utf8(bytes).map_err(|_| unreadable("it is not UTF-8 text".to_owned()))?;
    let (front, after) = split(text).map_err(unreadable)?;
    let table: toml::Table = toml::from_str(front).map_err(|err| {
        unreadable(format!(
            "its front matter is not TOML: {}",
            err.message().lines().next().unwrap_or("")
        ))
    })?;
    let status = field(&table, "status").map_err(unreadable)?;
    let status = Status::parse(status).ok_or_else(|| {
        unreadable(format!(
            "its status {status:?} is not open, fixed or obsolete"
        ))
    })?;
    let id = field(&table, "id").map_err(unreadable)?;
    let file = field(&table, "file").map_err(unreadable)?;
    let first = after
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    Ok(Note {
        path: path.to_owned(),
        id: id.to_owned(),
        status,
        file: file.to_owned(),
        text: first.to_owned(),
    })
}

/// The drive named `notebook`, the one with the lowest identifier if several are; a
/// drive that cannot be read is left to `list drives`, which reports it.
fn find(store: &Store) -> Result<Option<DriveId>, Failure> {
    let listing = store
        .list::<DriveId>()
        .map_err(|err| Failure::store("cannot list drives", &err))?;
    let mut ids = listing.ids;
    ids.sort();
    Ok(ids.into_iter().find(
        |id| matches!(store.read::<Drive>(*id), Ok(Some(entry)) if entry.snapshot.name == NAME),
    ))
}

/// Why reading the notebook failed, with the command that fixes it.
fn failure(id: DriveId, actor: Actor, err: &StoreError) -> Failure {
    let what = format!("cannot read the notebook {id}");
    match err {
        StoreError::DriveRefused { .. } => Failure::new(
            format!("cannot run minifactory notebook as {actor}"),
            err,
            Some(format!(
                "a reader of {id} runs minifactory notebook, or the human does"
            )),
        ),
        StoreError::Missing { .. } => shown::missing(&id, EntityKind::Drive),
        StoreError::DriveCleaned { at, .. } => crate::drive::cleaned(&what, id, *at),
        StoreError::NoSuchSave { .. }
        | StoreError::NotCleanable(_)
        | StoreError::CleanNotPushed { .. }
        | StoreError::Git { .. }
        | StoreError::Corrupt { .. }
        | StoreError::Invalid { .. }
        | StoreError::Board(_)
        | StoreError::Refused(_)
        | StoreError::Conflict { .. }
        | StoreError::Exhausted(_)
        | StoreError::Transport { .. }
        | StoreError::Rejected { .. }
        | StoreError::WorktreeHeld { .. }
        | StoreError::WorktreeDirty { .. }
        | StoreError::MergeDetached
        | StoreError::MergeOntoMissionBranch { .. }
        | StoreError::MissionBranchMissing { .. }
        | StoreError::MergeConflict { .. }
        | StoreError::BaseDirty { .. }
        | StoreError::BaseMoved { .. }
        | StoreError::NeedsGroup { .. }
        | StoreError::CounterLowered { .. }
        | StoreError::NotAllocated { .. }
        | StoreError::Locked { .. }
        | StoreError::NoRepository { .. }
        | StoreError::NotARemote { .. }
        | StoreError::UnreadableItem { .. }
        | StoreError::Unhashable { .. }
        | StoreError::WrongRecord { .. }
        | StoreError::DriveContent { .. }
        | StoreError::DriveMoved { .. }
        | StoreError::DriveFolder { .. } => Failure::store_or(
            what,
            err,
            format!(
                "minifactory show {id}; minifactory list drives reports a content ref that cannot be read"
            ),
        ),
    }
}

pub fn run(mission: Option<&str>, all: bool) -> Result<Output> {
    let actor = Actor::from_env()?;
    let mission: Option<MissionId> = mission
        .map(|input| shown::parse(input, EntityKind::Mission))
        .transpose()?;
    let store = crate::init::open()?;
    let touches = mission
        .map(|id| shown::read::<MissionSnapshot>(&store, id).map(|s| s.mission.touches))
        .transpose()?;
    let Some(id) = find(&store)? else {
        return Ok(Output::new(
            vec![format!(
                "no drive named {NAME}; a human creates it: {CREATE}"
            )],
            json!({
                "drive": null,
                "for": mission.map(|id| id.to_string()),
                "touches": touches,
                "all": all,
                "notes": [],
                "unreadable": [],
            }),
        ));
    };
    let role = role_of(actor);
    // Save 0 reads nothing, so this checks only that the role may read the notebook,
    // before its saves are counted.
    store
        .drive_save_files(id, 0, role)
        .map_err(|err| failure(id, actor, &err))?;
    let saves = store
        .drive_history(id)
        .map_err(|err| failure(id, actor, &err))?
        .len();
    let files = store
        .drive_save_files(id, saves, role)
        .map_err(|err| failure(id, actor, &err))?;

    let mut notes = Vec::new();
    let mut unreadable = Vec::new();
    for (path, bytes) in &files {
        match parse(path, bytes) {
            Ok(note) => notes.push(note),
            Err(note) => unreadable.push(note),
        }
    }
    let kept: Vec<&Note> = notes
        .iter()
        .filter(|note| all || note.status == Status::Open)
        .filter(|note| match &touches {
            Some(touches) if !touches.is_empty() => {
                touches.iter().any(|touch| glob::matches(touch, &note.file))
            }
            Some(_) | None => true,
        })
        .collect();

    let mut text = Vec::new();
    if let (Some(mission), Some(touches)) = (mission, &touches)
        && touches.is_empty()
    {
        text.push(format!("{mission} has no touches: every note is listed"));
    }
    if saves == 0 {
        text.push(format!("{id} was never saved: no note"));
    }
    text.extend(kept.iter().map(|note| note.line()));
    text.extend(unreadable.iter().map(Unreadable::line));
    Ok(Output::new(
        text,
        json!({
            "drive": id.to_string(),
            "save": saves,
            "for": mission.map(|id| id.to_string()),
            "touches": touches,
            "all": all,
            "notes": kept.iter().map(|note| note.json()).collect::<Vec<_>>(),
            "unreadable": unreadable.iter().map(Unreadable::json).collect::<Vec<_>>(),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_is_split_from_the_text() {
        assert_eq!(
            split("+++\na = 1\n+++\n\ntext\n"),
            Ok(("a = 1\n", "\ntext\n"))
        );
        assert_eq!(
            split("+++\r\na = 1\r\n+++\r\ntext"),
            Ok(("a = 1\r\n", "text"))
        );
        assert!(split("text\n+++\n").is_err());
        assert!(split("+++\na = 1\n").is_err());
    }

    #[test]
    fn the_opening_fence_may_have_trailing_blanks_and_follow_a_byte_order_mark() {
        assert_eq!(split("+++  \na = 1\n+++\nt"), Ok(("a = 1\n", "t")));
        assert_eq!(split("+++\t \r\na = 1\r\n+++\r\nt"), Ok(("a = 1\r\n", "t")));
        assert_eq!(split("\u{feff}+++\na = 1\n+++\nt"), Ok(("a = 1\n", "t")));
        assert_eq!(
            split("\u{feff}+++ \r\na = 1\r\n+++\r\nt"),
            Ok(("a = 1\r\n", "t"))
        );
    }

    #[test]
    fn any_other_first_line_keeps_its_reason() {
        for text in [
            "",
            "text\n+++\n",
            "++++\na\n+++\n",
            "+++ x\na\n+++\n",
            "\u{feff}\u{feff}+++\na\n+++\n",
            " +++\na\n+++\n",
        ] {
            assert_eq!(
                split(text),
                Err("no front matter between +++ lines".to_owned()),
                "{text:?}"
            );
        }
    }
}
