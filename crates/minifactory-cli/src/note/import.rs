//! `note import`: each file of the archive drive named `notebook` becomes one typed note
//! (DEC-0046). This module is the pure half: a file's bytes map to a planned note or to
//! the reason it is skipped, and nothing is read from or written to the store.

use minifactory_model::DriveId;
use minifactory_model::note::{
    Actor as NoteActor, Evidence, MAX_TITLE_CHARS, NoteLink, check_body, check_line, check_link,
};

use crate::notebook::{Status, field, split};

/// The keys an old note may hold; any other makes the file a skip, so that a field the
/// import does not know is never dropped silently.
const KEYS: [&str; 10] = [
    "id",
    "status",
    "source",
    "file",
    "commit",
    "kind",
    "actor",
    "evidence",
    "disposition",
    "fixed_by",
];

/// The type each old `kind` becomes; a note with no kind is a note.
const KINDS: [(&str, Type); 12] = [
    ("defect", Type::Defect),
    ("risk", Type::Risk),
    ("trap", Type::Trap),
    ("question", Type::Question),
    ("design", Type::Debt),
    ("refactor", Type::Debt),
    ("smell", Type::Debt),
    ("improvement", Type::Debt),
    ("wording", Type::Debt),
    ("gap", Type::Debt),
    ("test", Type::Debt),
    ("process", Type::Note),
];

/// The note types an old note can become: the six that have an `open` start, no alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Question,
}

impl Type {
    /// The word `note write` and `notes` use for the type.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Type::Debt => "debt",
            Type::Defect => "defect",
            Type::Risk => "risk",
            Type::Note => "note",
            Type::Trap => "trap",
            Type::Question => "question",
        }
    }
}

/// The move that takes a note from its first status to its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Move {
    Fix,
    Mitigate,
    Archive,
    Obsolete(String),
    Answer(String),
}

/// A note as it will be written, before the store gives it an identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) kind: Type,
    /// The old identifier, `NB-` and four digits.
    pub(crate) notebook_id: String,
    /// The status after the move, or the first status when there is none.
    pub(crate) status: &'static str,
    pub(crate) moved: Option<Move>,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) links: Vec<NoteLink>,
    pub(crate) evidence: Option<Evidence>,
    pub(crate) actor: Option<NoteActor>,
}

/// The status a note ends in and the move that takes it there from its first status
/// (DEC-0046). `reason` is the line of an `obsolete` move and the default answer.
fn target(
    kind: Type,
    old: Status,
    reason: String,
    disposition: Option<&str>,
) -> (&'static str, Option<Move>) {
    match (kind, old) {
        (Type::Debt | Type::Defect | Type::Risk | Type::Note | Type::Question, Status::Open) => {
            ("open", None)
        }
        (Type::Trap, Status::Open) => ("active", None),
        (Type::Debt | Type::Defect, Status::Fixed) => ("fixed", Some(Move::Fix)),
        (Type::Risk, Status::Fixed) => ("mitigated", Some(Move::Mitigate)),
        (Type::Debt | Type::Defect | Type::Risk | Type::Trap, Status::Obsolete)
        | (Type::Trap, Status::Fixed) => ("obsolete", Some(Move::Obsolete(reason))),
        (Type::Note, Status::Fixed | Status::Obsolete) => ("archived", Some(Move::Archive)),
        (Type::Question, Status::Fixed | Status::Obsolete) => (
            "answered",
            Some(Move::Answer(disposition.map_or(reason, str::to_owned))),
        ),
    }
}

/// The title a file name gives: its slug, hyphens as spaces, first letter in upper case.
fn slug_title(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?.strip_suffix(".md")?;
    let rest = name.strip_prefix("NB-")?;
    let (digits, slug) = rest.split_at_checked(4)?;
    let slug = slug.strip_prefix('-')?;
    if slug.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let spaced = slug.replace('-', " ");
    let mut chars = spaced.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

/// `line` as a title: cut with an ellipsis when over the limit.
fn cut(line: &str) -> String {
    if line.chars().count() > MAX_TITLE_CHARS {
        let kept: String = line.chars().take(MAX_TITLE_CHARS - 1).collect();
        format!("{kept}…")
    } else {
        line.to_owned()
    }
}

/// The note in the file `path` of drive `drive`, or the reason it is skipped.
pub(crate) fn plan(path: &str, bytes: &[u8], drive: DriveId) -> Result<Plan, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "it is not UTF-8 text".to_owned())?;
    let (front, after) = split(text)?;
    let table: toml::Table = toml::from_str(front).map_err(|err| {
        format!(
            "its front matter is not TOML: {}",
            err.message().lines().next().unwrap_or("")
        )
    })?;
    let id = field(&table, "id")?;
    let numbered = id
        .strip_prefix("NB-")
        .is_some_and(|digits| digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()));
    if !numbered {
        return Err(format!("its id {id:?} is not NB- and four digits"));
    }
    let old = field(&table, "status")?;
    let old = Status::parse(old)
        .ok_or_else(|| format!("its status {old:?} is not open, fixed or obsolete"))?;
    let kind = match table.get("kind") {
        Some(toml::Value::String(word)) => KINDS
            .iter()
            .find(|(name, _)| name == word)
            .map(|(_, kind)| *kind)
            .ok_or_else(|| {
                let names: Vec<&str> = KINDS.iter().map(|(name, _)| *name).collect();
                format!("its kind {word:?} is not one of {}", names.join(", "))
            })?,
        Some(_) | None => Type::Note,
    };
    if let Some(key) = table.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(format!("its key {key:?} is not one of {}", KEYS.join(", ")));
    }
    for (key, value) in &table {
        if !value.is_str() {
            return Err(format!("its {key} is not a string"));
        }
    }
    let get = |key: &str| table.get(key).and_then(toml::Value::as_str);

    let lines: Vec<&str> = after.lines().collect();
    let first = lines.iter().position(|line| !line.trim().is_empty());
    let last = lines.iter().rposition(|line| !line.trim().is_empty());
    let (Some(first), Some(last)) = (first, last) else {
        return Err("no text after its front matter".to_owned());
    };
    let text = lines.get(first..=last).unwrap_or_default().join("\n");

    let title = match slug_title(path) {
        Some(title) => title,
        None => cut(lines.get(first).map_or("", |line| line.trim())),
    };
    check_line("title", &title).map_err(|err| format!("its title is refused: {err}"))?;

    let disposition = get("disposition").filter(|text| *text != "none");
    let link = match (get("file"), get("commit")) {
        (Some(file), Some(commit)) if !file.contains(char::is_whitespace) => {
            let link = NoteLink::Code {
                path: file.to_owned(),
                commit: commit.to_owned(),
            };
            check_link(1, &link).is_ok().then_some(link)
        }
        _ => None,
    };
    let evidence = match kind {
        Type::Defect => get("evidence").and_then(|value| value.parse::<Evidence>().ok()),
        Type::Debt | Type::Risk | Type::Note | Type::Trap | Type::Question => None,
    };
    let actor = match kind {
        Type::Defect | Type::Risk => get("actor").and_then(|value| value.parse::<NoteActor>().ok()),
        Type::Debt | Type::Note | Type::Trap | Type::Question => None,
    };

    let mut extra = vec![format!("notebook: {id}")];
    let mut put = |label: &str, value: Option<&str>| {
        if let Some(value) = value {
            extra.push(format!("{label}: {value}"));
        }
    };
    put("source", get("source"));
    put("kind", get("kind"));
    if link.is_none() {
        put("file", get("file"));
        put("commit", get("commit"));
    }
    put("actor", get("actor").filter(|_| actor.is_none()));
    put("evidence", get("evidence").filter(|_| evidence.is_none()));
    put("fixed by", get("fixed_by"));
    put("disposition", disposition);
    let body = format!("{text}\n\n{}", extra.join("\n"));
    check_body(&body).map_err(|err| format!("its body is refused: {err}"))?;

    let reason = format!("{} in the notebook as {id}", old.as_str());
    let (status, moved) = target(kind, old, reason, disposition);
    let mut links = vec![NoteLink::Drive {
        drive,
        path: path.to_owned(),
    }];
    links.extend(link);
    Ok(Plan {
        kind,
        notebook_id: id.to_owned(),
        status,
        moved,
        title,
        body,
        links,
        evidence,
        actor,
    })
}

#[cfg(test)]
mod tests;
