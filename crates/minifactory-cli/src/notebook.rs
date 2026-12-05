//! `notebook`: the notes of the drive named `notebook` (DEC-0005), read from its last
//! save under its readers rule, open ones by default, and with `--for` only those a
//! mission's touches match (DEC-0015). It writes nothing. A note that cannot be read is
//! always listed with its reason: a finding silently dropped is what DEC-0005 warns of.

use anyhow::Result;
use minifactory_model::{Drive, DriveId, EntityKind, MissionId, MissionSnapshot, glob};
use minifactory_store::{StoreError, StrayReason};
use crate::state::{Store};
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;

/// The name of the drive that holds the notebook (DEC-0005).
pub(crate) const NAME: &str = "notebook";

/// The command that creates the notebook, as DEC-0005 describes it.
pub(crate) const CREATE: &str =
    "minifactory drive create --name notebook --scope project --layout free --writer reviewer";

/// The line that opens and closes a note's front matter.
const FENCE: &str = "+++";

/// A note's status (DEC-0005).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Open,
    Fixed,
    Obsolete,
}

impl Status {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Fixed => "fixed",
            Status::Obsolete => "obsolete",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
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
    /// The plain form: `note <id> <status> <file> <text>`, the free text last.
    fn line(&self) -> String {
        format!(
            "note {} {} {} {}",
            self.id,
            self.status.as_str(),
            self.file,
            self.text
        )
    }

    /// The human form: the identifier in its column, the file dimmed.
    fn human_line(&self) -> String {
        format!(
            "{}  {:<10} {}  {}",
            self.id,
            self.status.as_str(),
            crate::ui::paint(crate::ui::Tone::Dim, &self.file),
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
pub(crate) fn split(text: &str) -> Result<(&str, &str), String> {
    let no_front_matter = || format!("no front matter between {FENCE} lines");
    // A byte order mark is not part of the first line.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (opening, rest) = text.split_once('\n').ok_or_else(no_front_matter)?;
    if opening.trim_end() != FENCE {
        return Err(no_front_matter());
    }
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
pub(crate) fn field<'a>(table: &'a toml::Table, key: &str) -> Result<&'a str, String> {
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

/// The readable drive named `notebook`, the one with the lowest identifier if several
/// are. With none, a drive that cannot be read might be the notebook, so it is a
/// failure: creating a second one would hide it.
pub(crate) fn find(store: &Store) -> Result<Option<DriveId>, Failure> {
    let listing = store
        .list::<DriveId>()
        .map_err(|err| Failure::store("cannot list drives", &err))?;
    let mut ids = listing.ids;
    ids.sort();
    let mut unreadable: Option<(String, String)> = None;
    for id in ids {
        match store.read::<Drive>(id) {
            Ok(Some(entry)) if entry.snapshot.name == NAME => return Ok(Some(id)),
            Ok(Some(_) | None) => {}
            Err(err) => {
                unreadable.get_or_insert((id.to_string(), err.to_string()));
            }
        }
    }
    // A ref the store skips is a drive that cannot be read too, after those that were
    // listed.
    let unreadable = unreadable.or_else(|| {
        // A name the layout would not produce is never read as a drive, so it cannot be
        // the notebook; the other reasons might hide it.
        listing
            .strays
            .iter()
            .find(|stray| match stray.reason {
                StrayReason::Misnamed => false,
                StrayReason::Symbolic | StrayReason::OtherEntity | StrayReason::Unreadable => true,
            })
            .map(|stray| {
                (
                    stray.reference.clone(),
                    shown::stray_reason(stray.reason).to_owned(),
                )
            })
    });
    match unreadable {
        None => Ok(None),
        Some((which, reason)) => Err(Failure::new(
            format!("cannot tell whether a drive named {NAME} exists: {which} cannot be read"),
            reason,
            Some("minifactory list drives reports it".to_owned()),
        )),
    }
}

/// Why reading the notebook failed, with the command that fixes it.
pub(crate) fn failure(id: DriveId, actor: Actor, err: &StoreError) -> Failure {
    crate::drive::read_failure(
        &format!("cannot read the notebook {id}"),
        ("minifactory notebook", "minifactory notebook"),
        id,
        actor,
        err,
    )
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
                "no drive named {NAME}: this project has no notebook archive; minifactory notes lists the notes"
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
    // One walk of the history gives the count and the last save, after the checks that
    // the role may read the notebook.
    let drive = store
        .drive_read(id, role)
        .map_err(|err| failure(id, actor, &err))?;
    let saves = drive.history().len();
    let files = drive.files(saves).map_err(|err| failure(id, actor, &err))?;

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
    let mut human = text.clone();
    text.extend(kept.iter().map(|note| note.line()));
    human.extend(kept.iter().map(|note| note.human_line()));
    text.extend(unreadable.iter().map(Unreadable::line));
    human.extend(unreadable.iter().map(Unreadable::line));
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
    )
    .with_human(human))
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
