//! What a runner's pools offer and what a job asks of them (DEC-0111). The match is pure:
//! the server gathers the inputs and applies it in the transaction of a claim.

use std::cmp::Reverse;

use serde::{Deserialize, Serialize};

use super::{Needs, Offer};
use crate::catalog::{By, Catalog, Resolution};
use crate::entity::ModelName;

/// What a session runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Isolation {
    Worktree,
    Container,
}

/// How an account is paid for (DEC-0111).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Billing {
    Subscription,
    Metered,
}

impl Billing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subscription => "subscription",
            Self::Metered => "metered",
        }
    }
}

/// The account a pool draws on, as a runner states it. Two runners that name the same
/// account share its slots, which the server counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    pub billing: Billing,
    /// Sessions at once across every pool and machine; none is no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<u32>,
}

/// One pool of a runner's machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pool {
    pub name: String,
    pub agent: String,
    pub account: Account,
    /// Ids or aliases, as the machine file writes them.
    pub models: Vec<ModelName>,
    pub isolation: Isolation,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub builds: bool,
}

/// The pool a claim was granted on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick<'a> {
    /// An offer with no pools, matched as MIS-0166 did.
    Legacy,
    Pool(&'a Pool),
}

impl Needs {
    /// Whether the job asks for nothing MIS-0166 did not know.
    pub fn is_plain(&self) -> bool {
        self.fallback.is_empty()
            && self.isolation.is_none()
            && self.billing.is_none()
            && self.tags.is_empty()
    }

    /// The model, then its fallbacks, in the order they are tried.
    fn models(&self) -> impl Iterator<Item = &ModelName> {
        self.model.iter().chain(&self.fallback)
    }
}

impl Pool {
    fn offers_model(&self, catalog: &Catalog, wanted: &ModelName) -> bool {
        let name = wanted.as_str();
        let same_name = || self.models.iter().any(|model| model.as_str() == name);
        let known = |model: &ModelName| match catalog.resolve(model.as_str()) {
            Resolution::Known { model, .. } => Some(model),
            Resolution::Unknown { .. } => None,
        };
        match catalog.resolve(name) {
            Resolution::Known {
                model: wanted,
                by: By::Class,
            } => self
                .models
                .iter()
                .any(|model| known(model).is_some_and(|got| got.class == wanted.class)),
            Resolution::Known { model: wanted, .. } => {
                same_name()
                    || self
                        .models
                        .iter()
                        .any(|model| known(model).is_some_and(|got| got.id == wanted.id))
            }
            Resolution::Unknown { .. } => same_name(),
        }
    }

    /// Whether the pool offers everything `needs` asks, and how far down the model's
    /// fallbacks it had to go (0 is the model itself). Free slots are the server's to
    /// check, so a pool that is full still meets.
    pub fn meets(&self, needs: &Needs, catalog: &Catalog) -> Option<usize> {
        let rank = if needs.models().next().is_none() {
            0
        } else {
            needs
                .models()
                .position(|wanted| self.offers_model(catalog, wanted))?
        };
        let met = self.agent == needs.agent_tool
            && (self.builds || !needs.builds)
            && needs
                .isolation
                .is_none_or(|isolation| isolation == self.isolation)
            && needs
                .billing
                .is_none_or(|billing| billing == self.account.billing)
            && needs.tags.iter().all(|tag| self.tags.contains(tag));
        met.then_some(rank)
    }
}

impl Offer {
    /// Where a claim with this offer runs `needs`, if it can: the pool that meets every
    /// need and whose account has a free slot, the earliest model of the job's fallbacks
    /// first and then the account with the most free slots. `used` counts the sessions an
    /// account holds now.
    pub fn pick(
        &self,
        needs: &Needs,
        catalog: &Catalog,
        used: impl Fn(&str) -> u32,
    ) -> Option<Pick<'_>> {
        if self.pools.is_empty() {
            return (needs.is_plain() && self.meets(needs)).then_some(Pick::Legacy);
        }
        self.pools
            .iter()
            .enumerate()
            .filter_map(|(index, pool)| {
                let rank = pool.meets(needs, catalog)?;
                let free = pool.account.slots.map_or(u32::MAX, |slots| {
                    slots.saturating_sub(used(&pool.account.name))
                });
                (free > 0).then_some((rank, Reverse(free), index, pool))
            })
            .min_by_key(|(rank, free, index, _)| (*rank, *free, *index))
            .map(|(_, _, _, pool)| Pick::Pool(pool))
    }
}

/// What no registered pool could ever give a job, in one line, or none when some pool
/// could (busy or not) or when no pool is registered yet.
pub fn missing(needs: &Needs, pools: &[Pool], catalog: &Catalog) -> Option<String> {
    if pools.is_empty()
        || pools
            .iter()
            .any(|pool| pool.meets(needs, catalog).is_some())
    {
        return None;
    }
    if let Some(first) = needs.model.as_ref()
        && !needs
            .models()
            .any(|wanted| pools.iter().any(|pool| pool.offers_model(catalog, wanted)))
    {
        return Some(if needs.fallback.is_empty() {
            format!("no pool offers the model {first}")
        } else {
            let all: Vec<&str> = needs.models().map(ModelName::as_str).collect();
            format!("no pool offers the model {}", all.join(" or "))
        });
    }
    if let Some(tag) = needs
        .tags
        .iter()
        .find(|tag| !pools.iter().any(|pool| pool.tags.contains(tag)))
    {
        return Some(format!("no pool offers the tag {tag}"));
    }
    if !pools.iter().any(|pool| pool.agent == needs.agent_tool) {
        return Some(format!("no pool runs the agent {}", needs.agent_tool));
    }
    if let Some(billing) = needs.billing
        && !pools.iter().any(|pool| pool.account.billing == billing)
    {
        return Some(format!("no pool bills as {}", billing.as_str()));
    }
    if let Some(isolation) = needs.isolation
        && !pools.iter().any(|pool| pool.isolation == isolation)
    {
        return Some(format!(
            "no pool runs in a {}",
            match isolation {
                Isolation::Worktree => "worktree",
                Isolation::Container => "container",
            }
        ));
    }
    if needs.builds && !pools.iter().any(|pool| pool.builds) {
        return Some("no pool can build code".to_owned());
    }
    Some("no single pool meets the needs together".to_owned())
}
