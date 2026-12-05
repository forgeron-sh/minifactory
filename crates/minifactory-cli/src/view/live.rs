//! The view of a server project, redrawn when a delta changes what it shows (DEC-0105).

use std::collections::BTreeSet;

use minifactory_cli::client::Changes;
use minifactory_model::{EntityKind, MissionId, Timestamp};
use minifactory_protocol::SyncGroup;

use crate::state::Store;

/// How long the loop of a live view waits for a key before it looks at the cache again.
/// A delta reaches the screen within about this long.
pub const LIVE_SLICE: std::time::Duration = std::time::Duration::from_millis(50);

/// Whether the view is connected to its server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Online,
    /// The cache is shown as the last message left it, at `last_delta`.
    Offline {
        last_delta: Option<Timestamp>,
    },
}

pub fn link_of(store: &Store) -> Link {
    match store.sync() {
        Some(sync) if store.is_live() && !sync.is_connected() => Link::Offline {
            last_delta: sync.last_delta(),
        },
        Some(_) | None => Link::Online,
    }
}

pub fn changes_of(store: &Store) -> Changes {
    store
        .sync()
        .map(|sync| sync.take_changes())
        .unwrap_or_default()
}

pub fn refused_of(store: &Store) -> Vec<String> {
    store
        .sync()
        .map(|sync| sync.take_refused())
        .unwrap_or_default()
}

/// The identifiers of the entities with a write the server has not answered.
pub fn pending_of(store: &Store) -> BTreeSet<String> {
    store
        .sync()
        .and_then(|sync| sync.pending_ids().ok())
        .map(|ids| ids.iter().map(ToString::to_string).collect())
        .unwrap_or_default()
}

/// The groups that keep every mission and its milestones in the cache.
pub fn groups_of(missions: impl IntoIterator<Item = MissionId>) -> Vec<SyncGroup> {
    std::iter::once(SyncGroup::Project)
        .chain(
            missions
                .into_iter()
                .map(|mission| SyncGroup::Mission { mission }),
        )
        .collect()
}

/// Asks for the groups of a mission that appeared since the thread started.
pub fn widen(store: &Store) {
    let Some(sync) = store.sync().filter(|_| store.is_live()) else {
        return;
    };
    let Ok(missions) = store.list::<MissionId>() else {
        return;
    };
    let wanted = groups_of(missions.ids);
    if sync.groups() != wanted {
        // A thread that cannot take the request keeps the groups it has.
        sync.set_groups(wanted).ok();
    }
}

/// Whether the screen shows a change. Every page is drawn from one reading, so what
/// matters is whether an entity of a kind that reading holds changed: the notes, debts,
/// defects, risks and traps of the ledger are not drawn by any page.
pub fn shows(changes: &Changes) -> bool {
    changes.is_all() || changes.ids().any(|id| drawn(id.kind()))
}

const fn drawn(kind: EntityKind) -> bool {
    match kind {
        EntityKind::Mission
        | EntityKind::Milestone
        | EntityKind::Fix
        | EntityKind::Decision
        | EntityKind::Drive
        | EntityKind::Session
        | EntityKind::Question
        | EntityKind::Alert
        | EntityKind::Initiative
        | EntityKind::Delivery
        | EntityKind::StrategicInitiative
        | EntityKind::Product
        | EntityKind::Research
        | EntityKind::Architecture
        | EntityKind::Bench
        | EntityKind::Ticket => true,
        EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap => false,
    }
}
