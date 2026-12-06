//! The records of the store the view lists and opens (DEC-0060): the rows of
//! Deliveries, Drives and Decisions, and the notes and questions a ticket shows, as data. Pure functions of a [`Snapshot`], so
//! they are tested without a terminal.

use crate::state::Store;
use minifactory_model::{
    Decision, DecisionStatus, Delivery, DeliveryStatus, Drive, MissionState, Question, Timestamp,
    product::Product,
};

use super::icons::Icon;
use super::model::{Snapshot, span};
use crate::failure::Failure;
use crate::read::{Listed, listed, missions_of};

/// What the store holds of the five kinds the ledger pages list, as the read layer of
/// `list`, `show` and `notes` reads it, in identifier order.
#[derive(Debug, Clone, Default)]
pub struct Ledger {
    pub deliveries: Vec<Delivery>,
    pub drives: Vec<DriveInfo>,
    pub notes: Vec<NoteInfo>,
    /// The tickets of the six types, in identifier order, for the Tickets pages.
    pub tickets: Vec<minifactory_model::Ticket>,
    pub decisions: Vec<Decision>,
    pub questions: Vec<Question>,
    /// The Product of the project, none until a decision with a delta is accepted.
    pub product: Option<Product>,
}

/// A drive and when it was last saved.
#[derive(Debug, Clone)]
pub struct DriveInfo {
    pub drive: Drive,
    /// None when it was never saved, and for a cleaned drive, whose content is gone.
    pub last_save: Option<Timestamp>,
}

/// A note of one of the six types of DEC-0046, as `minifactory notes` reads it.
#[derive(Debug, Clone)]
pub struct NoteInfo {
    pub id: String,
    pub word: &'static str,
    pub status: &'static str,
    pub title: String,
    pub scope: String,
    pub written_at: Timestamp,
    /// Not closed: its status is open, active, raised or acknowledged.
    pub live: bool,
    /// An alert's level, which its row of the Inbox says.
    pub level: Option<&'static str>,
}

/// A row of Deliveries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryRow {
    pub id: String,
    pub title: String,
    pub status: DeliveryStatus,
    pub glyph: Icon,
    pub done: usize,
    pub total: usize,
    /// Ten cells, filled for the missions done.
    pub bar: String,
}

/// A row of Drives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveRow {
    pub id: String,
    pub name: String,
    pub scope: &'static str,
    /// `active` or `cleaned`.
    pub state: &'static str,
    /// How long ago it was last saved, `never`, or nothing for a cleaned drive.
    pub saved: String,
}

/// A row of Decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRow {
    pub id: String,
    pub status: DecisionStatus,
    pub title: String,
    /// What the decision is about, when it has the template of DEC-0068.
    pub kind: Option<&'static str>,
    pub size: Option<&'static str>,
    /// The delivery or strategic initiative a plan decision authorizes, else empty.
    pub authorizes: String,
}

/// Reads the records of the five kinds, each as the command of its kind reads it. A ref
/// that cannot be read is left to `list` and `notes`, which name it.
pub fn read(store: &Store) -> Result<Ledger, Failure> {
    let Listed {
        snapshots: deliveries,
        ..
    } = listed::<Delivery>(store)?;
    let Listed {
        snapshots: drives, ..
    } = listed::<Drive>(store)?;
    let drives = drives
        .into_iter()
        .map(|drive| {
            // A cleaned drive's content is gone. A history that cannot be read leaves the
            // row without a last save: `list drives` reports the ref.
            let last_save = if drive.cleaned.is_some() {
                None
            } else {
                store
                    .drive_history(drive.id)
                    .ok()
                    .and_then(|saves| saves.last().map(|save| save.at))
            };
            DriveInfo { drive, last_save }
        })
        .collect();
    let notes = crate::notes::typed(store)?
        .iter()
        .map(|entry| NoteInfo {
            id: entry.id.clone(),
            word: entry.word,
            status: entry.status,
            title: entry.title.clone(),
            scope: crate::note::scope_text(entry.scope),
            written_at: entry.written_at,
            live: crate::notes::live(entry.status),
            level: entry.property("level"),
        })
        .collect();
    let Listed {
        snapshots: tickets, ..
    } = listed::<minifactory_model::Ticket>(store)?;
    let Listed {
        snapshots: decisions,
        ..
    } = listed::<Decision>(store)?;
    let Listed {
        snapshots: questions,
        ..
    } = listed::<Question>(store)?;
    let Listed {
        snapshots: products,
        ..
    } = listed::<Product>(store)?;
    Ok(Ledger {
        deliveries,
        drives,
        notes,
        tickets,
        decisions,
        questions,
        // One Product per project.
        product: products.into_iter().next(),
    })
}

/// The ten-cell progress bar: `done` of `total`, filled cells rounded as the prototype's
/// `round()` does, half to the even cell.
pub fn bar(done: usize, total: usize) -> String {
    let scaled = done.saturating_mul(10);
    let (whole, rest) = if total == 0 {
        (0, 0)
    } else {
        (scaled / total, scaled % total)
    };
    let filled = match (rest * 2).cmp(&total) {
        std::cmp::Ordering::Greater => whole + 1,
        std::cmp::Ordering::Equal if whole % 2 == 1 => whole + 1,
        std::cmp::Ordering::Equal | std::cmp::Ordering::Less => whole,
    }
    .min(10);
    format!("{}{}", "▮".repeat(filled), "▯".repeat(10 - filled))
}

/// The glyph of an delivery's status (DEC-0060): `draft` is the prototype's `planned`.
pub const fn delivery_glyph(status: DeliveryStatus) -> Icon {
    match status {
        DeliveryStatus::Draft | DeliveryStatus::Planned => Icon::Ready,
        DeliveryStatus::Active => Icon::Running,
        DeliveryStatus::Review => Icon::Review,
        DeliveryStatus::Done => Icon::Done,
        DeliveryStatus::Abandoned => Icon::Abandoned,
    }
}

/// Every delivery, newest first, with the missions `Done` over all its missions.
pub fn deliveries(snapshot: &Snapshot) -> Vec<DeliveryRow> {
    let mut rows: Vec<DeliveryRow> = snapshot
        .ledger
        .deliveries
        .iter()
        .map(|delivery| {
            let missions = missions_of(snapshot.missions.values(), delivery.id);
            let done = missions
                .iter()
                .filter(|mission| mission.state == MissionState::Done)
                .count();
            DeliveryRow {
                id: delivery.id.to_string(),
                title: delivery.title.clone(),
                status: delivery.status,
                glyph: delivery_glyph(delivery.status),
                done,
                total: missions.len(),
                bar: bar(done, missions.len()),
            }
        })
        .collect();
    rows.reverse();
    rows
}

/// Every drive, newest first.
pub fn drives(snapshot: &Snapshot, now: Timestamp) -> Vec<DriveRow> {
    let at = now.as_unix_seconds();
    let mut rows: Vec<DriveRow> = snapshot
        .ledger
        .drives
        .iter()
        .map(|info| {
            let cleaned = info.drive.cleaned.is_some();
            DriveRow {
                id: info.drive.id.to_string(),
                name: info.drive.name.clone(),
                scope: info.drive.scope.as_str(),
                state: if cleaned { "cleaned" } else { "active" },
                saved: match (cleaned, info.last_save) {
                    (true, _) => String::new(),
                    (false, None) => "never".to_owned(),
                    (false, Some(saved)) => span(at.saturating_sub(saved.as_unix_seconds())),
                },
            }
        })
        .collect();
    rows.reverse();
    rows
}

/// Every decision, by identifier, the highest first.
pub fn decisions(snapshot: &Snapshot) -> Vec<DecisionRow> {
    let mut rows: Vec<DecisionRow> = snapshot
        .ledger
        .decisions
        .iter()
        .map(|decision| DecisionRow {
            id: decision.id.to_string(),
            status: decision.status,
            title: decision.title.clone(),
            kind: decision
                .template
                .as_ref()
                .map(|template| template.kind.as_str()),
            size: decision
                .template
                .as_ref()
                .map(|template| template.size.as_str()),
            authorizes: decision
                .authorizes
                .map_or_else(String::new, |record| record.entity().to_string()),
        })
        .collect();
    rows.reverse();
    rows
}

/// The sections of the Product page, in the order Tab goes through them (DEC-0069). The
/// page opens on the first.
pub const PRODUCT_TABS: [&str; 3] = ["Features", "Glossary", "Identity"];

/// A row of the Product page: an entry of the section shown, or a line of the Identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductRow {
    pub id: String,
    pub title: String,
    /// A feature's status, which its row shows as a pill.
    pub status: Option<&'static str>,
}

/// The entries that are not ended are listed: an end keeps the entry in the store and out
/// of the page.
pub fn product_rows(snapshot: &Snapshot, tab: usize) -> Vec<ProductRow> {
    let Some(product) = &snapshot.ledger.product else {
        return Vec::new();
    };
    match PRODUCT_TABS.get(tab).copied() {
        Some("Features") => product
            .features
            .iter()
            .filter(|entry| entry.is_current())
            .map(|entry| ProductRow {
                id: entry.content.id.to_string(),
                title: entry.content.name.clone(),
                status: Some(entry.content.status.as_str()),
            })
            .collect(),
        Some("Glossary") => product
            .terms
            .iter()
            .filter(|entry| entry.is_current())
            .map(|entry| ProductRow {
                id: entry.content.id.to_string(),
                title: format!("{}: {}", entry.content.name, entry.content.meaning),
                status: None,
            })
            .collect(),
        Some("Identity") => product
            .identity
            .iter()
            .filter(|entry| entry.is_current())
            .flat_map(|entry| {
                let identity = &entry.content;
                let line = |label: &str, text: &str| ProductRow {
                    id: label.to_owned(),
                    title: text.to_owned(),
                    status: None,
                };
                let mut rows = vec![
                    line("Vision", &identity.vision),
                    line("Audience", &identity.audience),
                    line("Problem", &identity.problem),
                ];
                rows.extend(
                    identity
                        .principles
                        .iter()
                        .map(|text| line("Principle", text)),
                );
                rows.extend(identity.non_goals.iter().map(|text| line("Non-goal", text)));
                rows
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// How many current entries a section of the Product holds, for its tab.
pub fn product_count(snapshot: &Snapshot, tab: usize) -> Option<usize> {
    match PRODUCT_TABS.get(tab).copied() {
        Some("Features" | "Glossary") => Some(product_rows(snapshot, tab).len()),
        _ => None,
    }
}
