//! `search`: the entities whose title, body or name holds a text. It writes nothing.

use anyhow::Result;
use minifactory_model::{
    Decision, Drive, EntityKind, FixSnapshot, MilestoneSnapshot, MissionSnapshot, NumberedId,
    Question, Session,
};
use minifactory_store::Store;
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::output::Output;
use crate::shown::{self, Row, Shown, plural};

/// The kinds a search without `--type` reads, in the order it prints them.
const KINDS: [EntityKind; 6] = [
    EntityKind::Mission,
    EntityKind::Milestone,
    EntityKind::Fix,
    EntityKind::Decision,
    EntityKind::Question,
    EntityKind::Drive,
];

/// An entity that holds the query, with each hit and the field it is in.
struct Found {
    row: Row,
    kind: EntityKind,
    hits: Vec<(&'static str, Hit)>,
}

impl Found {
    fn lines(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.row.line()).chain(
            self.hits
                .iter()
                .map(|(field, hit)| format!("  {field}:{}: {}", hit.line, hit.text)),
        )
    }

    fn json(&self) -> Value {
        json!({
            "id": self.row.id,
            "kind": self.kind.as_str(),
            "title": self.row.title,
            "state": self.row.state,
            "hits": self
                .hits
                .iter()
                .map(|(field, hit)| json!({ "field": field, "line": hit.line, "text": hit.text }))
                .collect::<Vec<_>>(),
        })
    }
}

/// The name the title of a kind goes by: a drive has a name and no body.
const fn title_field(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::Drive => "name",
        EntityKind::Mission
        | EntityKind::Milestone
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Session
        | EntityKind::Question => "title",
    }
}

/// Every entity of one kind that holds the query, in identifier order, and the refs
/// that could not be read: reported as `list` reports them, never a failure.
fn searched<S: Shown>(
    store: &Store,
    query: &str,
    found: &mut Vec<Found>,
    strays: &mut Vec<(String, String)>,
) -> Result<(), Failure> {
    let kind = <S::Id as NumberedId>::KIND;
    let listing = store
        .list::<S::Id>()
        .map_err(|err| Failure::store(format!("cannot list {}", plural(kind)), &err))?;
    strays.extend(listing.strays.iter().map(|stray| {
        (
            stray.reference.clone(),
            shown::stray_reason(stray.reason).to_owned(),
        )
    }));
    for id in listing.ids {
        let snapshot = match store.read::<S>(id) {
            Ok(Some(entry)) => entry.snapshot,
            // Removed since it was listed.
            Ok(None) => continue,
            Err(err) if err.is_about_content() => {
                strays.push((minifactory_store::layout::ref_of(id), err.to_string()));
                continue;
            }
            Err(err) => return Err(shown::unreadable(&id, &err)),
        };
        let mut hits: Vec<(&'static str, Hit)> = self::hits(query, &snapshot.title())
            .into_iter()
            .map(|hit| (title_field(kind), hit))
            .collect();
        if let Some(body) = snapshot.body() {
            hits.extend(self::hits(query, body).into_iter().map(|hit| ("body", hit)));
        }
        if !hits.is_empty() {
            found.push(Found {
                row: Row::of(&snapshot),
                kind,
                hits,
            });
        }
    }
    Ok(())
}

pub fn run(query: &str, kind: Option<EntityKind>) -> Result<Output> {
    let query = checked(query)?;
    let store = crate::init::open()?;
    let kinds = match kind {
        Some(kind) => vec![kind],
        None => KINDS.to_vec(),
    };
    let mut found = Vec::new();
    let mut strays = Vec::new();
    for kind in kinds {
        match kind {
            EntityKind::Mission => {
                searched::<MissionSnapshot>(&store, query, &mut found, &mut strays)?;
            }
            EntityKind::Milestone => {
                searched::<MilestoneSnapshot>(&store, query, &mut found, &mut strays)?;
            }
            EntityKind::Fix => searched::<FixSnapshot>(&store, query, &mut found, &mut strays)?,
            EntityKind::Decision => searched::<Decision>(&store, query, &mut found, &mut strays)?,
            EntityKind::Drive => searched::<Drive>(&store, query, &mut found, &mut strays)?,
            EntityKind::Session => searched::<Session>(&store, query, &mut found, &mut strays)?,
            EntityKind::Question => {
                searched::<Question>(&store, query, &mut found, &mut strays)?;
            }
        }
    }
    let mut text: Vec<String> = found.iter().flat_map(Found::lines).collect();
    if found.is_empty() {
        text.push(format!("no match for \"{query}\""));
    }
    text.extend(
        strays
            .iter()
            .map(|(reference, reason)| format!("stray {reference}: {reason}")),
    );
    Ok(Output::new(
        text,
        json!({
            "query": query,
            "type": kind.map(plural),
            "matches": found.iter().map(Found::json).collect::<Vec<_>>(),
            "strays": strays
                .iter()
                .map(|(reference, reason)| json!({ "reference": reference, "reason": reason }))
                .collect::<Vec<_>>(),
        }),
    ))
}

/// One line of a field that holds the query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// Starting at 1.
    pub line: usize,
    pub text: String,
}

/// The query, or the failure that says why it can never match.
pub fn checked(query: &str) -> Result<&str, Failure> {
    // Matching is per line, so a query that spans lines could never match.
    let reason = if query.is_empty() {
        "the query is empty"
    } else if query.contains(['\n', '\r']) {
        "the query holds a line break"
    } else if query.trim().is_empty() {
        "the query is only whitespace"
    } else {
        return Ok(query);
    };
    Err(Failure::new(
        format!("cannot search for {query:?}"),
        reason,
        Some("give a text of one line, such as minifactory search store".to_owned()),
    ))
}

/// Each line of `text` that holds `query`, ignoring case.
pub fn hits(query: &str, text: &str) -> Vec<Hit> {
    let query = query.to_lowercase();
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.to_lowercase().contains(&query))
        .map(|(index, line)| Hit {
            line: index + 1,
            text: line.to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(line: usize, text: &str) -> Hit {
        Hit {
            line,
            text: text.to_owned(),
        }
    }

    #[test]
    fn ascii_case_is_ignored_on_both_sides() {
        assert_eq!(hits("Store", "the store"), [hit(1, "the store")]);
        assert_eq!(hits("Store", "THE STORE"), [hit(1, "THE STORE")]);
        assert_eq!(hits("STORE", "a Store here"), [hit(1, "a Store here")]);
    }

    #[test]
    fn non_ascii_case_is_ignored() {
        assert_eq!(hits("étape", "UNE ÉTAPE"), [hit(1, "UNE ÉTAPE")]);
        assert_eq!(hits("ÉTAPE", "une étape"), [hit(1, "une étape")]);
    }

    #[test]
    fn a_match_in_the_middle_of_a_line_keeps_the_line_as_written() {
        assert_eq!(
            hits("ref", "  one Ref per entity, kept  "),
            [hit(1, "  one Ref per entity, kept  ")]
        );
    }

    #[test]
    fn two_lines_of_one_body_give_two_hits_in_order() {
        let body = "## Objective\n\nThe store keeps refs.\n\nA STORE is read.\n";
        assert_eq!(
            hits("store", body),
            [hit(3, "The store keeps refs."), hit(5, "A STORE is read.")]
        );
    }

    #[test]
    fn the_first_and_the_last_line_of_a_body() {
        assert_eq!(
            hits("needle", "needle first\nnone\nnone"),
            [hit(1, "needle first")]
        );
        assert_eq!(
            hits("needle", "none\nnone\nlast needle"),
            [hit(3, "last needle")]
        );
        assert_eq!(
            hits("needle", "none\nnone\nlast needle\n"),
            [hit(3, "last needle")]
        );
    }

    #[test]
    fn a_lone_carriage_return_is_a_line_break() {
        assert_eq!(hits("a", "a\rb"), [hit(1, "a")]);
        assert_eq!(hits("b", "a\rb"), [hit(2, "b")]);
        assert!(hits("a", "a\rb").iter().all(|h| !h.text.contains('\r')));
    }

    #[test]
    fn crlf_and_lf_breaks_keep_their_line_numbers() {
        let body = "a\r\nb\nc";
        assert_eq!(hits("a", body), [hit(1, "a")]);
        assert_eq!(hits("b", body), [hit(2, "b")]);
        assert_eq!(hits("c", body), [hit(3, "c")]);
    }

    #[test]
    fn no_match_gives_no_hit() {
        assert!(hits("needle", "a haystack\nof lines\n").is_empty());
        assert!(hits("needle", "").is_empty());
    }

    #[test]
    fn each_refused_query_names_itself_and_its_reason() {
        for (query, reason) in [
            ("", "empty"),
            ("   ", "whitespace"),
            (" \t ", "whitespace"),
            ("a\nb", "line break"),
            ("a\rb", "line break"),
        ] {
            let failure = checked(query).err().map(|failure| failure.to_string());
            let Some(line) = failure else {
                panic!("{query:?} is accepted");
            };
            assert!(line.contains(reason), "{query:?}: {line}");
            // A failure is one line: its runs of whitespace are one space.
            let named = format!("{query:?}")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(line.contains(&named), "{query:?}: {line}");
            assert_eq!(line.lines().count(), 1, "{query:?}: {line}");
        }
        assert_eq!(checked("store").ok(), Some("store"));
        assert_eq!(checked(" a store ").ok(), Some(" a store "));
    }
}
