//! A session's log in the store (DEC-0039): one commit with no parent, on a ref of its
//! own, whose tree holds the log as one file.

use minifactory_model::{Role, SessionId};

use crate::{Head, Store, StoreError};

impl Store {
    /// Keeps `bytes` as the log of session `id`, under the store lock. A log already
    /// kept is refused, since a log is never rewritten.
    pub fn write_log(&self, id: SessionId, bytes: &[u8], actor: Role) -> Result<Head, StoreError> {
        let _ = (id, bytes, actor);
        Err(StoreError::corrupt("log", "not written yet"))
    }

    /// The log kept for session `id`, `None` when it has no ref here.
    pub fn read_log(&self, id: SessionId) -> Result<Option<Vec<u8>>, StoreError> {
        let _ = id;
        Ok(None)
    }
}
