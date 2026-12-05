//! The Product (DEC-0069): what the project is now, as entries changed only by the delta of
//! an accepted decision (DEC-0068). One identity, terms (`TRM`) and features (`FEAT`).
//! Applying a delta is pure: the server runs it in the transaction that accepts the
//! decision, and every refusal leaves the Product as it was.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::DecisionId;
use crate::id::{IdError, ProductId};
use crate::knowledge::{Author, Draft, DraftError, End, Entry, check_version};
use crate::progress::{Refusal, Snapshot, SnapshotIssue};

/// The identifier of an entry of the Product. A term and a feature have their own counter;
/// the identity is one per project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum EntryId {
    Identity,
    Term(u32),
    Feature(u32),
}

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EntryId::Identity => f.write_str("IDENTITY"),
            EntryId::Term(number) => write!(f, "TRM-{number:04}"),
            EntryId::Feature(number) => write!(f, "FEAT-{number:04}"),
        }
    }
}

impl From<EntryId> for String {
    fn from(id: EntryId) -> Self {
        id.to_string()
    }
}

impl TryFrom<String> for EntryId {
    type Error = IdError;

    fn try_from(text: String) -> Result<Self, IdError> {
        text.parse()
    }
}

impl FromStr for EntryId {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        let bad = || {
            IdError::new(
                "product entry",
                input,
                "expected IDENTITY, TRM-NNNN or FEAT-NNNN",
            )
        };
        if input == "IDENTITY" {
            return Ok(EntryId::Identity);
        }
        let number = |digits: &str| -> Result<u32, IdError> {
            let parsed: u32 = digits.parse().map_err(|_| bad())?;
            // Canonical only, so printing the value gives the input back.
            if parsed == 0 || format!("{parsed:04}") != digits {
                return Err(bad());
            }
            Ok(parsed)
        };
        if let Some(digits) = input.strip_prefix("TRM-") {
            return number(digits).map(EntryId::Term);
        }
        if let Some(digits) = input.strip_prefix("FEAT-") {
            return number(digits).map(EntryId::Feature);
        }
        Err(bad())
    }
}

/// What the project is: the vision, who it is for, the problem, the principles and the
/// non-goals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub vision: String,
    pub audience: String,
    pub problem: String,
    /// Each as "we prefer the first over the second".
    #[serde(default)]
    pub principles: Vec<String>,
    #[serde(default)]
    pub non_goals: Vec<String>,
}

/// What a word means here, and what it does not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Term {
    pub id: EntryId,
    pub name: String,
    pub meaning: String,
    #[serde(default)]
    pub not_meaning: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureStatus {
    Proposed,
    Building,
    Live,
    Deprecated,
    Removed,
}

impl FeatureStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            FeatureStatus::Proposed => "proposed",
            FeatureStatus::Building => "building",
            FeatureStatus::Live => "live",
            FeatureStatus::Deprecated => "deprecated",
            FeatureStatus::Removed => "removed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feature {
    pub id: EntryId,
    pub name: String,
    pub outcome: String,
    #[serde(default)]
    pub behaviours: Vec<String>,
    #[serde(default)]
    pub out_of_scope: Vec<String>,
    /// The terms it uses.
    #[serde(default)]
    pub terms: Vec<EntryId>,
    /// The decisions that back it.
    #[serde(default)]
    pub decisions: Vec<DecisionId>,
    /// The outcome checks that prove it.
    #[serde(default)]
    pub checks: Vec<String>,
    pub status: FeatureStatus,
}

/// What a draft of the Product says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "entry", rename_all = "snake_case")]
pub enum Content {
    Identity(Identity),
    Term(Term),
    Feature(Feature),
}

impl Content {
    pub const fn id(&self) -> EntryId {
        match self {
            Content::Identity(_) => EntryId::Identity,
            Content::Term(term) => term.id,
            Content::Feature(feature) => feature.id,
        }
    }

    /// Why the content cannot be stored, when it cannot.
    fn invalid(&self) -> Option<&'static str> {
        fn line(text: &str) -> bool {
            !text.trim().is_empty() && !text.chars().any(char::is_control)
        }
        match self {
            Content::Identity(identity) => {
                (!(line(&identity.vision) && line(&identity.audience) && line(&identity.problem)))
                    .then_some("the vision, the audience and the problem are one line each")
            }
            Content::Term(term) => {
                if !matches!(term.id, EntryId::Term(_)) {
                    Some("a term is named TRM-NNNN")
                } else if !line(&term.name) || term.meaning.trim().is_empty() {
                    Some("a term has a name on one line and a meaning")
                } else {
                    None
                }
            }
            Content::Feature(feature) => {
                if !matches!(feature.id, EntryId::Feature(_)) {
                    Some("a feature is named FEAT-NNNN")
                } else if !line(&feature.name) || feature.outcome.trim().is_empty() {
                    Some("a feature has a name on one line and an outcome")
                } else {
                    None
                }
            }
        }
    }
}

/// A draft of the Product, as a decision carries it.
pub type ProductDraft = Draft<EntryId, Content>;

/// The Product of one project. Entries are only ever added, changed or ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub id: ProductId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<Entry<Identity>>,
    #[serde(default)]
    pub terms: Vec<Entry<Term>>,
    #[serde(default)]
    pub features: Vec<Entry<Feature>>,
}

/// An event on the Product: the delta of an accepted decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductEvent {
    Applied {
        decision: DecisionId,
        delta: Vec<ProductDraft>,
    },
}

impl Product {
    pub const fn empty(id: ProductId) -> Self {
        Self {
            id,
            identity: None,
            terms: Vec::new(),
            features: Vec::new(),
        }
    }

    pub fn term(&self, id: EntryId) -> Option<&Entry<Term>> {
        self.terms.iter().find(|entry| entry.content.id == id)
    }

    pub fn feature(&self, id: EntryId) -> Option<&Entry<Feature>> {
        self.features.iter().find(|entry| entry.content.id == id)
    }

    /// The version of the entry `id`, for a draft to be written on, or `None` when there
    /// is no such entry.
    pub fn version_of(&self, id: EntryId) -> Option<u32> {
        match id {
            EntryId::Identity => self.identity.as_ref().map(|entry| entry.version),
            EntryId::Term(_) => self.term(id).map(|entry| entry.version),
            EntryId::Feature(_) => self.feature(id).map(|entry| entry.version),
        }
    }

    /// The Product after `delta`, the drafts of `decision`, or why it cannot be applied.
    /// Drafts apply in order, each on what the ones before it wrote, and any refusal
    /// leaves the Product as it was.
    pub fn applying(
        &self,
        decision: DecisionId,
        delta: &[ProductDraft],
    ) -> Result<Self, DraftError> {
        let by = Author::Decision(decision);
        let mut next = self.clone();
        for draft in delta {
            next.apply_one(draft, by)?;
        }
        Ok(next)
    }

    fn apply_one(&mut self, draft: &ProductDraft, by: Author) -> Result<(), DraftError> {
        match draft {
            Draft::Add { content, citations } => {
                let id = content.id();
                check_content(id, content, citations)?;
                if self.version_of(id).is_some() {
                    return Err(DraftError::Exists {
                        entry: id.to_string(),
                    });
                }
                match content {
                    Content::Identity(identity) => {
                        self.identity =
                            Some(Entry::written(identity.clone(), citations.clone(), by));
                    }
                    Content::Term(term) => {
                        self.terms
                            .push(Entry::written(term.clone(), citations.clone(), by));
                    }
                    Content::Feature(feature) => {
                        // A mission moves a feature on from there (DEC-0069).
                        if feature.status != FeatureStatus::Proposed {
                            return Err(invalid(id, "a feature is added proposed"));
                        }
                        self.features
                            .push(Entry::written(feature.clone(), citations.clone(), by));
                    }
                }
            }
            Draft::Change {
                id,
                based_on,
                content,
                citations,
            } => {
                check_content(*id, content, citations)?;
                if content.id() != *id {
                    return Err(invalid(
                        *id,
                        "the change names another entry than its content",
                    ));
                }
                let name = id.to_string();
                match content {
                    Content::Identity(identity) => {
                        check_version(&name, self.identity.as_ref(), *based_on)?;
                        if let Some(entry) = self.identity.as_mut() {
                            changed(entry, identity.clone(), citations, by);
                        }
                    }
                    Content::Term(term) => {
                        check_version(&name, self.term(*id), *based_on)?;
                        if let Some(entry) = self.terms.iter_mut().find(|e| e.content.id == *id) {
                            changed(entry, term.clone(), citations, by);
                        }
                    }
                    Content::Feature(feature) => {
                        check_version(&name, self.feature(*id), *based_on)?;
                        if let Some(entry) = self.features.iter_mut().find(|e| e.content.id == *id)
                        {
                            // Where a feature is in its life belongs to the missions, not to
                            // a delta: the status stays.
                            let status = entry.content.status;
                            changed(
                                entry,
                                Feature {
                                    status,
                                    ..feature.clone()
                                },
                                citations,
                                by,
                            );
                        }
                    }
                }
            }
            Draft::End { id, based_on } => {
                let name = id.to_string();
                match id {
                    EntryId::Identity => {
                        check_version(&name, self.identity.as_ref(), *based_on)?;
                        if let Some(entry) = self.identity.as_mut() {
                            ended(entry, by);
                        }
                    }
                    EntryId::Term(_) => {
                        check_version(&name, self.term(*id), *based_on)?;
                        if let Some(entry) = self.terms.iter_mut().find(|e| e.content.id == *id) {
                            ended(entry, by);
                        }
                    }
                    EntryId::Feature(_) => {
                        check_version(&name, self.feature(*id), *based_on)?;
                        if let Some(entry) = self.features.iter_mut().find(|e| e.content.id == *id)
                        {
                            ended(entry, by);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn invalid(id: EntryId, reason: &str) -> DraftError {
    DraftError::Invalid {
        entry: id.to_string(),
        reason: reason.to_owned(),
    }
}

fn check_content(
    id: EntryId,
    content: &Content,
    citations: &[crate::knowledge::Citation],
) -> Result<(), DraftError> {
    if let Some(reason) = content.invalid() {
        return Err(invalid(id, reason));
    }
    for citation in citations {
        citation
            .validate()
            .map_err(|err| invalid(id, &err.to_string()))?;
    }
    Ok(())
}

fn changed<C>(
    entry: &mut Entry<C>,
    content: C,
    citations: &[crate::knowledge::Citation],
    by: Author,
) {
    entry.version = entry.version.saturating_add(1);
    entry.content = content;
    entry.citations = citations.to_vec();
    entry.wrote = by;
    entry.confirmed = by;
}

fn ended<C>(entry: &mut Entry<C>, by: Author) {
    entry.version = entry.version.saturating_add(1);
    entry.ended = Some(End { by });
}

/// Why a Product cannot be the fold of its events.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct ProductRefusal(pub DraftError);

impl Snapshot for Product {
    type Event = ProductEvent;

    fn apply(&self, event: &ProductEvent) -> Result<Self, Refusal> {
        match event {
            ProductEvent::Applied { decision, delta } => self
                .applying(*decision, delta)
                .map_err(|err| Refusal::Product(ProductRefusal(err))),
        }
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let twice = |ids: Vec<EntryId>| {
            ids.iter()
                .enumerate()
                .find(|(index, id)| ids.iter().take(*index).any(|earlier| earlier == *id))
                .map(|(_, id)| *id)
        };
        let ids: Vec<EntryId> = self
            .terms
            .iter()
            .map(|e| e.content.id)
            .chain(self.features.iter().map(|e| e.content.id))
            .collect();
        match twice(ids) {
            Some(entry) => Err(SnapshotIssue::EntryTwice { entry }),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
