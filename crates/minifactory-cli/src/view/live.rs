//! The view of a server project, redrawn when a delta changes what it shows (DEC-0105).

use minifactory_cli::client::Changes;
use minifactory_model::EntityKind;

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
        | EntityKind::Ticket => true,
        EntityKind::Debt
        | EntityKind::Defect
        | EntityKind::Risk
        | EntityKind::Note
        | EntityKind::Trap => false,
    }
}
