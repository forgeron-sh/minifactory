//! `runner start`: claims jobs for the free slots of a machine's pools, weighting the
//! projects by priority, and runs each claimed job as a session until it is told to stop.
//!
//! A first request to stop ends claiming and lets the sessions end; a second ends them
//! now and gives their leases back. Nothing outlives the runner (DEC-0097).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use minifactory_model::ModelName;
use minifactory_model::schedule::{self, HEARTBEAT_SECONDS, Offer};
use minifactory_model::usage::Billing as MachineBilling;
use minifactory_protocol::{Claim, Outcome};

use super::inbox::unmeetable;
use super::order::{Rotation, projects_of};
use super::pause::Pauses;
use super::session::{self, Context};
use super::{Full, Slots};
use crate::machine::{Isolation, Machine, Pool};
use crate::output::warn_now;
use crate::run::AgentFile;
use crate::state::Store;
use minifactory_cli::client::{Client, ClientError};

/// How many times `runner start` was asked to stop.
#[derive(Debug, Default)]
pub struct Stop {
    requests: AtomicU32,
}

impl Stop {
    #[cfg_attr(
        not(any(unix, test)),
        expect(
            dead_code,
            reason = "only unix catches the signals that request a stop"
        )
    )]
    pub fn request(&self) {
        self.requests.fetch_add(1, Ordering::SeqCst);
    }

    pub fn requested(&self) -> u32 {
        self.requests.load(Ordering::SeqCst)
    }
}

/// The waits of a runner. A test makes them short.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    /// Between two rounds of claims when nothing was claimed.
    pub poll: Duration,
    /// Between two renewals of a lease (DEC-0102).
    pub heartbeat: Duration,
    /// Between two looks at a running session.
    pub tick: Duration,
    /// Without a write to a drive for this long, it is saved (DEC-0020).
    pub quiet: Duration,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(5),
            heartbeat: Duration::from_secs(HEARTBEAT_SECONDS),
            tick: Duration::from_millis(250),
            quiet: Duration::from_secs(5),
        }
    }
}

/// A project the machine serves: where its server is and where its clone is.
pub struct Target {
    pub url: String,
    pub server: String,
    pub slug: String,
    /// A clone of the project's repository, whose worktrees the sessions work in.
    pub root: PathBuf,
    /// The runner's own client: it claims, and reads what a session needs.
    pub client: Client,
}

impl Target {
    /// A client of this project with another token: a job's.
    pub fn client_with(&self, token: &str) -> Result<Client, ClientError> {
        Client::new(&self.server, &self.slug, token)
    }

    /// The clone, opened.
    pub fn store(&self) -> Result<Store, minifactory_store::StoreError> {
        Store::open(&self.root)
    }
}

/// Everything a runner serves.
pub struct Serve<'a> {
    pub machine: &'a Machine,
    pub agents: &'a AgentFile,
    /// In the order of `machine.projects`.
    pub targets: Vec<Target>,
    pub tuning: Tuning,
    /// The machine's spool directory: each project spools under its own slug.
    pub spool: PathBuf,
}

/// What a pool offers a claim.
fn offer(machine: &Machine, pool: &Pool) -> Offer {
    let account = machine.accounts.iter().find(|a| a.name == pool.account);
    let models: Vec<ModelName> = pool
        .models
        .iter()
        .filter_map(|model| ModelName::try_from(model.clone()).ok())
        .collect();
    let billing = account.map_or(schedule::Billing::Metered, |account| {
        match account.billing {
            MachineBilling::Subscription => schedule::Billing::Subscription,
            MachineBilling::Metered => schedule::Billing::Metered,
        }
    });
    let isolation = match pool.isolation {
        Isolation::Worktree => schedule::Isolation::Worktree,
        Isolation::Container => schedule::Isolation::Container,
    };
    Offer {
        agent_tools: vec![pool.agent.clone()],
        models: models.clone(),
        builds: pool.builds,
        pools: vec![schedule::Pool {
            name: pool.name.clone(),
            agent: pool.agent.clone(),
            account: schedule::Account {
                name: pool.account.clone(),
                billing,
                slots: account.and_then(|account| account.slots),
            },
            models,
            isolation,
            tags: pool.tags.clone(),
            builds: pool.builds,
        }],
    }
}

/// Waits `total` or until a request to stop, whichever is first.
fn nap(stop: &Stop, total: Duration) {
    let until = Instant::now() + total;
    while stop.requested() == 0 {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        std::thread::sleep(left.min(Duration::from_millis(50)));
    }
}

impl Serve<'_> {
    /// Claims and runs until `stop` is requested and every session has ended.
    pub fn run(&self, stop: &Stop) {
        let slots = Slots::from_machine(self.machine);
        let pauses = Pauses::new(self.tuning.poll);
        if let Some(why) = crate::doctor::agent_asked_for(
            self.machine.pools.iter().map(|pool| pool.agent.as_str()),
        ) {
            warn_now(&why);
        }
        let mut told = BTreeMap::new();
        let mut looked = None::<Instant>;
        let mut rotations: Vec<(Vec<usize>, Rotation)> = self
            .machine
            .pools
            .iter()
            .map(|pool| {
                let mut served = projects_of(self.machine, pool);
                // The highest priority first: a tie in the rotation goes to the earlier.
                served.sort_by_key(|index| {
                    std::cmp::Reverse(self.machine.projects.get(*index).map_or(0, |p| p.priority))
                });
                let weights: Vec<u32> = served
                    .iter()
                    .map(|index| {
                        self.machine
                            .projects
                            .get(*index)
                            .map_or(1, |project| u32::from(project.priority))
                    })
                    .collect();
                (served, Rotation::new(&weights))
            })
            .collect();
        std::thread::scope(|scope| {
            while stop.requested() == 0 {
                let mut started = false;
                for (pool, (served, rotation)) in self.machine.pools.iter().zip(&mut rotations) {
                    // A pool whose last sessions failed waits before it claims again.
                    if pauses.left(&pool.name, Instant::now()).is_some() {
                        continue;
                    }
                    let permit = match slots.try_acquire(&pool.name) {
                        Ok(permit) => permit,
                        Err(Full::Pool(_) | Full::Account(_)) => continue,
                        Err(Full::Unknown(name)) => {
                            warn_now(&format!("pool {name} is not declared"));
                            continue;
                        }
                    };
                    // A request to stop that came during this round claims nothing more.
                    if stop.requested() > 0 {
                        break;
                    }
                    // Checked before the claim: a job claimed for an agent that cannot be
                    // launched would hold its lease for nothing.
                    let Some(agent) = self.agents.get(&pool.agent) else {
                        warn_now(&format!(
                            "pool {} names the agent {}, which agent.toml does not declare",
                            pool.name, pool.agent
                        ));
                        continue;
                    };
                    let Some(account) = self
                        .machine
                        .accounts
                        .iter()
                        .find(|account| account.name == pool.account)
                    else {
                        warn_now(&format!(
                            "pool {} names the account {}, which machine.toml does not declare",
                            pool.name, pool.account
                        ));
                        continue;
                    };
                    let Some(claimed) = self.claim(pool, served, rotation) else {
                        continue;
                    };
                    let (claimed, target) = claimed;
                    started = true;
                    let pauses = &pauses;
                    scope.spawn(move || {
                        let _permit = permit;
                        let ctx = Context {
                            pool,
                            account,
                            agent,
                            target,
                            tuning: &self.tuning,
                            stop,
                            spool: &self.spool.join(&target.slug),
                        };
                        match session::run(&ctx, claimed) {
                            Ok(Outcome::Done) => pauses.succeeded(&pool.name),
                            Ok(Outcome::Failed) => pauses.failed(&pool.name, Instant::now()),
                            Err(failure) => {
                                warn_now(&failure.to_string());
                                pauses.failed(&pool.name, Instant::now());
                            }
                        }
                    });
                }
                if !started {
                    // Nothing claimed: the server may know why, and it is said once.
                    let now = Instant::now();
                    if looked.is_none_or(|at| now.duration_since(at) >= self.tuning.heartbeat) {
                        looked = Some(now);
                        self.say_unmeetable(&mut told);
                    }
                    nap(stop, self.tuning.poll);
                }
            }
        });
    }

    /// Says what each project's inbox holds about a job no pool can take, once. A server
    /// that cannot be asked is not a reason to say anything more than the claims do.
    fn say_unmeetable(&self, told: &mut BTreeMap<String, BTreeSet<String>>) {
        for target in &self.targets {
            let Ok(entries) = target.client.inbox() else {
                continue;
            };
            let seen = told.entry(target.url.clone()).or_default();
            for text in unmeetable(&entries, seen) {
                warn_now(&format!("{}: {text}", target.url));
            }
        }
    }

    /// One claim for `pool`, asking the projects in the order of the rotation until one
    /// has a job.
    fn claim<'s>(
        &'s self,
        pool: &Pool,
        served: &[usize],
        rotation: &mut Rotation,
    ) -> Option<(minifactory_protocol::Claimed, &'s Target)> {
        let offer = offer(self.machine, pool);
        let mut asked = vec![false; served.len()];
        while let Some(position) =
            rotation.next(|position| asked.get(position).is_some_and(|done| !done))
        {
            if let Some(done) = asked.get_mut(position) {
                *done = true;
            }
            let Some(target) = served
                .get(position)
                .and_then(|index| self.targets.get(*index))
            else {
                continue;
            };
            let claim = Claim {
                offer: offer.clone(),
                host: self.machine.name.clone(),
            };
            match target.client.claim(&claim) {
                Ok(Some(claimed)) => return Some((claimed, target)),
                Ok(None) => {}
                Err(err) => warn_now(&format!("cannot claim from {}: {err}", target.url)),
            }
        }
        None
    }
}
