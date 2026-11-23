//! Ref names of DEC-0009: one ref per entity under its global identifier, and one
//! counter ref per type.

use minifactory_model::{EntityId, EntityKind, NumberedId};

/// Every ref the store reads or writes is under this prefix.
pub const ROOT: &str = "refs/minifactory/";

/// The folder of a type, under [`ROOT`]. Its counter carries the same name, so the
/// counter of `milestones/` is `counters/milestones`.
pub const fn folder(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::Mission => "missions",
        EntityKind::Milestone => "milestones",
        EntityKind::Fix => "fixes",
        EntityKind::Decision => "decisions",
        EntityKind::Drive => "drives",
    }
}

/// `refs/minifactory/<folder>/`, the prefix under which a type's entities are listed.
pub fn prefix(kind: EntityKind) -> String {
    format!("{ROOT}{}/", folder(kind))
}

/// The ref of one entity, such as `refs/minifactory/milestones/MIL-0001`.
pub fn ref_of<I: NumberedId>(id: I) -> String {
    format!("{}{id}", prefix(I::KIND))
}

/// The ref of any entity.
pub fn entity_ref(id: EntityId) -> String {
    format!("{}{id}", prefix(id.kind()))
}

/// The counter ref of a type, such as `refs/minifactory/counters/milestones`.
pub fn counter_ref(kind: EntityKind) -> String {
    format!("{ROOT}counters/{}", folder(kind))
}
