//! A session's log in the store (DEC-0039): one commit with no parent, on a ref of its
//! own, whose tree holds the log as one file.

use std::path::{Path, PathBuf};

use minifactory_model::{Role, Session, SessionEvent, SessionId};

use gix::object::Kind;

use crate::layout;
use crate::write::Move;
use crate::{Head, Record, Store, StoreError};

/// What became of a session's log when its end was recorded with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogKept {
    /// The log is on its ref, moved in the same transaction as the end.
    Kept,
    /// The file is absent or empty: the end is recorded alone, and that is no fault.
    Nothing,
    /// The file exists but could not be read: the end is recorded alone.
    Unreadable { file: PathBuf, cause: String },
}

impl Store {
    /// Records the end `event` of session `id`, which must follow `head`, and keeps the
    /// log in `file` as its log, in one transaction under one hold of the store lock
    /// (DEC-0044).
    pub fn end_session_with_log(
        &self,
        id: SessionId,
        head: Head,
        event: SessionEvent,
        file: &Path,
        actor: Role,
        log_actor: Role,
    ) -> Result<(Head, LogKept), StoreError> {
        if !matches!(event, SessionEvent::Ended { .. }) {
            return Err(StoreError::WrongRecord {
                reference: layout::ref_of(id),
                reason: "only the end of a session is written with its log",
            });
        }
        // One hold of the store lock for the whole call. It is taken before the file is
        // read, so a log read here is the one the transaction keeps.
        let _held = self.lock()?;
        let (log, kept) = match std::fs::read(file) {
            Ok(bytes) if bytes.is_empty() => (None, LogKept::Nothing),
            Ok(bytes) => (Some(bytes), LogKept::Kept),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (None, LogKept::Nothing),
            Err(err) => (
                None,
                LogKept::Unreadable {
                    file: file.to_path_buf(),
                    cause: err.to_string(),
                },
            ),
        };
        let end = self.prepare_append::<Session>(id, Some(head), &Record::Event(event), actor)?;
        let new = end.new;
        let mut moves = vec![end];
        if let Some(bytes) = log {
            let log_file = layout::log_file(id);
            let commit = self.write_commit(
                None,
                &format!("{id}: log"),
                &[(log_file.as_str(), &bytes)],
                log_actor,
            )?;
            moves.push(Move {
                reference: layout::log_ref(id),
                expected: None,
                new: commit,
            });
        }
        // Both refs move or neither does: a reader never sees the end without the log.
        self.transact(&moves)?;
        Ok((new, kept))
    }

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
