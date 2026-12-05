//! The models the factory knows (DEC-0111), read from the text of `catalog/models.toml`.
//!
//! The crate does no I/O, so the server and the CLI read the file and hand the text here.
//! Prices live in `catalog/prices.toml` and are read by [`crate::usage`].

use std::collections::BTreeSet;

use serde::Deserialize;
use thiserror::Error;

#[cfg(test)]
mod tests;

/// The catalog shipped with Minifactory, `catalog/models.toml`.
pub const BUNDLED_MODELS: &str = include_str!("../../../catalog/models.toml");

/// How big a model is, for a job that accepts any model of a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Small,
    Medium,
    Large,
}

impl Class {
    /// The word a machine or a Setting writes.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    fn named(word: &str) -> Option<Self> {
        match word {
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "large" => Some(Self::Large),
            _ => None,
        }
    }
}

/// What a model can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ability {
    Tools,
    Vision,
    LongContext,
}

/// One row of the catalog.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Model {
    pub id: String,
    pub provider: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub class: Class,
    #[serde(default)]
    pub abilities: Vec<Ability>,
}

/// How a name was understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    Id,
    Alias,
    /// A class name: the first model of that class in the catalog.
    Class,
}

/// What a name means to the catalog. An unknown name is a warning, not a refusal, so a
/// machine can use a model before the catalog does (DEC-0111).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution<'a> {
    Known { model: &'a Model, by: By },
    Unknown { warning: String },
}

/// Why a catalog text is refused, always one line.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CatalogError {
    #[error("not a valid models catalog: {0}")]
    Syntax(String),
    #[error("model {what} is empty, expected a non-empty string")]
    Empty { what: String },
    #[error("{name} is used by {first} and {second}, expected a name no other model has")]
    Duplicate {
        name: String,
        first: String,
        second: String,
    },
    #[error(
        "{name} of model {model} is a class word, expected an alias that is not small, medium or large"
    )]
    ClassWord { name: String, model: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    model: Vec<RawModel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawModel {
    id: String,
    provider: String,
    #[serde(default)]
    aliases: Vec<String>,
    class: Class,
    #[serde(default)]
    abilities: Vec<Ability>,
}

/// The models, in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    models: Vec<Model>,
}

impl Catalog {
    /// Reads a catalog from the text of a `models.toml`.
    pub fn parse(text: &str) -> Result<Self, CatalogError> {
        let raw: Raw = toml::from_str(text).map_err(|err| {
            CatalogError::Syntax(
                err.message()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        })?;
        let mut owners: Vec<(String, String)> = Vec::new();
        let mut models = Vec::new();
        for row in raw.model {
            for (what, value) in [("id", &row.id), ("provider", &row.provider)] {
                if value.trim().is_empty() {
                    return Err(CatalogError::Empty {
                        what: format!("{what} of {}", row.id),
                    });
                }
            }
            for name in std::iter::once(&row.id).chain(&row.aliases) {
                if name.trim().is_empty() {
                    return Err(CatalogError::Empty {
                        what: format!("alias of {}", row.id),
                    });
                }
                if Class::named(name).is_some() {
                    return Err(CatalogError::ClassWord {
                        name: name.clone(),
                        model: row.id.clone(),
                    });
                }
                if let Some((_, first)) = owners.iter().find(|(known, _)| known == name) {
                    return Err(CatalogError::Duplicate {
                        name: name.clone(),
                        first: first.clone(),
                        second: row.id.clone(),
                    });
                }
                owners.push((name.clone(), row.id.clone()));
            }
            let abilities: BTreeSet<Ability> = row.abilities.into_iter().collect();
            models.push(Model {
                id: row.id,
                provider: row.provider,
                aliases: row.aliases,
                class: row.class,
                abilities: abilities.into_iter().collect(),
            });
        }
        Ok(Self { models })
    }

    /// The catalog shipped with Minifactory.
    pub fn bundled() -> Result<Self, CatalogError> {
        Self::parse(BUNDLED_MODELS)
    }

    pub fn models(&self) -> &[Model] {
        &self.models
    }

    /// An id, an alias or a class name, in that order of preference.
    pub fn resolve(&self, name: &str) -> Resolution<'_> {
        let by_name = self.models.iter().find_map(|model| {
            if model.id == name {
                Some((model, By::Id))
            } else if model.aliases.iter().any(|alias| alias == name) {
                Some((model, By::Alias))
            } else {
                None
            }
        });
        let found = by_name.or_else(|| {
            let class = Class::named(name)?;
            self.models
                .iter()
                .find(|model| model.class == class)
                .map(|model| (model, By::Class))
        });
        match found {
            Some((model, by)) => Resolution::Known { model, by },
            None => Resolution::Unknown {
                warning: format!(
                    "model {name} is not in the catalog, its usage will be recorded unpriced until a row for it is added"
                ),
            },
        }
    }
}
