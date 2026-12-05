//! `search`: the entities whose title, body or name holds a text. It writes nothing.

use crate::state::Store;
use anyhow::Result;
use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    Decision, Drive, EntityKind, FixSnapshot, Initiative, MilestoneSnapshot, MissionSnapshot,
    NumberedId, Question, Session,
};
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::output::Output;
use crate::read;
use crate::shown::{Row, Shown, plural};

/// The kinds a search without `--type` reads, in the order it prints them.
const KINDS: [EntityKind; 7] = [
    EntityKind::Mission,
    EntityKind::Milestone,
    EntityKind::Fix,
    EntityKind::Decision,
    EntityKind::Question,
    EntityKind::Drive,
    EntityKind::Initiative,
];

/// An entity that holds the query, with each hit and the field it is in.
struct Found {
    row: Row,
    kind: EntityKind,
    hits: Vec<(&'static str, Hit)>,
}

impl Found {
    /// The row as `list` prints it, then one `hit` line for each line that holds the query.
    fn plain_lines(&self) -> Vec<String> {
        let mut lines = vec![self.row.plain_line()];
        lines.extend(
            self.hits.iter().map(|(field, hit)| {
                format!("hit {} {field} {} {}", self.row.id, hit.line, hit.text)
            }),
        );
        lines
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
        | EntityKind::Question
        | EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap
        | EntityKind::Alert
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Ticket
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Bench
        | EntityKind::Architecture => "title",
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
    let read::Listed {
        snapshots,
        strays: more,
    } = read::listed::<S>(store)?;
    strays.extend(more);
    for snapshot in snapshots {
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
            EntityKind::Initiative => {
                searched::<Initiative>(&store, query, &mut found, &mut strays)?;
            }
            EntityKind::Delivery => {
                searched::<minifactory_model::Delivery>(&store, query, &mut found, &mut strays)?;
            }
            EntityKind::Ticket => {
                searched::<minifactory_model::Ticket>(&store, query, &mut found, &mut strays)?;
            }
            EntityKind::Research => {
                searched::<minifactory_model::research::Research>(
                    &store,
                    query,
                    &mut found,
                    &mut strays,
                )?;
            }
            EntityKind::Bench => {
                searched::<minifactory_model::bench::Bench>(
                    &store,
                    query,
                    &mut found,
                    &mut strays,
                )?;
            }
            EntityKind::Product => {
                searched::<minifactory_model::product::Product>(
                    &store,
                    query,
                    &mut found,
                    &mut strays,
                )?;
            }
            EntityKind::Architecture => {
                searched::<minifactory_model::architecture::Architecture>(
                    &store,
                    query,
                    &mut found,
                    &mut strays,
                )?;
            }
            EntityKind::StrategicInitiative => {
                searched::<minifactory_model::StrategicInitiative>(
                    &store,
                    query,
                    &mut found,
                    &mut strays,
                )?;
            }
            EntityKind::Session => searched::<Session>(&store, query, &mut found, &mut strays)?,
            EntityKind::Question => {
                searched::<Question>(&store, query, &mut found, &mut strays)?;
            }
            EntityKind::Debt => {
                return Err(read::listed_by_notes(
                    EntityKind::Debt,
                    "cannot search debts".to_owned(),
                )
                .into());
            }
            EntityKind::Defect => {
                return Err(read::listed_by_notes(
                    EntityKind::Defect,
                    "cannot search defects".to_owned(),
                )
                .into());
            }
            EntityKind::Risk => {
                return Err(read::listed_by_notes(
                    EntityKind::Risk,
                    "cannot search risks".to_owned(),
                )
                .into());
            }
            EntityKind::Note => {
                return Err(read::listed_by_notes(
                    EntityKind::Note,
                    "cannot search notes".to_owned(),
                )
                .into());
            }
            EntityKind::Trap => {
                return Err(read::listed_by_notes(
                    EntityKind::Trap,
                    "cannot search traps".to_owned(),
                )
                .into());
            }
            EntityKind::Alert => {
                return Err(read::listed_by_notes(
                    EntityKind::Alert,
                    "cannot search alerts".to_owned(),
                )
                .into());
            }
        }
    }
    // The notes are searched with the other entities when no type is given: the parser
    // takes none of them as a type, `notes` reads them by type.
    if kind.is_none() {
        searched::<Debt>(&store, query, &mut found, &mut strays)?;
        searched::<Defect>(&store, query, &mut found, &mut strays)?;
        searched::<Risk>(&store, query, &mut found, &mut strays)?;
        searched::<Note>(&store, query, &mut found, &mut strays)?;
        searched::<Trap>(&store, query, &mut found, &mut strays)?;
        searched::<Alert>(&store, query, &mut found, &mut strays)?;
    }
    let mut text: Vec<String> = Vec::new();
    for hit in &found {
        text.extend(hit.plain_lines());
    }
    let rows: Vec<Row> = found.iter().map(|hit| hit.row.clone()).collect();
    let mut styled = crate::shown::human_lines(&rows).into_iter();
    let mut human: Vec<String> = Vec::new();
    for hit in &found {
        human.extend(styled.next());
        human.extend(
            hit.hits
                .iter()
                .map(|(field, at)| crate::ui::note(&format!("{field}:{}  {}", at.line, at.text))),
        );
    }
    if found.is_empty() {
        text.push(format!("matches 0 {query}"));
        human.push(crate::ui::note(&format!("no match for \"{query}\"")));
    }
    for (reference, reason) in &strays {
        text.push(format!("stray {reference} {reason}"));
        human.push(crate::ui::warn(&format!("stray {reference}  {reason}")));
    }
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
    )
    .with_human(human))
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
    // A lone `\r` is a line break too, as in `checked`.
    text.split("\r\n")
        .flat_map(|part| part.split(['\n', '\r']))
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
