//! Writing. Every ref the store moves or deletes goes through one ref
//! transaction that checks each ref still points at the head its writer read.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gix::bstr::BString;
use gix::refs::transaction::{Change, LogChange, PreviousValue, RefEdit, RefLog};
use gix::refs::{FullName, Target};
use minifactory_model::Role;
use serde::Serialize;
use serde_json::Value;

use crate::layout;
use crate::read::{EVENT_FILE, STATE_FILE};
use crate::{Head, Store, StoreError};
use minifactory_model::stored::{Record, RecordOf, Stored};

/// One ref to move from the head its writer read (`None`: it must not exist yet) to a
/// new commit.
pub(crate) struct Move {
    pub(crate) reference: String,
    pub(crate) expected: Option<Head>,
    pub(crate) new: Head,
}

/// One edit of the transaction: a ref moved to `new`, or deleted when `new` is `None`.
struct Step<'a> {
    reference: &'a str,
    expected: Option<Head>,
    new: Option<Head>,
}

/// The identity of the store's commits. Who acted is not in it but in the message
/// (DEC-0032), so every commit has the same author.
fn signature() -> gix::actor::Signature {
    gix::actor::Signature {
        name: "minifactory".into(),
        email: "minifactory@localhost".into(),
        time: gix::date::Time::now_utc(),
    }
}

/// The role named by the first line of the last paragraph of a commit message that starts
/// with `key`, `None` when there is none or its rest is no role. The last paragraph is
/// the text after the last blank line, trailing whitespace trimmed: earlier paragraphs
/// are a caller's own text, which must not forge who acted. Both readers of an actor
/// line, `Saved-by:` and `Written-by:`, apply this rule.
pub(crate) fn role_in_last_paragraph(raw: &str, key: &str) -> Option<Role> {
    let last = raw.trim_end().rsplit("\n\n").next()?;
    last.lines()
        .find_map(|line| line.strip_prefix(key))
        .and_then(|role| role.parse().ok())
}

/// The trailer of an entity commit that names the role that wrote it.
pub(crate) const WRITTEN_BY: &str = "Written-by: ";

/// A value no other write produces. Git commit times are in seconds, so two writers of
/// the same content in the same second would write the same commit, and a ref that must
/// not exist yet would accept the second writer's commit as already written: both would
/// win. A nonce in every commit keeps each writer's commit its own, in this process
/// (the counter), across processes (the randomly seeded hasher) and across machines.
fn nonce() -> String {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(WRITES.fetch_add(1, Ordering::Relaxed));
    hasher.write_u128(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos()),
    );
    hasher.write_u32(std::process::id());
    format!("{:016x}", hasher.finish())
}

/// Pretty JSON with a final newline, since agents read these files with `cat`.
fn json(reference: &str, value: &impl Serialize) -> Result<Vec<u8>, StoreError> {
    let mut bytes = serde_json::to_vec_pretty(value)
        .map_err(|err| StoreError::corrupt(reference, format!("cannot write JSON: {err}")))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// The name of an externally tagged variant, for a commit's subject line.
fn variant(value: &Value) -> &str {
    match value {
        Value::Object(map) => map.keys().next().map_or("event", String::as_str),
        Value::String(name) => name,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) => "event",
    }
}

impl Store {
    /// Writes a commit whose tree holds `files`, sorted by name as git requires.
    pub(crate) fn write_commit(
        &self,
        parent: Option<Head>,
        message: &str,
        files: &[(&str, &[u8])],
        actor: Role,
    ) -> Result<Head, StoreError> {
        let tree = self.write_flat_tree(files)?;
        let written_by = format!("{WRITTEN_BY}{actor}");
        self.write_commit_of(parent, message, Some(&written_by), tree)
    }

    /// Writes a tree of the blobs `files`, by name.
    fn write_flat_tree(&self, files: &[(&str, &[u8])]) -> Result<gix::ObjectId, StoreError> {
        let mut entries = Vec::new();
        for (name, bytes) in files {
            let oid = self
                .repo
                .write_blob(bytes)
                .map_err(StoreError::git("cannot write a blob"))?
                .detach();
            entries.push(gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: (*name).into(),
                oid,
            });
        }
        entries.sort();
        Ok(self
            .repo
            .write_object(&gix::objs::Tree { entries })
            .map_err(StoreError::git("cannot write a tree"))?
            .detach())
    }

    /// Writes a commit of `tree` after `parent`, by the store, with a nonce. The `trailer`
    /// line goes in the last paragraph, next to the nonce, which no message can reach:
    /// the message is the caller's, and ends before the blank line that opens it.
    pub(crate) fn write_commit_of(
        &self,
        parent: Option<Head>,
        message: &str,
        trailer: Option<&str>,
        tree: gix::ObjectId,
    ) -> Result<Head, StoreError> {
        let trailer = trailer.map_or_else(String::new, |line| format!("{line}\n"));
        let signature = signature();
        let commit = gix::objs::Commit {
            tree,
            parents: parent.map(|head| head.0).into_iter().collect(),
            author: signature.clone(),
            committer: signature,
            encoding: None,
            message: BString::from(format!("{message}\n\n{trailer}Nonce: {}\n", nonce())),
            extra_headers: Vec::new(),
        };
        let id = self
            .repo
            .write_object(&commit)
            .map_err(StoreError::git("cannot write a commit"))?;
        Ok(Head(id.detach()))
    }

    /// Writes the commit of one record of an entity, after `parent`.
    pub(crate) fn write_record<S: Stored>(
        &self,
        id: S::Id,
        parent: Option<Head>,
        record: &RecordOf<S>,
        snapshot: &S,
        actor: Role,
    ) -> Result<Head, StoreError> {
        let reference = layout::ref_of(id);
        let subject = match record {
            Record::Created(_) => "created".to_owned(),
            Record::Event(event) => serde_json::to_value(event)
                .map(|value| variant(&value).replace('_', " "))
                .map_err(|err| StoreError::corrupt(&reference, err.to_string()))?,
        };
        let event = json(&reference, record)?;
        let state = json(&reference, snapshot)?;
        self.write_commit(
            parent,
            &format!("{id}: {subject}"),
            &[(EVENT_FILE, &event), (STATE_FILE, &state)],
            actor,
        )
    }

    /// Moves every ref of `moves` or none. A ref that no longer points at the head its
    /// writer read makes the whole transaction fail with a conflict carrying the head
    /// found, and nothing moves. A writer waits [`Store::lock_wait`] for another writer's lock
    /// on a ref; a lock still there after that is reported with its file, since a
    /// writer that crashed between preparing and committing leaves it behind.
    pub(crate) fn transact(&self, moves: &[Move]) -> Result<(), StoreError> {
        let steps: Vec<Step> = moves
            .iter()
            .map(|step| Step {
                reference: &step.reference,
                expected: step.expected,
                new: Some(step.new),
            })
            .collect();
        self.apply_steps(&steps)
    }

    /// Deletes every ref of `deletions`, each only if it still points at the head given,
    /// or none, with the same checks and errors as [`Store::transact`].
    pub(crate) fn delete_refs(&self, deletions: &[(String, Head)]) -> Result<(), StoreError> {
        let steps: Vec<Step> = deletions
            .iter()
            .map(|(reference, expected)| Step {
                reference,
                expected: Some(*expected),
                new: None,
            })
            .collect();
        self.apply_steps(&steps)
    }

    /// The one ref transaction of the store: moves and deletions alike go through it.
    fn apply_steps(&self, steps: &[Step<'_>]) -> Result<(), StoreError> {
        let mut edits = Vec::new();
        for step in steps {
            let name = FullName::try_from(step.reference)
                .map_err(|err| StoreError::corrupt(step.reference, err.to_string()))?;
            let expected = match step.expected {
                None => PreviousValue::MustNotExist,
                Some(head) => PreviousValue::MustExistAndMatch(Target::Object(head.0)),
            };
            let change = match step.new {
                Some(new) => Change::Update {
                    log: LogChange {
                        mode: RefLog::AndReference,
                        force_create_reflog: false,
                        message: "minifactory".into(),
                    },
                    expected,
                    new: Target::Object(new.0),
                },
                None => Change::Delete {
                    expected,
                    log: RefLog::AndReference,
                },
            };
            edits.push(RefEdit {
                change,
                name,
                deref: false,
            });
        }
        let wait = gix::lock::acquire::Fail::AfterDurationWithBackoff(self.lock_wait);
        let committer = signature();
        let mut time = gix::date::parse::TimeBuf::default();
        let written = self
            .repo
            .refs
            .transaction()
            .prepare(edits, wait, wait)
            .and_then(|prepared| prepared.commit(Some(committer.to_ref(&mut time))));
        match written {
            Ok(_) => Ok(()),
            Err(source) => {
                // The transaction has released its locks: what each ref holds now says
                // whether a writer got there first.
                for step in steps {
                    let actual = self.head_of(step.reference)?;
                    if actual != step.expected {
                        return Err(StoreError::Conflict {
                            reference: step.reference.to_owned(),
                            expected: step.expected,
                            actual,
                        });
                    }
                }
                let held = steps
                    .iter()
                    .map(|step| self.lock_file(step.reference))
                    .chain([self.lock_file("packed-refs")])
                    .find(|file| file.exists());
                Err(match held {
                    Some(file) => StoreError::Locked { file },
                    None => StoreError::Git {
                        context: "cannot move refs",
                        source,
                    },
                })
            }
        }
    }

    /// Writes one record on an entity's ref: its creation when `head` is `None`, or an
    /// event after `head`, the commit the caller read. The model applies the event first
    /// and its refusal is returned with nothing written. A record of a mission's flow
    /// (any event of a mission, milestone or fix item, and a fix item's creation) is
    /// then refused with nothing written: it goes through [`Store::write_group`]. A
    /// creation of an identifier its counter never handed out is refused too. The ref
    /// moves only if it still points at `head`; otherwise the error is a conflict
    /// carrying the head found.
    pub fn append<S: Stored>(
        &self,
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<Head, StoreError> {
        if let Some(reason) = S::refused_by_append(record) {
            return Err(StoreError::WrongRecord {
                reference: layout::ref_of(id),
                reason,
            });
        }
        self.append_unchecked::<S>(id, head, record, actor)
    }

    /// [`Store::append`] without the refusal of [`Stored::refused_by_append`], for the
    /// commands of the store that write what `append` refuses.
    pub(crate) fn append_unchecked<S: Stored>(
        &self,
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<Head, StoreError> {
        let step = self.prepare_append::<S>(id, head, record, actor)?;
        self.transact(std::slice::from_ref(&step))?;
        Ok(step.new)
    }

    /// Everything of [`Store::append_unchecked`] but the move of the ref: the checks, and
    /// the commit written, as the move that would publish it. A caller that writes
    /// several refs at once moves them in one transaction.
    pub(crate) fn prepare_append<S: Stored>(
        &self,
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<Move, StoreError> {
        let reference = layout::ref_of(id);
        let wrong = |reason| StoreError::WrongRecord {
            reference: reference.clone(),
            reason,
        };
        // Here and not in `append`, so that the commands which write a record themselves
        // cannot skip it.
        if let Some(reason) = S::refused_for(record, actor) {
            return Err(wrong(reason));
        }
        let snapshot = match (head, record) {
            (None, Record::Created(definition)) => {
                if S::definition_id(definition) != id {
                    return Err(wrong("the creation names another entity"));
                }
                S::create(definition.clone())
            }
            (Some(head), Record::Event(event)) => {
                self.check_linear(&reference, head)?;
                self.snapshot_at::<S>(&reference, id, head)?.apply(event)?
            }
            (None, Record::Event(_)) => return Err(wrong("an event needs the head it follows")),
            (Some(_), Record::Created(_)) => return Err(wrong("a creation follows no head")),
        };
        snapshot.validate().map_err(|issue| StoreError::Invalid {
            reference: reference.clone(),
            issue,
        })?;
        // After the model, so a record the model refuses gets the model's refusal
        // whatever path it would take.
        if !S::written_alone(record) {
            return Err(StoreError::NeedsGroup { reference });
        }
        if let Record::Created(_) = record {
            self.check_allocated(id)?;
        }
        let new = self.write_record(id, head, record, &snapshot, actor)?;
        Ok(Move {
            reference,
            expected: head,
            new,
        })
    }
}
