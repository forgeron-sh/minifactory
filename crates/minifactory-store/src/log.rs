//! A session's log in the store (DEC-0039): one commit with no parent, on a ref of its
//! own, whose tree holds the log as one file.

use minifactory_model::{Role, SessionId};

use gix::object::Kind;

use crate::layout;
use crate::write::Move;
use crate::{Head, Store, StoreError};

impl Store {
    /// Keeps `bytes` as the log of session `id`, under the store lock. A log already
    /// kept is refused with a conflict, since a log is never rewritten. `actor` is the
    /// session's role (DEC-0032).
    pub fn write_log(&self, id: SessionId, bytes: &[u8], actor: Role) -> Result<Head, StoreError> {
        let _held = self.lock()?;
        let reference = layout::log_ref(id);
        let file = layout::log_file(id);
        let new = self.write_commit(
            None,
            &format!("{id}: log"),
            &[(file.as_str(), bytes)],
            actor,
        )?;
        self.transact(&[Move {
            reference,
            expected: None,
            new,
        }])?;
        Ok(new)
    }

    /// The log kept for session `id`, `None` when it has no ref here.
    pub fn read_log(&self, id: SessionId) -> Result<Option<Vec<u8>>, StoreError> {
        let reference = layout::log_ref(id);
        let Some(head) = self.head_of(&reference)? else {
            return Ok(None);
        };
        let commit = self
            .repo
            .find_object(head.0)
            .map_err(StoreError::git("cannot read an object"))?;
        if commit.kind != Kind::Commit {
            return Err(StoreError::corrupt(
                &reference,
                format!("{head} is not a commit"),
            ));
        }
        let tree = commit
            .try_into_commit()
            .map_err(|err| StoreError::corrupt(&reference, err.to_string()))?
            .tree()
            .map_err(|err| StoreError::corrupt(&reference, err.to_string()))?;
        let file = layout::log_file(id);
        let entry = tree
            .find_entry(file.as_str())
            .ok_or_else(|| StoreError::corrupt(&reference, format!("holds no {file}")))?;
        let blob = self
            .repo
            .find_object(entry.oid())
            .map_err(|err| StoreError::corrupt(&reference, err.to_string()))?;
        if blob.kind != Kind::Blob {
            return Err(StoreError::corrupt(
                &reference,
                format!("{file} is not a file"),
            ));
        }
        Ok(Some(blob.data.clone()))
    }
}
