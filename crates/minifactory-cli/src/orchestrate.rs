//! The order of the queue the view shows: which validated missions wait, and in what
//! order (DEC-0021, DEC-0025, DEC-0040). The loop that carried them is retired by DEC-0110.

use crate::state::Store;
use anyhow::Result;
use minifactory_model::{
    MissionEvent, MissionId, MissionSnapshot, MissionState, Question, QuestionId,
};
use minifactory_store::Record;

use crate::failure::Failure;
use queue::Candidate;

/// The missions of the store as the queue sees them.
fn candidates_of(store: &Store) -> Result<Vec<Candidate>> {
    let what = "cannot orchestrate: cannot read the missions";
    let listing = store
        .list::<MissionId>()
        .map_err(|err| Failure::store(what, &err))?;
    let mut candidates = Vec::new();
    for id in listing.ids {
        let Some(entry) = store
            .read::<MissionSnapshot>(id)
            .map_err(|err| Failure::store(what, &err))?
        else {
            continue;
        };
        // The event log holds when the human validated it, as `minifactory log` shows.
        let validated = store
            .log::<MissionSnapshot>(id)
            .map_err(|err| Failure::store(what, &err))?
            .into_iter()
            .find_map(|logged| {
                matches!(logged.record, Record::Event(MissionEvent::Validated { .. }))
                    .then_some(logged.at)
            });
        // Only a done mission is tested: a running mission's fresh branch has no commit
        // of its own either, and must stay queued.
        let merged = entry.snapshot.state == MissionState::Done
            && store
                .branch_merged(id)
                .map_err(|err| Failure::store(what, &err))?;
        candidates.push(Candidate {
            snapshot: entry.snapshot,
            validated,
            merged,
        });
    }
    Ok(candidates)
}

/// The missions to carry, in order, as the store holds them now.
pub(crate) fn queue_of(store: &Store, questions: &[Question]) -> Result<Vec<MissionId>> {
    Ok(queue::build(&candidates_of(store)?, questions))
}

/// Every question of the store. A store that cannot list them gives none, and a question
/// that cannot be read is left to `list questions`, which reports it: callers have a
/// fallback for a question they do not find.
pub(crate) fn questions_of(store: &Store) -> Vec<Question> {
    let mut questions = Vec::new();
    if let Ok(listing) = store.list::<QuestionId>() {
        for question in listing.ids {
            if let Ok(Some(entry)) = store.read::<Question>(question) {
                questions.push(entry.snapshot);
            }
        }
    }
    questions
}

pub mod queue;
