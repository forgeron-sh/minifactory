//! What every kind of knowledge entry shares (DEC-0089): citations of the code it speaks
//! of, provenance, an end instead of deletion, a version, and the delta that adds, changes
//! or ends entries. The Product (DEC-0069) is the first user; the Architecture and Research
//! add their own entry kinds to this format and not a second one.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{DecisionId, MissionId};

/// How many times an entry was written. An entry is added at 1.
pub type Version = u32;

/// Who wrote an entry, confirmed it or ended it. Nothing else writes knowledge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "by", content = "id", rename_all = "snake_case")]
pub enum Author {
    Decision(DecisionId),
    Mission(MissionId),
}

impl fmt::Display for Author {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Author::Decision(id) => id.fmt(f),
            Author::Mission(id) => id.fmt(f),
        }
    }
}

/// An entry that is replaced or no longer true is ended, never deleted, so that "what was
/// true at v0.4" still has an answer (DEC-0089).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    pub by: Author,
}

/// The evidence an entry rests on. A range carries a short hash of its lines, so a check
/// can tell that the cited text changed since the entry was confirmed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cites", rename_all = "snake_case")]
pub enum Citation {
    Path {
        path: String,
    },
    Symbol {
        path: String,
        symbol: String,
    },
    Range {
        path: String,
        start: u32,
        end: u32,
        hash: String,
    },
}

/// Why a citation is not one an entry may carry.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CitationError {
    #[error("a citation names an empty path or symbol, or one with a control character")]
    Text,
    #[error("a cited range runs from line {start} to line {end}, which is not a range")]
    Range { start: u32, end: u32 },
    #[error("a cited range carries {hash:?}, which is not a lowercase hexadecimal hash")]
    Hash { hash: String },
}

fn plain(text: &str) -> bool {
    !text.trim().is_empty() && !text.chars().any(char::is_control)
}

impl Citation {
    /// A range of `lines` of `path`, with the hash of their text.
    pub fn range(path: impl Into<String>, start: u32, end: u32, text: &str) -> Self {
        Citation::Range {
            path: path.into(),
            start,
            end,
            hash: content_hash(text),
        }
    }

    pub fn validate(&self) -> Result<(), CitationError> {
        match self {
            Citation::Path { path } => {
                if plain(path) {
                    Ok(())
                } else {
                    Err(CitationError::Text)
                }
            }
            Citation::Symbol { path, symbol } => {
                if plain(path) && plain(symbol) {
                    Ok(())
                } else {
                    Err(CitationError::Text)
                }
            }
            Citation::Range {
                path,
                start,
                end,
                hash,
            } => {
                if !plain(path) {
                    return Err(CitationError::Text);
                }
                if *start == 0 || end < start {
                    return Err(CitationError::Range {
                        start: *start,
                        end: *end,
                    });
                }
                let hex = !hash.is_empty()
                    && hash
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
                if hex {
                    Ok(())
                } else {
                    Err(CitationError::Hash { hash: hash.clone() })
                }
            }
        }
    }
}

/// A short hash of the text of cited lines: FNV-1a over its bytes, in sixteen hexadecimal
/// digits. It detects a change, it does not resist an attacker, and it needs no
/// dependency. A reformat changes it, which the check answers with a confirmation.
pub fn content_hash(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// An entry as it is stored: what it says, what it rests on, and its history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry<C> {
    pub version: Version,
    pub content: C,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub citations: Vec<Citation>,
    pub wrote: Author,
    /// Whoever last confirmed the entry still true; its writer when it was written.
    pub confirmed: Author,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<End>,
}

impl<C> Entry<C> {
    /// A new entry at version 1, confirmed by its writer.
    pub fn written(content: C, citations: Vec<Citation>, by: Author) -> Self {
        Self {
            version: 1,
            content,
            citations,
            wrote: by,
            confirmed: by,
            ended: None,
        }
    }

    pub const fn is_current(&self) -> bool {
        self.ended.is_none()
    }
}

/// One draft of a delta (DEC-0068): `+` adds an entry, `~` changes one, `-` ends one. A
/// change or an end names the version it was written on, so that it is refused when
/// another accepted decision changed the entry since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Draft<I, C> {
    Add {
        content: C,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        citations: Vec<Citation>,
    },
    Change {
        id: I,
        based_on: Version,
        content: C,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        citations: Vec<Citation>,
    },
    End {
        id: I,
        based_on: Version,
    },
}

/// Why a draft cannot be applied to the entries it meets.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DraftError {
    /// Another accepted decision changed the entry since the draft was written: the
    /// decision goes back to draft, to be rewritten on the current entry (DEC-0068).
    #[error("{entry} is at version {current}, the draft was written on version {based_on}")]
    Stale {
        entry: String,
        based_on: Version,
        current: Version,
    },
    #[error("{entry} already exists")]
    Exists { entry: String },
    #[error("{entry} does not exist")]
    Missing { entry: String },
    #[error("{entry} is ended")]
    Ended { entry: String },
    #[error("{entry}: {reason}")]
    Invalid { entry: String, reason: String },
}

impl DraftError {
    /// Whether the decision returns to draft, rather than being refused for good.
    pub const fn is_stale(&self) -> bool {
        match self {
            // An add whose id another accepted decision took first is the same race.
            DraftError::Stale { .. } | DraftError::Exists { .. } => true,
            DraftError::Missing { .. } | DraftError::Ended { .. } | DraftError::Invalid { .. } => {
                false
            }
        }
    }
}

/// Checks that `entry`, found under `name`, is current and at the version a draft was
/// written on.
pub fn check_version<C>(
    name: &str,
    entry: Option<&Entry<C>>,
    based_on: Version,
) -> Result<(), DraftError> {
    let entry = entry.ok_or_else(|| DraftError::Missing {
        entry: name.to_owned(),
    })?;
    if !entry.is_current() {
        return Err(DraftError::Ended {
            entry: name.to_owned(),
        });
    }
    if entry.version != based_on {
        return Err(DraftError::Stale {
            entry: name.to_owned(),
            based_on,
            current: entry.version,
        });
    }
    Ok(())
}
