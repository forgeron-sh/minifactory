//! What a runner holds to stay within its machine's declaration (DEC-0111): the sessions
//! of all the pools of an account together never pass the account's `slots`, and a pool
//! never passes its own.
//!
//! The server counts the same limit across machines, since it hands out the leases; this
//! is the machine's own check, which holds even when the server cannot be reached.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::machine::Machine;

mod inbox;
mod launch;
pub mod order;
mod pause;
mod project;
mod serve;
mod session;
pub mod start;
mod telemetry;

pub use serve::{Serve, Stop, Target, Tuning};

#[cfg(test)]
mod pause_tests;
#[cfg(test)]
mod serve_tests;
#[cfg(test)]
mod tests;

/// Why a session cannot start now.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Full {
    #[error("pool {0} has no free slot")]
    Pool(String),
    #[error("account {0} has no free slot")]
    Account(String),
    #[error("pool {0} is not declared by this machine")]
    Unknown(String),
}

#[derive(Debug)]
struct Counts {
    pools: BTreeMap<String, u32>,
    accounts: BTreeMap<String, u32>,
}

#[derive(Debug)]
struct Limit {
    account: String,
    pool_slots: u32,
    account_slots: Option<u32>,
}

/// The slots in use on a machine, by pool and by account.
#[derive(Debug)]
pub struct Slots {
    limits: BTreeMap<String, Limit>,
    counts: Mutex<Counts>,
}

/// A slot held by one session, given back on drop.
#[derive(Debug)]
#[must_use = "a slot is held until the permit is dropped"]
pub struct Permit<'a> {
    slots: &'a Slots,
    pool: String,
    account: String,
}

impl Slots {
    pub fn from_machine(machine: &Machine) -> Self {
        let limits = machine
            .pools
            .iter()
            .map(|pool| {
                let account_slots = machine
                    .accounts
                    .iter()
                    .find(|account| account.name == pool.account)
                    .and_then(|account| account.slots);
                (
                    pool.name.clone(),
                    Limit {
                        account: pool.account.clone(),
                        pool_slots: pool.slots,
                        account_slots,
                    },
                )
            })
            .collect();
        Self {
            limits,
            counts: Mutex::new(Counts {
                pools: BTreeMap::new(),
                accounts: BTreeMap::new(),
            }),
        }
    }

    // A panicking session must not freeze the others: the counts stay consistent because
    // they change under the lock in one step.
    fn lock(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes a slot of `pool` and of its account, or says which is full.
    pub fn try_acquire(&self, pool: &str) -> Result<Permit<'_>, Full> {
        let limit = self
            .limits
            .get(pool)
            .ok_or_else(|| Full::Unknown(pool.to_owned()))?;
        let mut counts = self.lock();
        let in_pool = counts.pools.get(pool).copied().unwrap_or(0);
        if in_pool >= limit.pool_slots {
            return Err(Full::Pool(pool.to_owned()));
        }
        let on_account = counts.accounts.get(&limit.account).copied().unwrap_or(0);
        if limit.account_slots.is_some_and(|slots| on_account >= slots) {
            return Err(Full::Account(limit.account.clone()));
        }
        counts.pools.insert(pool.to_owned(), in_pool + 1);
        counts
            .accounts
            .insert(limit.account.clone(), on_account + 1);
        Ok(Permit {
            slots: self,
            pool: pool.to_owned(),
            account: limit.account.clone(),
        })
    }

    /// Sessions running on `account`.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the tests read the sessions an account holds")
    )]
    pub fn used(&self, account: &str) -> u32 {
        self.lock().accounts.get(account).copied().unwrap_or(0)
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut counts = self.slots.lock();
        let counts = &mut *counts;
        for (table, key) in [
            (&mut counts.pools, &self.pool),
            (&mut counts.accounts, &self.account),
        ] {
            if let Some(count) = table.get_mut(key) {
                *count = count.saturating_sub(1);
            }
        }
    }
}
