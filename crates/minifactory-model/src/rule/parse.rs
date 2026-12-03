//! Reading the text of `.minifactory/rules.toml`. The file is read as a generic TOML
//! table and not through derived structs, so every refusal names the rule and the key
//! (a derived reader would name a line).

use std::num::NonZeroU32;
use std::str::FromStr;

use toml::{Table, Value};

use crate::entity::{Difficulty, Lane, ModelName};
use crate::note::{Actor, Effort, Evidence, Level, NoteError, Priority, Severity, check_line};

use super::{
    Action, Grouping, NoteType, Rule, RuleError, RuleName, RuleRef, RuleSet, ScopeKind, Steward,
};

/// The keys of a rule, besides its action tables.
const RULE_KEYS: [&str; 15] = [
    "name",
    "types",
    "status",
    "scope",
    "severity",
    "priority",
    "effort",
    "evidence",
    "actor",
    "level",
    "blocking",
    "files",
    "missions_since",
    "group",
    "at_least",
];

const ACTIONS: [&str; 3] = ["propose", "alert", "inbox"];

/// Reads the whole file before returning anything: the first fault refuses the file, so
/// no rule runs from a file that is refused. A file with no `[[rule]]` holds no rules; its `[steward]` table, if any, is read
/// after the rules.
pub fn parse(text: &str) -> Result<RuleSet, RuleError> {
    let table: Table = text
        .parse()
        .map_err(|error: toml::de::Error| RuleError::NotToml {
            cause: error.message().to_owned(),
        })?;
    if let Some(key) = table
        .keys()
        .find(|key| !matches!(key.as_str(), "rule" | "steward"))
    {
        return Err(RuleError::UnknownKey {
            rule: None,
            key: key.clone(),
        });
    }
    let entries = match table.get("rule") {
        None => &Vec::new(),
        Some(Value::Array(entries)) => entries,
        Some(Value::Table(_)) => {
            return Err(RuleError::NotAList {
                found: "a [rule] table",
            });
        }
        // Every other kind of value gets the same answer: it is no list of tables.
        Some(_) => {
            return Err(RuleError::NotAList {
                found: "a single value",
            });
        }
    };
    let mut rules: Vec<Rule> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let rule = read_rule(index + 1, entry, &rules)?;
        rules.push(rule);
    }
    let steward = table.get("steward").map(read_steward).transpose()?;
    Ok(RuleSet { rules, steward })
}

fn read_steward(value: &Value) -> Result<Steward, RuleError> {
    let refuse = |key: &str, cause: String| RuleError::Steward {
        key: key.to_owned(),
        cause,
    };
    let Value::Table(table) = value else {
        return Err(refuse("steward", "is not a table".to_owned()));
    };
    if let Some(key) = table.keys().find(|key| key.as_str() != "every") {
        return Err(RuleError::UnknownKey {
            rule: None,
            key: format!("steward.{key}"),
        });
    }
    let every = match table.get("every") {
        None => return Err(refuse("steward.every", "is missing".to_owned())),
        Some(value) => positive(value).map_err(|cause| refuse("steward.every", cause))?,
    };
    Ok(Steward { every })
}

fn read_rule(position: usize, entry: &Value, earlier: &[Rule]) -> Result<Rule, RuleError> {
    let Value::Table(table) = entry else {
        return Err(RuleError::Refused {
            rule: RuleRef::Position(position),
            key: "rule".to_owned(),
            cause: "is not a table".to_owned(),
        });
    };
    let name = table
        .get("name")
        .and_then(Value::as_str)
        .and_then(|text| text.parse::<RuleName>().ok())
        .filter(|name| earlier.iter().all(|rule| rule.name != *name));
    let me = match &name {
        Some(name) => RuleRef::Named(name.clone()),
        None => RuleRef::Position(position),
    };
    let refuse = |key: &str, cause: String| RuleError::Refused {
        rule: me.clone(),
        key: key.to_owned(),
        cause,
    };
    let unknown = |key: String| RuleError::UnknownKey {
        rule: Some(me.clone()),
        key,
    };

    if let Some(key) = table
        .keys()
        .find(|key| !RULE_KEYS.contains(&key.as_str()) && !ACTIONS.contains(&key.as_str()))
    {
        return Err(unknown(key.clone()));
    }

    let name = match (table.get("name"), name) {
        (None, _) => return Err(refuse("name", "is missing".to_owned())),
        (Some(_), Some(name)) => name,
        (Some(Value::String(text)), None) => {
            return Err(refuse(
                "name",
                match text.parse::<RuleName>() {
                    Err(error) => format!("is refused: {error}"),
                    Ok(_) => format!("{text:?} is used twice"),
                },
            ));
        }
        (Some(_), None) => return Err(refuse("name", "is not a string".to_owned())),
    };

    let types = required_list(table, "types")
        .map_err(|cause| refuse("types", cause))?
        .into_iter()
        .map(|word| word.parse::<NoteType>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|cause| refuse("types", cause))?;

    let status: Vec<String> = required_list(table, "status")
        .map_err(|cause| refuse("status", cause))?
        .into_iter()
        .map(str::to_owned)
        .collect();
    if let Some(word) = status.iter().find(|word| {
        !types
            .iter()
            .any(|ty| ty.statuses().contains(&word.as_str()))
    }) {
        return Err(refuse(
            "status",
            format!("holds {word:?}, which is no status of the listed types"),
        ));
    }

    let scope = match list(table, "scope").map_err(|cause| refuse("scope", cause))? {
        None => Vec::new(),
        Some(words) => words
            .into_iter()
            .map(|word| word.parse::<ScopeKind>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|cause| refuse("scope", cause))?,
    };

    let priority = property::<Priority>(table, "priority", &types)
        .map_err(|cause| refuse("priority", cause))?;
    let severity = property::<Severity>(table, "severity", &types)
        .map_err(|cause| refuse("severity", cause))?;
    let effort =
        property::<Effort>(table, "effort", &types).map_err(|cause| refuse("effort", cause))?;
    let evidence = property::<Evidence>(table, "evidence", &types)
        .map_err(|cause| refuse("evidence", cause))?;
    let actor =
        property::<Actor>(table, "actor", &types).map_err(|cause| refuse("actor", cause))?;
    let level =
        property::<Level>(table, "level", &types).map_err(|cause| refuse("level", cause))?;

    let blocking = match table.get("blocking") {
        None => None,
        Some(value) => {
            allowed("blocking", &types).map_err(|cause| refuse("blocking", cause))?;
            Some(
                value
                    .as_bool()
                    .ok_or_else(|| refuse("blocking", "is not true or false".to_owned()))?,
            )
        }
    };

    let files = match list(table, "files").map_err(|cause| refuse("files", cause))? {
        None => Vec::new(),
        Some(globs) => {
            if globs.iter().any(|glob| glob.trim().is_empty()) {
                return Err(refuse("files", "holds a blank glob".to_owned()));
            }
            globs.into_iter().map(str::to_owned).collect()
        }
    };

    let missions_since = match table.get("missions_since") {
        None => None,
        Some(value) => Some(positive(value).map_err(|cause| refuse("missions_since", cause))?),
    };

    let group = match table.get("group") {
        None => None,
        Some(Value::String(word)) if word == "file" => Some(Grouping::File),
        Some(_) => return Err(refuse("group", "is not \"file\"".to_owned())),
    };

    let at_least = match table.get("at_least") {
        None => return Err(refuse("at_least", "is missing".to_owned())),
        Some(value) => positive(value).map_err(|cause| refuse("at_least", cause))?,
    };

    let present: Vec<&str> = ACTIONS
        .into_iter()
        .filter(|key| table.contains_key(*key))
        .collect();
    let action = match present.as_slice() {
        [] => {
            return Err(refuse(
                "action",
                "needs one of [rule.propose], [rule.alert] or [rule.inbox]".to_owned(),
            ));
        }
        [only] => read_action(only, table, &types, &refuse, &unknown)?,
        [..] => {
            return Err(refuse(
                "action",
                format!("has {} action tables, and needs exactly one", present.len()),
            ));
        }
    };

    Ok(Rule {
        name,
        types,
        status,
        scope,
        priority,
        severity,
        effort,
        evidence,
        actor,
        level,
        blocking,
        files,
        missions_since,
        group,
        at_least,
        action,
    })
}

fn read_action(
    which: &str,
    table: &Table,
    types: &[NoteType],
    refuse: &dyn Fn(&str, String) -> RuleError,
    unknown: &dyn Fn(String) -> RuleError,
) -> Result<Action, RuleError> {
    let Some(Value::Table(action)) = table.get(which) else {
        return Err(refuse(which, "is not a table".to_owned()));
    };
    let known: &[&str] = match which {
        "propose" => &["title", "lane", "difficulty", "model"],
        "alert" => &["title", "level"],
        _ => &["title"],
    };
    if let Some(key) = action.keys().find(|key| !known.contains(&key.as_str())) {
        return Err(unknown(format!("{which}.{key}")));
    }
    if which == "propose"
        && let Some(ty) = types
            .iter()
            .find(|ty| !matches!(ty, NoteType::Debt | NoteType::Defect))
    {
        // Only debts and defects have `fixed`, where the mission moves its notes once valid.
        return Err(refuse(
            "propose",
            format!("is allowed over debts and defects only, not {ty}"),
        ));
    }
    let field = |key: &str| -> Result<&str, RuleError> {
        let path = format!("{which}.{key}");
        match action.get(key) {
            None => Err(refuse(&path, "is missing".to_owned())),
            Some(Value::String(text)) => Ok(text),
            Some(_) => Err(refuse(&path, "is not a string".to_owned())),
        }
    };
    fn parsed<T: FromStr>(
        refuse: &dyn Fn(&str, String) -> RuleError,
        path: String,
        text: &str,
    ) -> Result<T, RuleError>
    where
        T::Err: std::fmt::Display,
    {
        text.parse::<T>()
            .map_err(|error| refuse(&path, format!("is refused: {error}")))
    }
    let title = field("title")?;
    check_line("title", title)
        .map_err(|error| refuse(&format!("{which}.title"), format!("is refused: {error}")))?;
    let title = title.to_owned();
    Ok(match which {
        "propose" => Action::Propose {
            title,
            lane: parsed::<Lane>(refuse, "propose.lane".to_owned(), field("lane")?)?,
            difficulty: parsed::<Difficulty>(
                refuse,
                "propose.difficulty".to_owned(),
                field("difficulty")?,
            )?,
            model: parsed::<ModelName>(refuse, "propose.model".to_owned(), field("model")?)?,
        },
        "alert" => Action::Alert {
            title,
            level: parsed::<Level>(refuse, "alert.level".to_owned(), field("level")?)?,
        },
        _ => Action::Inbox { title },
    })
}

/// A list of strings that is not empty, or none when the key is absent.
fn list<'a>(table: &'a Table, key: &str) -> Result<Option<Vec<&'a str>>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::Array(items)) => {
            if items.is_empty() {
                return Err("is empty".to_owned());
            }
            items
                .iter()
                .map(|item| {
                    item.as_str()
                        .ok_or_else(|| "holds a value that is not a string".to_owned())
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Some)
        }
        Some(_) => Err("is not a list of strings".to_owned()),
    }
}

fn required_list<'a>(table: &'a Table, key: &str) -> Result<Vec<&'a str>, String> {
    list(table, key)?.ok_or_else(|| "is missing".to_owned())
}

/// Refuses a property that a listed type does not have: a filter on it would silently
/// drop that type's notes.
fn allowed(key: &str, types: &[NoteType]) -> Result<(), String> {
    match types.iter().find(|ty| !ty.properties().contains(&key)) {
        None => Ok(()),
        Some(ty) => Err(format!("is not a property of {ty}")),
    }
}

/// The values of a property list, each read by the property's own parser.
fn property<T: FromStr<Err = NoteError>>(
    table: &Table,
    key: &str,
    types: &[NoteType],
) -> Result<Vec<T>, String> {
    let Some(words) = list(table, key)? else {
        return Ok(Vec::new());
    };
    allowed(key, types)?;
    words
        .into_iter()
        .map(|word| {
            word.parse::<T>()
                .map_err(|error| format!("is refused: {error}"))
        })
        .collect()
}

/// An integer from 1 that fits a `u32`.
fn positive(value: &Value) -> Result<NonZeroU32, String> {
    let Value::Integer(number) = value else {
        return Err("is not an integer".to_owned());
    };
    u32::try_from(*number)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| format!("is {number}, not an integer from 1"))
}
