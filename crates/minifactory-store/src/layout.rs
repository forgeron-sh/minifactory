//! Ref names of DEC-0009: one ref per entity under its global identifier, and one
//! counter ref per type.

use minifactory_model::{DriveId, EntityId, EntityKind, NumberedId};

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
        EntityKind::Session => "sessions",
        EntityKind::Question => "questions",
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

/// The folder of the drives' content refs, under [`ROOT`]. It is no entity's folder:
/// a content ref holds a folder's files, not events.
pub const CONTENT_FOLDER: &str = "drive-content";

/// The content ref of a drive, such as `refs/minifactory/drive-content/DRV-0001`: a
/// chain of commits whose tree is the drive's folder, one per save.
pub fn content_ref(id: DriveId) -> String {
    format!("{ROOT}{CONTENT_FOLDER}/{id}")
}

/// What a ref the layout produces names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named {
    Entity(EntityId),
    Counter(EntityKind),
    /// The content of a drive.
    Content(DriveId),
}

/// The folder, at the root of a working tree, that holds what Minifactory materializes
/// there: `drives/<DRV-NNNN>/` for each drive. `init` excludes it from the code's history.
pub const LOCAL_DIR: &str = ".minifactory";

/// What `reference` names, if the layout would produce it exactly: an entity's ref in
/// its own type's folder, a counter, or a drive's content. Anything else under [`ROOT`]
/// (a nested name, a non-canonical identifier, an identifier in another type's folder)
/// names nothing.
pub fn named(reference: &str) -> Option<Named> {
    if let Some(rest) = reference.strip_prefix(&format!("{ROOT}{CONTENT_FOLDER}/")) {
        let id = rest.parse::<DriveId>().ok()?;
        return (content_ref(id) == reference).then_some(Named::Content(id));
    }
    EntityKind::ALL.into_iter().find_map(|kind| {
        if reference == counter_ref(kind) {
            return Some(Named::Counter(kind));
        }
        let id = reference
            .strip_prefix(&prefix(kind))?
            .parse::<EntityId>()
            .ok()?;
        (entity_ref(id) == reference).then_some(Named::Entity(id))
    })
}
