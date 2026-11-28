//! Allocation of global identifiers from counter refs (DEC-0009).

use minifactory_model::{NumberedId, Role, next};

use crate::layout;
use crate::write::Move;
use crate::{Head, Store, StoreError};

/// The file of a counter commit: the last identifier handed out, as text.
const LAST_FILE: &str = "last";

impl Store {
    /// The last identifier a counter commit records, and the commit's parents.
    fn counter_at<I: NumberedId>(
        &self,
        reference: &str,
        head: Head,
    ) -> Result<(I, Vec<Head>), StoreError> {
        let commit = self
            .repo
            .find_commit(head.0)
            .map_err(StoreError::git("cannot read a counter"))?;
        let parents = commit.parent_ids().map(|id| Head(id.detach())).collect();
        let tree = commit
            .tree()
            .map_err(StoreError::git("cannot read a tree"))?;
        let entry = tree
            .find_entry(LAST_FILE)
            .ok_or_else(|| StoreError::corrupt(reference, format!("{head} has no {LAST_FILE}")))?;
        let blob = self
            .repo
            .find_object(entry.oid())
            .map_err(StoreError::git("cannot read a blob"))?;
        let last = std::str::from_utf8(&blob.data)
            .ok()
            .and_then(|text| text.trim_end().parse::<I>().ok())
            .ok_or_else(|| {
                StoreError::corrupt(reference, format!("{LAST_FILE} holds no {}", I::KIND))
            })?;
        Ok((last, parents))
    }

    /// The last identifier a counter handed out, read from its head, which must record
    /// more than each of its parents. A counter commit is a fast-forward whatever it
    /// holds, so neither the local ref transaction nor the authority refuses one that
    /// was moved back; this check is what does.
    pub(crate) fn counter_last<I: NumberedId>(
        &self,
        reference: &str,
        head: Head,
    ) -> Result<I, StoreError> {
        let (last, parents) = self.counter_at::<I>(reference, head)?;
        for parent in parents {
            let (before, _) = self.counter_at::<I>(reference, parent)?;
            if last <= before {
                return Err(StoreError::CounterLowered {
                    reference: reference.to_owned(),
                    last: last.to_string(),
                    parent: before.to_string(),
                });
            }
        }
        Ok(last)
    }

    /// Refuses the creation of `id` unless its type's counter has handed it out. Without
    /// this, an entity created under a number never allocated would later be handed
    /// that number by `allocate`, whose creation would then fail.
    pub(crate) fn check_allocated<I: NumberedId>(&self, id: I) -> Result<(), StoreError> {
        let counter = layout::counter_ref(I::KIND);
        let last = self
            .head_of(&counter)?
            .map(|head| self.counter_last::<I>(&counter, head))
            .transpose()?;
        if last.is_some_and(|last| id <= last) {
            Ok(())
        } else {
            Err(StoreError::NotAllocated {
                reference: layout::ref_of(id),
                last: last.map(|last| last.to_string()),
            })
        }
    }

    /// The next identifier of a type. Its counter ref moves by compare-and-swap from the
    /// head read to a commit recording the new number: the writer that wins takes the
    /// number, and one that loses reads the counter again and retries. The counter only
    /// moves forward, so a number is never handed out twice, whatever became of the
    /// entity that held it. A counter whose head records no more than its parent was
    /// moved back by hand and is refused, naming both values.
    ///
    /// `I` is one of the model's five identifier types: `NumberedId` is sealed, since a
    /// caller's type that printed a lower number than the one it was given would move
    /// the counter back.
    ///
    /// ```compile_fail,E0277
    /// use std::fmt;
    /// use std::str::FromStr;
    ///
    /// use minifactory_model::{EntityKind, IdError, MissionId, NumberedId, Role};
    /// use minifactory_store::{Store, StoreError};
    ///
    /// /// Takes any number, and always prints MIS-0001.
    /// #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    /// struct Rewind(u32);
    ///
    /// impl fmt::Display for Rewind {
    ///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         f.write_str("MIS-0001")
    ///     }
    /// }
    ///
    /// impl FromStr for Rewind {
    ///     type Err = IdError;
    ///     fn from_str(input: &str) -> Result<Self, IdError> {
    ///         input.parse::<MissionId>().map(|id| Rewind(id.number()))
    ///     }
    /// }
    ///
    /// impl NumberedId for Rewind {
    ///     const KIND: EntityKind = EntityKind::Mission;
    ///     fn from_number(number: u32) -> Self {
    ///         Rewind(number)
    ///     }
    ///     fn to_number(self) -> u32 {
    ///         self.0
    ///     }
    /// }
    ///
    /// fn rewind(store: &Store) -> Result<Rewind, StoreError> {
    ///     store.allocate::<Rewind>(Role::Coder)
    /// }
    /// ```
    pub fn allocate<I: NumberedId>(&self, actor: Role) -> Result<I, StoreError> {
        let reference = layout::counter_ref(I::KIND);
        // Each lost round means another writer took a number, so the loop ends.
        loop {
            let head = self.head_of(&reference)?;
            let last = head
                .map(|head| self.counter_last::<I>(&reference, head))
                .transpose()?;
            let id = next(last)?;
            let text = format!("{id}\n");
            let new = self.write_commit(
                head,
                &format!("counters/{}: {id}", layout::folder(I::KIND)),
                &[(LAST_FILE, text.as_bytes())],
                actor,
            )?;
            match self.transact(&[Move {
                reference: reference.clone(),
                expected: head,
                new,
            }]) {
                Ok(()) => return Ok(id),
                Err(StoreError::Conflict { .. }) => {}
                Err(other) => return Err(other),
            }
        }
    }
}
