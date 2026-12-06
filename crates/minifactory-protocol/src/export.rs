//! What an export of a project is made of and how an import takes it back (DEC-0109): every
//! event in `syncId` order, the snapshots they make, the saves of the drives, so that no
//! project is locked into the server that holds it.
//!
//! The files of drives and the logs of sessions travel as they are; only what the database
//! holds is typed here.

use std::collections::BTreeMap;

use minifactory_model::{DriveId, EntityId, Role, Settings};
use serde::{Deserialize, Serialize};

use crate::kinds::Recorded;
use crate::message::Versioned;

/// What an export says about itself. Written first by the importer's server and read
/// back before anything else, so an export of another schema is refused before a write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportManifest {
    /// The version of the project database the export was read from: a server imports
    /// only exports of its own (DEC-0109 keeps no migrations before release 1).
    pub schema: u32,
    /// The project's last `syncId` when the export was read; the import ends there.
    pub last_sync_id: u64,
    /// The last number handed out per kind, by prefix: a number handed out and never
    /// used stays handed out.
    pub counters: BTreeMap<String, u32>,
    /// How many events the export holds.
    pub events: u64,
    /// How many entities the export holds snapshots of.
    pub entities: u64,
    /// How many saves of drives the export holds.
    pub saves: u64,
    /// How many live files the drives hold, across all drives (DEC-0117). An export written
    /// before the files travelled has none of these and reads as drives with no files.
    #[serde(default)]
    pub drive_files: u64,
    /// How many Settings events the export holds. An export written before Settings
    /// travelled has none of these fields and reads as a project with no Settings.
    #[serde(default)]
    pub settings: u64,
    /// The Settings record those events fold to, which the import must reach too.
    #[serde(default)]
    pub settings_record: Settings,
}

/// The manifest and every snapshot, read in one transaction so they agree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportState {
    pub manifest: ExportManifest,
    pub entities: Vec<Versioned>,
}

/// One record of one entity, with everything the server kept of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportedEvent {
    pub sync_id: u64,
    pub id: EntityId,
    pub sequence: u64,
    pub actor: Role,
    /// The id of the token that wrote it.
    pub token: String,
    pub time: u64,
    pub record: Recorded,
}

/// One change of the factory's Settings, with the event kept as the server wrote it so
/// the import folds exactly what the export read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedSetting {
    pub sync_id: u64,
    pub sequence: u64,
    pub event: String,
    pub actor: Role,
    pub token: String,
    pub time: u64,
}

/// A page of events, in the order they were written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportPage {
    pub events: Vec<ExportedEvent>,
    /// Where the next page starts: pass it back as `after`.
    pub next: u64,
    /// Whether this was the last page.
    pub done: bool,
}

/// One save of a drive, with who wrote it; its files travel apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedSave {
    pub drive: DriveId,
    pub save: u64,
    pub files: u64,
    pub bytes: u64,
    pub actor: Role,
    pub token: String,
    pub time: u64,
    pub sync_id: u64,
    #[serde(default)]
    pub message: String,
}

/// One live file of a drive with the version the server holds it at; its content travels
/// apart, in a bundle per drive. The version is the `syncId` of the write that made it, so
/// an import that keeps it lets a session's next change start from the version it had.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedFile {
    pub drive: DriveId,
    pub path: String,
    pub version: u64,
    pub size: u64,
}
