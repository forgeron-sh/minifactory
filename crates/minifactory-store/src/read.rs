//! Reading an entity's ref: its latest snapshot, its history and its replay.

use std::collections::BTreeMap;

use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    Board, Decision, Drive, EntityId, FixId, FixSnapshot, Initiative, MilestoneSnapshot, MissionId,
    MissionSnapshot, NumberedId, Question, Role, Session, Timestamp,
};
use serde::de::DeserializeOwned;

use crate::layout::{self, Named};
use crate::write::{WRITTEN_BY, role_in_last_paragraph};
use crate::{Head, Store, StoreError};
use minifactory_model::stored::{Record, RecordOf, Stored};

/// File names in the tree of every entity commit.
pub(crate) const EVENT_FILE: &str = "event.json";
pub(crate) const STATE_FILE: &str = "state.json";

/// An entity as read from its ref: the snapshot of its latest commit, validated, and
/// that commit, which a writer gives back to append after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<S> {
    pub head: Head,
    pub snapshot: S,
}

/// The board of one mission and the head of every ref it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardRead {
    board: Board,
    heads: BTreeMap<EntityId, Head>,
}

impl BoardRead {
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// The head an entity of the board was read at; `None` for an entity outside it.
    pub fn head(&self, id: EntityId) -> Option<Head> {
        self.heads.get(&id).copied()
    }

    /// The board after a group was written, with the heads it moved.
    pub(crate) fn after(&self, board: Board, moved: Vec<(EntityId, Head)>) -> Self {
        let mut heads = self.heads.clone();
        heads.extend(moved);
        Self { board, heads }
    }
}

/// Why a ref under a type's folder is not listed as one of its entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrayReason {
    /// The layout would not produce its name.
    Misnamed,
    /// It points at another ref, not at a commit.
    Symbolic,
    /// Its name is good, but its commit holds another entity: what a symbolic ref
    /// becomes once git has sent it to another repository.
    OtherEntity,
    /// Its name is good, but what it points at is no entity's snapshot: not a commit, a
    /// commit without `event.json` or `state.json`, or a state that names no entity.
    Unreadable,
}

/// A ref under `refs/minifactory/` that the store skips, for the caller to report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stray {
    pub reference: String,
    pub reason: StrayReason,
}

/// The entities of one type, and the refs of its folder that name none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing<I> {
    /// In identifier order.
    pub ids: Vec<I>,
    /// In ref name order.
    pub strays: Vec<Stray>,
}

/// A listing equals the entities given when it holds exactly those, and no stray.
impl<I: PartialEq, const N: usize> PartialEq<[I; N]> for Listing<I> {
    fn eq(&self, other: &[I; N]) -> bool {
        self.strays.is_empty() && self.ids == other
    }
}

/// One commit of an entity's ref: its record, and when it was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logged<R> {
    pub head: Head,
    /// The commit time, which the store sets to the time of the write.
    pub at: Timestamp,
    pub record: R,
    /// Who wrote the commit, from the `Written-by:` line of its last paragraph; `None`
    /// when it has none or names no role, as every commit written before DEC-0032 does.
    pub actor: Option<Role>,
}

/// An entity whose latest snapshot is not what its history replays to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch<S> {
    /// The commit whose `state.json` was compared.
    pub head: Head,
    /// What that `state.json` says.
    pub latest: S,
    /// What the creation and every event since make, through the model.
    pub replayed: S,
}

/// What a ref under an entity's name points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holds {
    /// A commit whose snapshot is of the ref's own entity, valid or not.
    Own,
    /// A commit whose snapshot is of another entity.
    Other,
    /// A commit without `event.json` or `state.json`, or whose state names no entity.
    NoSnapshot,
    /// A blob, a tree or a tag.
    NotACommit,
}

/// What one commit of an entity's ref holds.
struct Commit {
    parents: Vec<Head>,
    event: Vec<u8>,
    state: Vec<u8>,
    message: String,
}

/// The entity a `state.json` is the snapshot of, whatever its type. Each type's
/// identifier refuses another type's prefix, so at most one type reads a snapshot.
fn identity(state: &[u8]) -> Option<EntityId> {
    fn read<S: Stored>(state: &[u8], entity: fn(S::Id) -> EntityId) -> Option<EntityId> {
        serde_json::from_slice::<S>(state)
            .ok()
            .map(|snapshot| entity(snapshot.id()))
    }
    read::<MissionSnapshot>(state, EntityId::Mission)
        .or_else(|| read::<MilestoneSnapshot>(state, EntityId::Milestone))
        .or_else(|| read::<FixSnapshot>(state, EntityId::Fix))
        .or_else(|| read::<Decision>(state, EntityId::Decision))
        .or_else(|| read::<Drive>(state, EntityId::Drive))
        .or_else(|| read::<Session>(state, EntityId::Session))
        .or_else(|| read::<Question>(state, EntityId::Question))
        .or_else(|| read::<Debt>(state, EntityId::Debt))
        .or_else(|| read::<Defect>(state, EntityId::Defect))
        .or_else(|| read::<Risk>(state, EntityId::Risk))
        .or_else(|| read::<Note>(state, EntityId::Note))
        .or_else(|| read::<Trap>(state, EntityId::Trap))
        .or_else(|| read::<Alert>(state, EntityId::Alert))
        .or_else(|| read::<Initiative>(state, EntityId::Initiative))
}

fn parse<T: DeserializeOwned>(reference: &str, file: &str, bytes: &[u8]) -> Result<T, StoreError> {
    serde_json::from_slice(bytes)
        .map_err(|err| StoreError::corrupt(reference, format!("{file} does not parse: {err}")))
}

impl Store {
    /// Where a ref points, or `None` when it does not exist.
    pub(crate) fn head_of(&self, reference: &str) -> Result<Option<Head>, StoreError> {
        let Some(found) = self
            .repo
            .try_find_reference(reference)
            .map_err(StoreError::git("cannot read a ref"))?
        else {
            return Ok(None);
        };
        match found.target().try_id() {
            Some(id) => Ok(Some(Head(id.to_owned()))),
            None => Err(StoreError::corrupt(reference, "is a symbolic ref")),
        }
    }

    fn commit(&self, reference: &str, head: Head) -> Result<Commit, StoreError> {
        let object = self
            .repo
            .find_object(head.0)
            .map_err(StoreError::git("cannot read a commit"))?;
        // A ref at a blob, a tree or a tag holds no entity: that is what the ref holds,
        // so a reader reports it rather than failing as if git did (NB-0021).
        if object.kind != gix::object::Kind::Commit {
            return Err(StoreError::corrupt(
                reference,
                format!("{head} is not a commit"),
            ));
        }
        let commit = object
            .try_into_commit()
            .map_err(|err| StoreError::corrupt(reference, err.to_string()))?;
        let parents = commit.parent_ids().map(|id| Head(id.detach())).collect();
        let tree = commit
            .tree()
            .map_err(StoreError::git("cannot read a tree"))?;
        let file = |name: &str| -> Result<Vec<u8>, StoreError> {
            let entry = tree
                .find_entry(name)
                .ok_or_else(|| StoreError::corrupt(reference, format!("{head} has no {name}")))?;
            let blob = self
                .repo
                .find_object(entry.oid())
                .map_err(StoreError::git("cannot read a blob"))?;
            Ok(blob.data.clone())
        };
        Ok(Commit {
            parents,
            event: file(EVENT_FILE)?,
            state: file(STATE_FILE)?,
            message: String::from_utf8_lossy(commit.message_raw_sloppy()).into_owned(),
        })
    }

    /// Refuses a head that is a merge. The store writes linear histories and `history`
    /// refuses a merge, so a writer that extended one would leave a ref nothing could
    /// replay from then on.
    pub(crate) fn check_linear(&self, reference: &str, head: Head) -> Result<(), StoreError> {
        match self.commit(reference, head)?.parents.as_slice() {
            [] | [_] => Ok(()),
            [_, _, ..] => Err(StoreError::corrupt(reference, format!("{head} is a merge"))),
        }
    }

    /// What `head`, under the ref of `id`, holds. A symbolic ref becomes a direct one
    /// once git sends it, under a good name, so its target can be anything: another
    /// entity's commit, whatever its folder, decided by the identity the snapshot names;
    /// a commit that is no entity's snapshot, such as a counter or a commit of code; or
    /// an object that is not a commit at all.
    pub(crate) fn holds(
        &self,
        reference: &str,
        id: EntityId,
        head: Head,
    ) -> Result<Holds, StoreError> {
        let object = self
            .repo
            .find_object(head.0)
            .map_err(StoreError::git("cannot read an object"))?;
        if object.kind != gix::object::Kind::Commit {
            return Ok(Holds::NotACommit);
        }
        let state = match self.commit(reference, head) {
            Ok(commit) => commit.state,
            Err(err) if err.is_about_content() => return Ok(Holds::NoSnapshot),
            Err(err) => return Err(err),
        };
        Ok(match identity(&state) {
            None => Holds::NoSnapshot,
            Some(found) if found == id => Holds::Own,
            Some(_) => Holds::Other,
        })
    }

    /// The snapshot held by `head` in the ref of `id`, checked against the ref's name and
    /// validated: deserialization alone does not check the rules between fields.
    pub(crate) fn snapshot_at<S: Stored>(
        &self,
        reference: &str,
        id: S::Id,
        head: Head,
    ) -> Result<S, StoreError> {
        let commit = self.commit(reference, head)?;
        let snapshot: S = parse(reference, STATE_FILE, &commit.state)?;
        if snapshot.id() != id {
            return Err(StoreError::corrupt(
                reference,
                format!("{head} holds the state of {}", snapshot.id()),
            ));
        }
        snapshot.validate().map_err(|issue| StoreError::Invalid {
            reference: reference.to_owned(),
            issue,
        })?;
        Ok(snapshot)
    }

    /// The head of an entity's ref, or `None` when the entity does not exist.
    pub fn head<I: NumberedId>(&self, id: I) -> Result<Option<Head>, StoreError> {
        self.head_of(&layout::ref_of(id))
    }

    /// An entity from its latest commit, without replaying its history.
    pub fn read<S: Stored>(&self, id: S::Id) -> Result<Option<Entry<S>>, StoreError> {
        let reference = layout::ref_of(id);
        let Some(head) = self.head_of(&reference)? else {
            return Ok(None);
        };
        let snapshot = self.snapshot_at(&reference, id, head)?;
        Ok(Some(Entry { head, snapshot }))
    }

    /// The records of an entity's ref, oldest first; empty when it does not exist.
    pub fn history<S: Stored>(&self, id: S::Id) -> Result<Vec<RecordOf<S>>, StoreError> {
        let reference = layout::ref_of(id);
        let head = self.head_of(&reference)?;
        self.history_from::<S>(&reference, head)
    }

    /// The commits of an entity's ref with their records, oldest first; empty when it
    /// does not exist.
    pub fn log<S: Stored>(&self, id: S::Id) -> Result<Vec<Logged<RecordOf<S>>>, StoreError> {
        let reference = layout::ref_of(id);
        let head = self.head_of(&reference)?;
        self.log_from::<S>(&reference, head)
    }

    /// When the commit `head` was written.
    pub fn written_at(&self, head: Head) -> Result<Timestamp, StoreError> {
        let commit = self
            .repo
            .find_commit(head.0)
            .map_err(StoreError::git("cannot read a commit"))?;
        let time = commit
            .time()
            .map_err(|err| StoreError::corrupt(&head.to_string(), err.to_string()))?;
        u64::try_from(time.seconds)
            .map(Timestamp::from_unix_seconds)
            .map_err(|_| StoreError::corrupt(&head.to_string(), "is dated before 1970"))
    }

    /// The records of the commits that lead to `head`, oldest first.
    fn history_from<S: Stored>(
        &self,
        reference: &str,
        head: Option<Head>,
    ) -> Result<Vec<RecordOf<S>>, StoreError> {
        Ok(self
            .log_from::<S>(reference, head)?
            .into_iter()
            .map(|logged| logged.record)
            .collect())
    }

    /// The commits that lead to `head` with their records, oldest first.
    fn log_from<S: Stored>(
        &self,
        reference: &str,
        head: Option<Head>,
    ) -> Result<Vec<Logged<RecordOf<S>>>, StoreError> {
        let mut logged = Vec::new();
        let mut next = head;
        while let Some(head) = next {
            let commit = self.commit(reference, head)?;
            next = match commit.parents.as_slice() {
                [] => None,
                [parent] => Some(*parent),
                [_, _, ..] => {
                    return Err(StoreError::corrupt(reference, format!("{head} is a merge")));
                }
            };
            logged.push(Logged {
                head,
                at: self.written_at(head)?,
                record: parse(reference, EVENT_FILE, &commit.event)?,
                actor: role_in_last_paragraph(&commit.message, WRITTEN_BY),
            });
        }
        logged.reverse();
        Ok(logged)
    }

    /// The snapshot of an entity rebuilt from its history alone: its creation, then each
    /// event through the model. `None` when it does not exist.
    pub fn replay<S: Stored>(&self, id: S::Id) -> Result<Option<S>, StoreError> {
        let reference = layout::ref_of(id);
        let head = self.head_of(&reference)?;
        self.replay_from::<S>(&reference, id, head)
    }

    /// The snapshot the history leading to `head` makes.
    fn replay_from<S: Stored>(
        &self,
        reference: &str,
        id: S::Id,
        head: Option<Head>,
    ) -> Result<Option<S>, StoreError> {
        let mut records = self.history_from::<S>(reference, head)?.into_iter();
        let snapshot = match records.next() {
            None => return Ok(None),
            Some(Record::Created(definition)) if S::definition_id(&definition) == id => {
                S::create(definition)
            }
            Some(Record::Created(definition)) => {
                return Err(StoreError::corrupt(
                    reference,
                    format!("creates {}", S::definition_id(&definition)),
                ));
            }
            Some(Record::Event(_)) => {
                return Err(StoreError::corrupt(
                    reference,
                    "does not start with a creation",
                ));
            }
        };
        records
            .try_fold(snapshot, |snapshot, record| match record {
                Record::Event(event) => snapshot
                    .apply(&event)
                    .map_err(|refusal| StoreError::corrupt(reference, refusal.to_string())),
                Record::Created(_) => Err(StoreError::corrupt(reference, "is created twice")),
            })
            .map(Some)
    }

    /// Compares an entity's latest snapshot with the replay of its history, both read at
    /// the same head, and returns them when they differ. A reader of the latest commit
    /// alone trusts any `state.json` that validates; this is how a hand-edited one is
    /// found, which DEC-0006 says is detected afterwards rather than prevented.
    pub fn verify<S: Stored + PartialEq>(
        &self,
        id: S::Id,
    ) -> Result<Option<Mismatch<S>>, StoreError> {
        let reference = layout::ref_of(id);
        let head = self
            .head_of(&reference)?
            .ok_or_else(|| StoreError::Missing {
                reference: reference.clone(),
            })?;
        let latest = self.snapshot_at::<S>(&reference, id, head)?;
        let replayed = self
            .replay_from::<S>(&reference, id, Some(head))?
            .ok_or_else(|| StoreError::Missing {
                reference: reference.clone(),
            })?;
        Ok((latest != replayed).then_some(Mismatch {
            head,
            latest,
            replayed,
        }))
    }

    /// The entities of one type, by listing their refs, in identifier order. A ref in the
    /// type's folder whose name the layout would not produce, that is symbolic, that
    /// holds another entity's snapshot, or that holds no entity's snapshot at all, is
    /// skipped and returned among the strays, so one bad ref does not stop every read.
    pub fn list<I: NumberedId>(&self) -> Result<Listing<I>, StoreError> {
        let prefix = layout::prefix(I::KIND);
        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let mut ids = Vec::new();
        let mut strays = Vec::new();
        for found in platform
            .prefixed(prefix.as_str())
            .map_err(StoreError::git("cannot list refs"))?
        {
            let found = found.map_err(|err| StoreError::Corrupt {
                reference: prefix.clone(),
                reason: err.to_string(),
            })?;
            let name = found.name().as_bstr().to_string();
            let id = name
                .strip_prefix(&prefix)
                .and_then(|rest| rest.parse::<I>().ok())
                .filter(|id| layout::ref_of(*id) == name);
            match (id, found.target().try_id()) {
                (Some(id), Some(target)) => {
                    let head = Head(target.to_owned());
                    let holds = match layout::named(&name) {
                        Some(Named::Entity(entity)) => self.holds(&name, entity, head)?,
                        Some(Named::Counter(_) | Named::Content(_)) | None => Holds::Own,
                    };
                    match holds {
                        Holds::Own => ids.push(id),
                        Holds::Other => strays.push(Stray {
                            reference: name,
                            reason: StrayReason::OtherEntity,
                        }),
                        Holds::NoSnapshot | Holds::NotACommit => strays.push(Stray {
                            reference: name,
                            reason: StrayReason::Unreadable,
                        }),
                    }
                }
                (None, _) => strays.push(Stray {
                    reference: name,
                    reason: StrayReason::Misnamed,
                }),
                (Some(_), None) => strays.push(Stray {
                    reference: name,
                    reason: StrayReason::Symbolic,
                }),
            }
        }
        ids.sort();
        strays.sort_by(|a, b| a.reference.cmp(&b.reference));
        Ok(Listing { ids, strays })
    }

    /// Every fix item whose `mission` field names `mission`, in identifier order. The
    /// listing leaves out a fix ref holding another entity's commit: it belongs to no
    /// board, and reading it would stop every board of the repository.
    pub fn fixes_of(&self, mission: MissionId) -> Result<Vec<Entry<FixSnapshot>>, StoreError> {
        let mut fixes = Vec::new();
        for id in self.list::<FixId>()?.ids {
            if let Some(fix) = self.read::<FixSnapshot>(id)?
                && fix.snapshot.item.mission == mission
            {
                fixes.push(fix);
            }
        }
        Ok(fixes)
    }

    /// The fix refs that may hold an item of `mission` but cannot be read: refs under a
    /// fix item's name that the listing skips, whose history does not show them to be
    /// another mission's item. A board leaves them out, so one of them may be an item
    /// it should wait for (NB-0023).
    pub fn unreadable_items(&self, mission: MissionId) -> Result<Vec<String>, StoreError> {
        let mut found = Vec::new();
        for stray in self.list::<FixId>()?.strays {
            // A name the layout would not produce is no fix item's ref.
            let Some(Named::Entity(EntityId::Fix(id))) = layout::named(&stray.reference) else {
                continue;
            };
            match self.mission_in_history(&stray.reference, id)? {
                Some(other) if other != mission => {}
                Some(_) | None => found.push(stray.reference),
            }
        }
        Ok(found)
    }

    /// The mission named by the latest snapshot of fix item `id` found in the history
    /// of `reference`, following every parent; `None` when none can be read, as for a
    /// symbolic ref or a commit that is no fix item's.
    fn mission_in_history(
        &self,
        reference: &str,
        id: FixId,
    ) -> Result<Option<MissionId>, StoreError> {
        let head = match self.head_of(reference) {
            Ok(Some(head)) => head,
            Ok(None) => return Ok(None),
            Err(err) if err.is_about_content() => return Ok(None),
            Err(err) => return Err(err),
        };
        let mut seen = std::collections::BTreeSet::new();
        let mut next = vec![head];
        while let Some(current) = next.pop() {
            if !seen.insert(current) {
                continue;
            }
            let Ok(object) = self.repo.find_object(current.0) else {
                continue;
            };
            let Ok(commit) = object.try_into_commit() else {
                continue;
            };
            let state = commit
                .tree()
                .ok()
                .and_then(|tree| {
                    tree.find_entry(STATE_FILE)
                        .map(|entry| entry.oid().to_owned())
                })
                .and_then(|oid| self.repo.find_object(oid).ok())
                .and_then(|blob| serde_json::from_slice::<FixSnapshot>(&blob.data).ok());
            if let Some(snapshot) = state
                && snapshot.item.id == id
            {
                return Ok(Some(snapshot.item.mission));
            }
            next.extend(commit.parent_ids().map(|parent| Head(parent.detach())));
        }
        Ok(None)
    }

    /// The board of a mission: the mission, the milestones its plan lists, and every fix
    /// item whose `mission` field names it, each from its latest commit. A fix ref that
    /// holds another entity's commit, or no entity's, is not listed, so it is not read. Every snapshot
    /// is validated, then the board as a whole.
    pub fn read_board(&self, mission: MissionId) -> Result<BoardRead, StoreError> {
        let mut heads = BTreeMap::new();
        let mission_ref = layout::ref_of(mission);
        let entry = self
            .read::<MissionSnapshot>(mission)?
            .ok_or(StoreError::Missing {
                reference: mission_ref,
            })?;
        heads.insert(EntityId::Mission(mission), entry.head);

        // A listed milestone without a ref is left out, so the plan check names it.
        let mut milestones = Vec::new();
        for id in &entry.snapshot.mission.milestones {
            if let Some(milestone) = self.read::<MilestoneSnapshot>(*id)? {
                heads.insert(EntityId::Milestone(*id), milestone.head);
                milestones.push(milestone.snapshot);
            }
        }

        let mut fixes = Vec::new();
        for fix in self.fixes_of(mission)? {
            heads.insert(EntityId::Fix(fix.snapshot.item.id), fix.head);
            fixes.push(fix.snapshot);
        }

        // A listed fix item with no ref is missing; one whose ref exists but cannot be
        // read is left to the writes' refusal (NB-0023), so the walk for those runs only
        // when a listed identifier is absent.
        let unreadable = if entry
            .snapshot
            .round_fixes
            .iter()
            .any(|id| !fixes.iter().any(|f| f.item.id == *id))
        {
            self.unreadable_items(mission)?
                .iter()
                .filter_map(|reference| match layout::named(reference) {
                    Some(Named::Entity(EntityId::Fix(id))) => Some(id),
                    Some(_) | None => None,
                })
                .collect()
        } else {
            Vec::new()
        };
        let board = Board::from_read(entry.snapshot, milestones, fixes, &unreadable)?;
        Ok(BoardRead { board, heads })
    }
}
