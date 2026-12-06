//! What the server's inbox says about jobs no pool of this machine can take. The server
//! sees the job and the pools; a runner that claims nothing sees neither, so it says what
//! the server wrote, once.

use std::collections::BTreeSet;

use minifactory_protocol::InboxEntry;

/// The texts of the entries about a job that no registered pool can meet, that `told` does
/// not hold yet. Every other entry is the human's to read, not the runner's to repeat.
pub fn unmeetable(entries: &[InboxEntry], told: &mut BTreeSet<String>) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| entry.key.starts_with("unmeetable:"))
        .filter(|entry| told.insert(entry.key.clone()))
        .map(|entry| entry.text.clone())
        .collect()
}
