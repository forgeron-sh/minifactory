//! The queue in the writer (DEC-0102): jobs are created in the transaction of the write
//! that calls for them, claimed on a lease, kept by heartbeats and ended with their
//! session. A job token writes for its own job's mission and session and for nothing
//! else; the checks of that scope run before any write is judged.

use minifactory_model::catalog::Catalog;
use std::collections::BTreeSet;

use minifactory_model::schedule::{
    HEARTBEAT_SECONDS, JobKind, LEASE_SECONDS, MAX_JOB_FAILURES, Needs, Pick, Pool, budget_micros,
    job_for, missing, month_start, triage_batch, triage_due, triage_job,
};
use minifactory_model::sweep::{PoolSeen, lapsed_pools};
use minifactory_model::{
    Change, Dispatch, EntityId, Group, Mission, MissionEvent, MissionId, Origin, Role, Session,
    SessionEvent, SessionId, Settings, Ticket, TicketId, Timestamp,
};
use minifactory_protocol::{
    Claim, Command, Definition, Entity, Event, Finish, Job, JobScope, Lease, Numbering, Recorded,
    Refusal, Release, Released, TokenKind, Usage, Versioned, Waiting, Written,
};
use rusqlite::{OptionalExtension, params};

use super::{Done, State, Taken, Work, json, sql};
use crate::judge;

/// The writes of one call under one `syncId`, taken only if something is written.
struct Batch {
    sync_id: Option<u64>,
    entities: Vec<Versioned>,
}

impl Batch {
    const fn new() -> Self {
        Self {
            sync_id: None,
            entities: Vec::new(),
        }
    }

    fn written(self) -> Option<Written> {
        self.sync_id.map(|sync_id| Written {
            sync_id,
            entities: self.entities,
        })
    }
}

fn parse<T: serde::de::DeserializeOwned>(what: &str, text: &str) -> Result<T, Refusal> {
    serde_json::from_str(text).map_err(|err| Refusal::internal(format!("{what}: {err}")))
}

fn timestamp(at: u64) -> Timestamp {
    Timestamp::from_unix_seconds(at)
}

/// The role of the project-bound session that treats the tickets in triage (DEC-0114).
const TRIAGE_ROLE: &str = "triage";

/// How a job's mission is kept in its row: the triage job has none, and an empty text.
fn mission_key(mission: Option<MissionId>) -> String {
    mission
        .map(|mission| mission.to_string())
        .unwrap_or_default()
}

fn mission_of_key(key: &str) -> Result<Option<MissionId>, Refusal> {
    if key.is_empty() {
        return Ok(None);
    }
    key.parse()
        .map(Some)
        .map_err(|err: minifactory_model::IdError| Refusal::internal(err.to_string()))
}

/// Whether each kind of job goes to a runner as it is made, from Settings.
#[derive(Clone, Copy)]
struct Auto {
    flow: bool,
    triage: bool,
}

impl Auto {
    fn of(self, kind: &str) -> bool {
        if kind == JobKind::Triage.as_str() {
            self.triage
        } else {
            self.flow
        }
    }
}

/// A job as the table holds it, as far as a check reads it.
struct Row {
    state: String,
    mission: String,
    session: Option<String>,
    lease_expires: Option<u64>,
}

impl State<'_> {
    fn settings_now(&self) -> Result<Settings, Refusal> {
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT event FROM settings_events ORDER BY sequence")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        judge::fold_settings(&rows)
    }

    fn batch_sync(&self, batch: &mut Batch) -> Result<u64, Refusal> {
        match batch.sync_id {
            Some(id) => Ok(id),
            None => {
                let id = self.next_sync_id()?;
                batch.sync_id = Some(id);
                Ok(id)
            }
        }
    }

    fn job_row(&self, job: u64) -> Result<Option<Row>, Refusal> {
        self.tx
            .prepare_cached("SELECT state, mission, session, lease_expires FROM jobs WHERE id = ?1")
            .and_then(|mut statement| {
                statement
                    .query_row([job], |row| {
                        Ok(Row {
                            state: row.get(0)?,
                            mission: row.get(1)?,
                            session: row.get(2)?,
                            lease_expires: row.get(3)?,
                        })
                    })
                    .optional()
            })
            .map_err(sql)
    }

    /// After an accepted write: for each mission it changed, the job the flow now calls
    /// for, if the mission has none open, and no queued job the flow no longer calls for.
    /// Part of the write's transaction, so a mission never waits without its job.
    pub(super) fn after_write(&self, done: &Done) -> Result<(), Refusal> {
        let Done::Written(written) = done else {
            return Ok(());
        };
        for versioned in &written.entities {
            if let Entity::Mission(snapshot) = &versioned.entity {
                self.queue(snapshot)?;
            }
        }
        Ok(())
    }

    /// The job the flow calls for on `snapshot`, made if the mission has none open, and
    /// no queued job the flow no longer calls for.
    fn queue(&self, snapshot: &minifactory_model::MissionSnapshot) -> Result<(), Refusal> {
        let settings = self.settings_now()?;
        let mission = snapshot.mission.id.to_string();
        let wanted = job_for(snapshot, &settings);
        let role = wanted.as_ref().map(|needs| needs.role.to_string());
        self.tx
            .execute(
                "UPDATE jobs SET state = 'cancelled'
                 WHERE mission = ?1 AND state = 'queued' AND (?2 IS NULL OR role != ?2)",
                params![mission, role],
            )
            .map_err(sql)?;
        if let Some(needs) = wanted {
            self.tx
                .execute(
                    "INSERT OR IGNORE INTO jobs (mission, role, needs, priority, state, created)
                     VALUES (?1, ?2, ?3, ?4, 'queued', ?5)",
                    params![
                        mission,
                        needs.role.to_string(),
                        json(&needs)?,
                        needs.priority,
                        super::now()
                    ],
                )
                .map_err(sql)?;
        }
        Ok(())
    }

    /// The tickets of a triage job's batch.
    fn job_batch(&self, job: u64) -> Result<Vec<TicketId>, Refusal> {
        let text: String = self
            .tx
            .query_row("SELECT batch FROM jobs WHERE id = ?1", [job], |row| {
                row.get(0)
            })
            .map_err(sql)?;
        parse("a job's batch", &text)
    }

    /// Every ticket the project holds.
    fn tickets_now(&self) -> Result<Vec<Ticket>, Refusal> {
        let rows: Vec<String> = self
            .tx
            .prepare_cached(
                "SELECT snapshot FROM entities WHERE kind = 'TKT'
                 ORDER BY number",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        let mut tickets = Vec::new();
        for row in rows {
            if let Entity::Ticket(ticket) = parse::<Entity>("a ticket", &row)? {
                tickets.push(ticket);
            }
        }
        Ok(tickets)
    }

    /// The tickets already offered to a triage job.
    fn offered(&self) -> Result<BTreeSet<TicketId>, Refusal> {
        let rows: Vec<String> = self
            .tx
            .prepare_cached("SELECT ticket FROM triage_seen")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        rows.iter()
            .map(|row| {
                row.parse()
                    .map_err(|err: minifactory_model::IdError| Refusal::internal(err.to_string()))
            })
            .collect()
    }

    /// The project's triage job, made if none is open and a ticket waits for it. On a tick
    /// (`at` is the clock) the oldest waiting ticket must have waited the settle time and
    /// tickets already offered are left out; the human's `run --triage` (no clock) asks for
    /// every ticket that waits, now. Returns whether a job was made.
    fn queue_triage(&self, at: Option<u64>) -> Result<bool, Refusal> {
        let open: u64 = self
            .tx
            .query_row(
                "SELECT COUNT(*) FROM jobs WHERE kind = 'triage' AND state IN ('queued', 'leased')",
                [],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if open > 0 {
            return Ok(false);
        }
        let settings = self.settings_now()?;
        let tickets = self.tickets_now()?;
        let offered = if at.is_some() {
            self.offered()?
        } else {
            BTreeSet::new()
        };
        if let Some(at) = at
            && !triage_due(
                &tickets,
                &offered,
                u64::from(settings.flow.triage_settle),
                at,
            )
        {
            return Ok(false);
        }
        let size = usize::try_from(settings.flow.triage_batch).unwrap_or(usize::MAX);
        let batch = triage_batch(&tickets, &offered, size);
        if batch.is_empty() {
            return Ok(false);
        }
        let needs = triage_job(&settings);
        JobKind::Triage
            .check(None)
            .map_err(|err| Refusal::internal(err.to_string()))?;
        self.tx
            .execute(
                "INSERT INTO jobs (mission, role, needs, priority, state, created, kind, batch)
                 VALUES ('', ?1, ?2, ?3, 'queued', ?4, 'triage', ?5)",
                params![
                    TRIAGE_ROLE,
                    json(&needs)?,
                    needs.priority,
                    super::now(),
                    json(&batch)?
                ],
            )
            .map_err(sql)?;
        let job = self.tx.last_insert_rowid();
        for ticket in &batch {
            self.tx
                .execute(
                    "INSERT OR REPLACE INTO triage_seen (ticket, job) VALUES (?1, ?2)",
                    params![ticket.to_string(), job],
                )
                .map_err(sql)?;
        }
        Ok(true)
    }

    /// A job's end, whichever way the runner wrote it: the job is closed, and the flow is
    /// asked again about its mission, since the job that just ended may have blocked the
    /// next one of the same role.
    ///
    /// A job that fails for the last of `MAX_JOB_FAILURES` times in a row holds its mission
    /// instead, and `done` then carries the held mission with the end of the session.
    pub(super) fn close_job(
        &self,
        scope: JobScope,
        outcome: &str,
        done: &mut Done,
    ) -> Result<(), Refusal> {
        self.tx
            .execute(
                "UPDATE jobs SET state = ?2, lease_expires = NULL WHERE id = ?1",
                params![scope.job, outcome],
            )
            .map_err(sql)?;
        if outcome != "done" {
            // A job that failed treated nothing for sure: its tickets wait for the next.
            self.tx
                .execute("DELETE FROM triage_seen WHERE job = ?1", [scope.job])
                .map_err(sql)?;
        }
        // The triage job has no mission to ask the flow about.
        let Some(mission) = scope.mission else {
            return Ok(());
        };
        let Some((_, Entity::Mission(snapshot))) = self.load(EntityId::Mission(mission))? else {
            return Ok(());
        };
        if outcome == "failed"
            && let Some(held) = self.hold_after_failures(scope, mission, done)?
        {
            return self.queue(&held);
        }
        self.queue(&snapshot)
    }

    /// Holds the mission when the job that just failed is the `MAX_JOB_FAILURES`th in a
    /// row, or a multiple of it, so that a mission released after a hold gets as many tries
    /// again. A mission in a state that cannot be held is left to the queue.
    fn hold_after_failures(
        &self,
        scope: JobScope,
        mission_id: MissionId,
        done: &mut Done,
    ) -> Result<Option<minifactory_model::MissionSnapshot>, Refusal> {
        let Done::Written(written) = done else {
            return Ok(None);
        };
        let mission = mission_id.to_string();
        let role: String = self
            .tx
            .query_row("SELECT role FROM jobs WHERE id = ?1", [scope.job], |row| {
                row.get(0)
            })
            .map_err(sql)?;
        let failed: u64 = self
            .tx
            .query_row(
                "SELECT COUNT(*) FROM jobs WHERE mission = ?1 AND role = ?2 AND state = 'failed'
                   AND id > COALESCE((SELECT MAX(id) FROM jobs
                                      WHERE mission = ?1 AND role = ?2 AND state = 'done'), 0)",
                params![mission, role],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if failed == 0 || !failed.is_multiple_of(MAX_JOB_FAILURES) {
            return Ok(None);
        }
        let board = self.board(mission_id)?;
        let changes = Group::new(vec![Change::Mission(MissionEvent::Held {
            mission: mission_id,
            reason: format!("the {role} job failed {failed} times in a row"),
            next: format!("minifactory logs {mission}, then minifactory mission release {mission}"),
        })]);
        // Judged as the policy, which may hold a mission: no token writes it.
        let Ok(records) = judge::group(&board, &changes, Role::Policy) else {
            return Ok(None);
        };
        let at = super::now();
        let mut held = None;
        for record in records {
            let sequence = self.sequence(record.id)?.saturating_add(1);
            self.put(
                written.sync_id,
                sequence,
                &record.entity,
                &record.record,
                Role::Policy,
                at,
            )?;
            if let Entity::Mission(snapshot) = &record.entity {
                held = Some(snapshot.clone());
            }
            written.entities.push(Versioned {
                sequence,
                entity: record.entity,
            });
        }
        Ok(held)
    }

    /// Puts back every job whose lease ended by `at`, and marks its session lost. A
    /// session that already ended has nothing to mark, so only the job is put back.
    fn expire(&self, at: u64, batch: &mut Batch) -> Result<(), Refusal> {
        let due: Vec<(u64, Option<String>)> = self
            .tx
            .prepare_cached(
                "SELECT id, session FROM jobs WHERE state = 'leased' AND lease_expires <= ?1",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([at], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        for (job, session) in &due {
            self.tx
                .execute(
                    "UPDATE jobs SET state = 'queued', runner = NULL, session = NULL, pool = NULL,
                         lease_expires = NULL, cost_before = cost_before + cost_micros,
                         cost_micros = 0
                     WHERE id = ?1",
                    [job],
                )
                .map_err(sql)?;
            let Some(session) = session else { continue };
            let id: SessionId = session
                .parse()
                .map_err(|err: minifactory_model::IdError| Refusal::internal(err.to_string()))?;
            let Some((sequence, current)) = self.load(EntityId::Session(id))? else {
                continue;
            };
            let Entity::Session(session) = &current else {
                continue;
            };
            let role = session.role;
            let event = Event::Session(SessionEvent::Lost { at: timestamp(at) });
            let Ok(lost) = judge::append(&current, &event, role) else {
                continue;
            };
            let sync_id = self.batch_sync(batch)?;
            let sequence = sequence.saturating_add(1);
            self.put(sync_id, sequence, &lost, &Recorded::Event(event), role, at)?;
            batch.entities.push(Versioned {
                sequence,
                entity: lost,
            });
        }
        Ok(())
    }

    pub(super) fn expire_leases(&self, at: u64) -> Result<Done, Refusal> {
        let mut batch = Batch::new();
        self.expire(at, &mut batch)?;
        self.queue_triage(Some(at))?;
        self.drop_lapsed_pools(at)?;
        Ok(Done::Expired(batch.written()))
    }

    /// Forgets the pools unseen past the lease and the margin of Settings, unless their
    /// runner still holds a lease, and says again of each job that only they could run.
    fn drop_lapsed_pools(&self, at: u64) -> Result<(), Refusal> {
        let margin = u64::from(self.settings_now()?.flow.pool_margin_seconds);
        let rows: Vec<(String, u64, bool)> = self
            .tx
            .prepare_cached(
                "SELECT key, seen, EXISTS (
                     SELECT 1 FROM jobs WHERE state = 'leased'
                       AND substr(pools.key, 1, length(runner) + 1) = runner || ':')
                 FROM pools",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        let pools: Vec<PoolSeen> = rows
            .into_iter()
            .map(|(key, seen, holds_lease)| PoolSeen {
                key,
                seen: timestamp(seen),
                holds_lease,
            })
            .collect();
        let lapsed = lapsed_pools(&pools, timestamp(at), margin);
        for key in &lapsed {
            self.tx
                .execute("DELETE FROM pools WHERE key = ?1", [key])
                .map_err(sql)?;
        }
        if lapsed.is_empty() {
            return Ok(());
        }
        let catalog = Catalog::bundled().map_err(|err| Refusal::internal(err.to_string()))?;
        self.say_unmeetable(&catalog, at)
    }

    /// `minifactory run`: the open jobs of the named missions, and the project-bound
    /// triage job when asked, are released from `held`, and the answer says where each
    /// waits. The request starts nothing: a runner takes a queued job when it is free.
    pub(super) fn release(&self, release: &Release) -> Result<Done, Refusal> {
        if self.caller.kind != TokenKind::Human {
            return Err(Refusal::forbidden(format!(
                "a {} token cannot release a job: running is the human's",
                self.caller.kind.as_str()
            )));
        }
        let settings = self.settings_now()?;
        let auto = Auto {
            flow: settings.flow.dispatch == Dispatch::Auto,
            triage: settings.flow.triage == Dispatch::Auto,
        };
        let mut released = Released::default();
        // A mission with nothing to run refuses the whole request, so that an error never
        // follows a release that was already made.
        for mission in &release.missions {
            let open: u64 = self
                .tx
                .query_row(
                    "SELECT COUNT(*) FROM jobs WHERE mission = ?1 AND state IN ('queued', 'leased')",
                    [mission.to_string()],
                    |row| row.get(0),
                )
                .map_err(sql)?;
            if open == 0 {
                released.none.push(*mission);
            }
        }
        if !released.none.is_empty() {
            return Ok(Done::Released(released));
        }
        // Every release comes first, so that the places answered are the places after it.
        for mission in &release.missions {
            self.tx
                .execute(
                    "UPDATE jobs SET released = 1 WHERE mission = ?1 AND state = 'queued'",
                    [mission.to_string()],
                )
                .map_err(sql)?;
        }
        if release.triage {
            self.queue_triage(None)?;
            self.tx
                .execute(
                    "UPDATE jobs SET released = 1 WHERE role = ?1 AND state = 'queued'",
                    [TRIAGE_ROLE],
                )
                .map_err(sql)?;
        }
        for mission in &release.missions {
            self.waiting("mission = ?1", &mission.to_string(), auto, &mut released)?;
        }
        if release.triage {
            self.waiting("role = ?1", TRIAGE_ROLE, auto, &mut released)?;
        }
        Ok(Done::Released(released))
    }

    /// The open jobs matching `filter`, with how many queued jobs a runner takes first.
    fn waiting(
        &self,
        filter: &str,
        value: &str,
        auto: Auto,
        released: &mut Released,
    ) -> Result<(), Refusal> {
        let rows: Vec<(u64, String, String, String, i64, bool, String)> = self
            .tx
            .prepare_cached(&format!(
                "SELECT id, mission, role, state, priority, released, kind FROM jobs
                 WHERE {filter} AND state IN ('queued', 'leased') ORDER BY id"
            ))
            .and_then(|mut statement| {
                statement
                    .query_map([value], |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                            row.get(5)?,
                            row.get(6)?,
                        ))
                    })?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        for (job, mission, role, state, priority, was_released, kind) in rows {
            let queued = state == "queued";
            let ahead: u64 = if queued {
                self.tx
                    .query_row(
                        "SELECT COUNT(*) FROM jobs WHERE state = 'queued'
                         AND (released = 1 OR (kind = 'flow' AND ?3) OR (kind = 'triage' AND ?4))
                         AND (priority > ?1 OR (priority = ?1 AND id < ?2))",
                        params![priority, job, auto.flow, auto.triage],
                        |row| row.get(0),
                    )
                    .map_err(sql)?
            } else {
                0
            };
            let state = if queued && !was_released && !auto.of(&kind) {
                "held".to_owned()
            } else {
                state
            };
            released.waiting.push(Waiting {
                job,
                mission: mission.parse().ok(),
                role,
                state,
                ahead,
            });
        }
        Ok(())
    }

    /// Whether the period's spending has reached the budget; it then says so in the
    /// inbox, once per period.
    fn budget_spent(&self, at: u64, settings: &Settings) -> Result<bool, Refusal> {
        let Some(cents) = settings.flow.monthly_budget else {
            return Ok(false);
        };
        let start = month_start(at);
        let spent: u64 = self
            .tx
            .query_row(
                "SELECT COALESCE(SUM(cost_before + cost_micros), 0) FROM jobs WHERE claimed >= ?1",
                [start],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if spent < budget_micros(cents) {
            return Ok(false);
        }
        self.tx
            .execute(
                "INSERT OR IGNORE INTO inbox (key, text, created) VALUES (?1, ?2, ?3)",
                params![
                    format!("budget:{start}"),
                    format!(
                        "The budget of this month is spent ({cents} cents): no job is handed out until it is raised or the month ends."
                    ),
                    at
                ],
            )
            .map_err(sql)?;
        Ok(true)
    }

    /// Keeps the pools of an offer, and says once, in the inbox, of each queued job that no
    /// pool kept could ever run what is missing. Nothing is said while no pool is known,
    /// since a runner may simply not have come yet.
    fn register_pools(&self, claim: &Claim, catalog: &Catalog, at: u64) -> Result<(), Refusal> {
        if claim.offer.pools.is_empty() {
            return Ok(());
        }
        for pool in &claim.offer.pools {
            self.tx
                .execute(
                    "INSERT INTO pools (key, pool, seen) VALUES (?1, ?2, ?3)
                     ON CONFLICT (key) DO UPDATE SET pool = ?2, seen = ?3",
                    params![
                        format!("{}:{}", self.caller.token, pool.name),
                        json(pool)?,
                        at
                    ],
                )
                .map_err(sql)?;
        }
        self.say_unmeetable(catalog, at)
    }

    /// Says once, in the inbox, of each queued job that no registered pool could ever run.
    fn say_unmeetable(&self, catalog: &Catalog, at: u64) -> Result<(), Refusal> {
        let known: Vec<Pool> = self
            .tx
            .prepare_cached("SELECT pool FROM pools")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(sql)?
            .iter()
            .map(|text| parse("a registered pool", text))
            .collect::<Result<_, _>>()?;
        // A runner may simply not have come yet, so nothing is said without a pool.
        if known.is_empty() {
            return Ok(());
        }
        let queued: Vec<(u64, String)> = self
            .tx
            .prepare_cached("SELECT id, needs FROM jobs WHERE state = 'queued'")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        for (id, needs) in queued {
            let needs: Needs = parse("a job's needs", &needs)?;
            let Some(lacking) = missing(&needs, &known, catalog) else {
                continue;
            };
            self.tx
                .execute(
                    "INSERT OR IGNORE INTO inbox (key, text, created) VALUES (?1, ?2, ?3)",
                    params![
                        format!("unmeetable:{id}"),
                        format!(
                            "Job {id} ({}) cannot run on any pool a runner has offered: {lacking}.",
                            needs.role
                        ),
                        at
                    ],
                )
                .map_err(sql)?;
        }
        Ok(())
    }

    /// The sessions an account holds now, over every runner.
    fn account_used(&self, account: &str) -> Result<u32, Refusal> {
        self.tx
            .query_row(
                "SELECT COUNT(*) FROM jobs WHERE state = 'leased' AND account = ?1",
                [account],
                |row| row.get(0),
            )
            .map_err(sql)
    }

    /// One claim: the oldest job of the highest priority the offer meets, in one
    /// transaction, so no two runners get the same job.
    pub(super) fn claim(&self, claim: Claim, at: u64) -> Result<Done, Refusal> {
        if self.caller.kind != TokenKind::Runner {
            return Err(Refusal::forbidden(format!(
                "a {} token cannot claim a job: only a runner token does",
                self.caller.kind.as_str()
            )));
        }
        let mut batch = Batch::new();
        self.expire(at, &mut batch)?;
        let settings = self.settings_now()?;
        if self.budget_spent(at, &settings)? {
            return Ok(Done::Claimed {
                taken: None,
                written: batch.written(),
            });
        }
        // Under `manual` a runner takes only the jobs released by `run`.
        let auto_flow = settings.flow.dispatch == Dispatch::Auto;
        let auto_triage = settings.flow.triage == Dispatch::Auto;
        let catalog = Catalog::bundled().map_err(|err| Refusal::internal(err.to_string()))?;
        self.register_pools(&claim, &catalog, at)?;
        let mut used = std::collections::BTreeMap::new();
        for pool in &claim.offer.pools {
            let count = self.account_used(&pool.account.name)?;
            used.insert(pool.account.name.clone(), count);
        }
        let queued: Vec<(u64, String, String, String, String)> = self
            .tx
            .prepare_cached(
                "SELECT id, mission, needs, kind, batch FROM jobs WHERE state = 'queued'
                   AND (released = 1 OR (kind = 'flow' AND ?1) OR (kind = 'triage' AND ?2))
                 ORDER BY priority DESC, id ASC",
            )
            .and_then(|mut statement| {
                statement
                    .query_map(params![auto_flow, auto_triage], |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                        ))
                    })?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        for (id, mission, needs, kind, listed) in queued {
            let needs: Needs = parse("a job's needs", &needs)?;
            let used_by = |account: &str| used.get(account).copied().unwrap_or(0);
            let Some(pick) = claim.offer.pick(&needs, &catalog, used_by) else {
                continue;
            };
            let (account, pool) = match pick {
                Pick::Legacy => (None, None),
                Pick::Pool(pool) => (Some(pool.account.name.clone()), Some(pool.name.clone())),
            };
            let mission = mission_of_key(&mission)?;
            let kind = JobKind::parse(&kind)
                .ok_or_else(|| Refusal::internal(format!("job {id}: kind {kind}")))?;
            kind.check(mission)
                .map_err(|err| Refusal::internal(format!("job {id}: {err}")))?;
            let treats: Vec<TicketId> = parse("a job's batch", &listed)?;
            let session = match mission {
                Some(mission) => Session::start(
                    SessionId::new(1),
                    mission,
                    needs.role,
                    claim.host.clone(),
                    timestamp(at),
                    HEARTBEAT_SECONDS,
                ),
                None => Session::for_triage(
                    SessionId::new(1),
                    claim.host.clone(),
                    timestamp(at),
                    HEARTBEAT_SECONDS,
                ),
            }
            .map_err(|err| Refusal::model(err.to_string()))?;
            let (definition, entity) =
                self.made(Definition::Session(session), Numbering::Next, needs.role)?;
            let Entity::Session(made) = &entity else {
                return Err(Refusal::internal("a session was made as another kind"));
            };
            let session_id = made.id;
            let sync_id = self.batch_sync(&mut batch)?;
            self.put(
                sync_id,
                1,
                &entity,
                &Recorded::Created(definition),
                needs.role,
                at,
            )?;
            batch.entities.push(Versioned {
                sequence: 1,
                entity,
            });
            let lease_expires = at.saturating_add(LEASE_SECONDS);
            self.tx
                .execute(
                    "UPDATE jobs SET state = 'leased', runner = ?2, session = ?3, claimed = ?4,
                         lease_expires = ?5, account = ?6, pool = ?7
                     WHERE id = ?1",
                    params![
                        id,
                        self.caller.token,
                        session_id.to_string(),
                        at,
                        lease_expires,
                        account,
                        pool
                    ],
                )
                .map_err(sql)?;
            return Ok(Done::Claimed {
                taken: Some(Taken {
                    job: Job {
                        id,
                        kind,
                        mission,
                        batch: treats,
                        session: session_id,
                        needs,
                        lease_expires,
                    },
                }),
                written: batch.written(),
            });
        }
        Ok(Done::Claimed {
            taken: None,
            written: batch.written(),
        })
    }

    /// Checks that the job a token holds is still leased to it, and not past `at`.
    fn leased(&self, scope: JobScope, at: Option<u64>) -> Result<(), Refusal> {
        let row = self
            .job_row(scope.job)?
            .ok_or_else(|| Refusal::not_found(format!("job {} does not exist", scope.job)))?;
        let same = row.session.as_deref() == Some(scope.session.to_string().as_str())
            && row.mission == mission_key(scope.mission);
        if row.state != "leased" || !same {
            return Err(Refusal::forbidden(format!(
                "job {} is not leased to this token: its lease ended or the job did",
                scope.job
            )));
        }
        if let (Some(at), Some(expires)) = (at, row.lease_expires)
            && expires <= at
        {
            return Err(Refusal::forbidden(format!(
                "the lease of job {} ended: claim a job again",
                scope.job
            )));
        }
        Ok(())
    }

    pub(super) fn heartbeat(&self, job: u64, usage: Usage, at: u64) -> Result<Done, Refusal> {
        let scope = self.scope_of(job)?;
        self.leased(scope, Some(at))?;
        let lease_expires = at.saturating_add(LEASE_SECONDS);
        // A heartbeat shows the runner is there, so its pools are seen too.
        self.tx
            .execute(
                "UPDATE pools SET seen = ?2 WHERE EXISTS (
                     SELECT 1 FROM jobs WHERE id = ?1
                       AND substr(pools.key, 1, length(runner) + 1) = runner || ':')",
                params![job, at],
            )
            .map_err(sql)?;
        self.tx
            .execute(
                "UPDATE jobs SET lease_expires = ?2, input_tokens = ?3, output_tokens = ?4,
                     minutes = ?5, cost_micros = ?6
                 WHERE id = ?1",
                params![
                    job,
                    lease_expires,
                    usage.input_tokens,
                    usage.output_tokens,
                    usage.minutes,
                    usage.cost_micros_usd
                ],
            )
            .map_err(sql)?;
        let id = EntityId::Session(scope.session);
        let (sequence, current) = self
            .load(id)?
            .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
        let Entity::Session(session) = &current else {
            return Err(Refusal::internal(format!("{id} is not a session")));
        };
        let role = session.role;
        let event = Event::Session(SessionEvent::Heartbeat { at: timestamp(at) });
        let renewed = judge::append(&current, &event, role).map_err(super::refused)?;
        let sync_id = self.next_sync_id()?;
        let sequence = sequence.saturating_add(1);
        self.put(
            sync_id,
            sequence,
            &renewed,
            &Recorded::Event(event),
            role,
            at,
        )?;
        Ok(Done::Leased {
            lease: Lease { job, lease_expires },
            written: Written {
                sync_id,
                entities: vec![Versioned {
                    sequence,
                    entity: renewed,
                }],
            },
        })
    }

    pub(super) fn finish(
        &self,
        job: u64,
        finish: Finish,
        log: &[u8],
        at: u64,
    ) -> Result<Done, Refusal> {
        let scope = self.scope_of(job)?;
        self.leased(scope, Some(at))?;
        if finish.end.id != scope.session {
            return Err(Refusal::forbidden(format!(
                "job {job} ends its own session, {}, and no other",
                scope.session
            )));
        }
        let mut done = self.end_session(finish.end, log)?;
        self.close_job(scope, finish.outcome.as_str(), &mut done)?;
        Ok(done)
    }

    /// A runner that stops gives its job back: the job is queued again at once, and its
    /// session ends as interrupted, since it was stopped and did not get lost.
    pub(super) fn give_back(&self, job: u64, at: u64) -> Result<Done, Refusal> {
        let scope = self.scope_of(job)?;
        self.leased(scope, None)?;
        self.tx
            .execute(
                "UPDATE jobs SET state = 'queued', runner = NULL, session = NULL, pool = NULL,
                     lease_expires = NULL, cost_before = cost_before + cost_micros,
                     cost_micros = 0
                 WHERE id = ?1",
                [job],
            )
            .map_err(sql)?;
        let mut batch = Batch::new();
        let id = EntityId::Session(scope.session);
        if let Some((sequence, current)) = self.load(id)?
            && let Entity::Session(session) = &current
            && session.end.is_none()
        {
            let role = session.role;
            let event = Event::Session(SessionEvent::Ended {
                at: timestamp(at.max(session.last_heartbeat.as_unix_seconds())),
                how: minifactory_model::Ending::Interrupted,
            });
            let ended = judge::append(&current, &event, role).map_err(super::refused)?;
            let sync_id = self.batch_sync(&mut batch)?;
            let sequence = sequence.saturating_add(1);
            self.put(sync_id, sequence, &ended, &Recorded::Event(event), role, at)?;
            batch.entities.push(Versioned {
                sequence,
                entity: ended,
            });
        }
        Ok(Done::Expired(batch.written()))
    }

    /// The scope of the job token, for a call that names `job`: only that token's own job.
    fn scope_of(&self, job: u64) -> Result<JobScope, Refusal> {
        match self.caller.scope {
            Some(scope) if scope.job == job => Ok(scope),
            Some(scope) => Err(Refusal::forbidden(format!(
                "a token of job {} cannot act on job {job}",
                scope.job
            ))),
            None => Err(Refusal::forbidden(format!(
                "a {} token cannot act on a job: only the job's own token does",
                self.caller.kind.as_str()
            ))),
        }
    }

    /// The checks of a job token's scope, before anything is written (DEC-0102).
    pub(super) fn check_scope(&self, work: &Work) -> Result<(), Refusal> {
        let Some(scope) = self.caller.scope else {
            if self.caller.kind == TokenKind::Job {
                return Err(Refusal::forbidden(
                    "a job token without a job writes nothing",
                ));
            }
            return Ok(());
        };
        self.leased(scope, None)?;
        match work {
            Work::Heartbeat { .. } | Work::Finish { .. } | Work::GiveBack { .. } => Ok(()),
            Work::Claim { .. } | Work::Expire { .. } | Work::Release(_) | Work::Import(_) => {
                Err(Refusal::forbidden("a job token cannot do that"))
            }
            Work::Log { session, .. } => self.entity_in_scope(EntityId::Session(*session), scope),
            Work::EndSession { command, .. } => {
                self.entity_in_scope(EntityId::Session(command.id), scope)
            }
            Work::Command(command) | Work::Mutate { command, .. } => {
                self.command_in_scope(command, scope)
            }
            Work::Save { drive, .. } | Work::SaveFiles { drive, .. } => {
                self.entity_in_scope(EntityId::Drive(*drive), scope)
            }
            // A batch that changes nothing only pulls: the drives of the project are read by
            // the job's role as they are by its other calls, so the watcher may ask for them.
            Work::Files(batch) if batch.changes.is_empty() => Ok(()),
            Work::Files(batch) => self.entity_in_scope(EntityId::Drive(batch.drive), scope),
            Work::RestoreFiles(restore) => {
                self.entity_in_scope(EntityId::Drive(restore.drive), scope)
            }
        }
    }

    fn mission_of(&self, mission: MissionId) -> Result<Mission, Refusal> {
        match self.load(EntityId::Mission(mission))? {
            Some((_, Entity::Mission(snapshot))) => Ok(snapshot.mission),
            Some(_) | None => Err(Refusal::internal(format!("{mission} cannot be read"))),
        }
    }

    fn command_in_scope(&self, command: &Command, scope: JobScope) -> Result<(), Refusal> {
        let Some(mission) = scope.mission else {
            return self.triage_command(command, scope);
        };
        match command {
            Command::Create(create) => self.definition_in_scope(&create.definition, scope),
            Command::Append(append) => self.entity_in_scope(append.id, scope),
            Command::Group(group) => {
                if group.mission != mission {
                    return Err(outside(EntityId::Mission(group.mission)));
                }
                for change in group.changes.changes() {
                    match change {
                        Change::NewFix(item) if item.mission == mission => {}
                        Change::NewFix(item) => return Err(outside(EntityId::Fix(item.id))),
                        Change::Mission(_) | Change::Milestone(_) | Change::Fix(_) => {
                            self.entity_in_scope(change.entity(), scope)?;
                        }
                    }
                }
                Ok(())
            }
            Command::Allocate(_)
            | Command::CreateWithDrive(_)
            | Command::Activate(_)
            | Command::ChangeSettings(_)
            | Command::CleanDrive(_) => Err(Refusal::forbidden(
                "a job token writes the records of its own mission and session, not this",
            )),
        }
    }

    /// Whether a new entity belongs to the job's mission or session.
    fn definition_in_scope(&self, definition: &Definition, scope: JobScope) -> Result<(), Refusal> {
        let Some(mission) = scope.mission else {
            return Self::triage_definition(definition, scope);
        };
        let belongs = match definition {
            Definition::Fix(item) => item.mission == mission,
            Definition::Milestone(milestone) => milestone.mission == mission,
            Definition::Question(question) => question.session == Some(scope.session),
            Definition::Session(session) => session.id == scope.session,
            Definition::Mission(_)
            | Definition::Decision(_)
            | Definition::Drive(_)
            | Definition::Trap(_)
            | Definition::Delivery(_)
            | Definition::Initiative(_)
            | Definition::Ticket(_)
            | Definition::Product(_)
            | Definition::Research(_)
            | Definition::Bench(_)
            | Definition::Architecture(_)
            | Definition::Pitch(_) => false,
        };
        if belongs {
            Ok(())
        } else {
            Err(outside(definition.id()))
        }
    }

    /// Whether an existing entity belongs to the job's mission or session.
    fn entity_in_scope(&self, id: EntityId, scope: JobScope) -> Result<(), Refusal> {
        let Some(mission) = scope.mission else {
            return self.triage_entity(id, scope);
        };
        let belongs = match id {
            EntityId::Mission(found) => found == mission,
            EntityId::Session(session) => session == scope.session,
            EntityId::Milestone(milestone) => {
                self.mission_of(mission)?.milestones.contains(&milestone)
            }
            EntityId::Drive(drive) => {
                let mission = self.mission_of(mission)?;
                mission.drive == Some(drive) || mission.drives.contains(&drive)
            }
            EntityId::Fix(_) => matches!(
                self.load(id)?,
                Some((_, Entity::Fix(fix))) if fix.item.mission == mission
            ),
            EntityId::Question(_) => matches!(
                self.load(id)?,
                Some((_, Entity::Question(question))) if question.session == Some(scope.session)
            ),
            EntityId::Decision(_)
            | EntityId::Trap(_)
            | EntityId::Delivery(_)
            | EntityId::Initiative(_)
            | EntityId::Ticket(_)
            | EntityId::Product(_)
            | EntityId::Research(_)
            | EntityId::Bench(_)
            | EntityId::Architecture(_)
            | EntityId::Pitch(_) => false,
        };
        if belongs { Ok(()) } else { Err(outside(id)) }
    }

    /// What the triage job's token may write: events on the tickets of its batch and on its
    /// own session and questions, new questions and draft deliveries of its own, as the
    /// role `triage` and as nothing else.
    fn triage_command(&self, command: &Command, scope: JobScope) -> Result<(), Refusal> {
        let (actor, written) = match command {
            Command::Create(create) => (create.actor, Some(&create.definition)),
            Command::Append(append) => (append.actor, None),
            Command::Group(_)
            | Command::Allocate(_)
            | Command::CreateWithDrive(_)
            | Command::Activate(_)
            | Command::ChangeSettings(_)
            | Command::CleanDrive(_) => {
                return Err(Refusal::forbidden(
                    "a triage job token writes tickets, questions and draft deliveries, not this",
                ));
            }
        };
        if actor != Role::Triage {
            return Err(Refusal::forbidden(format!(
                "a triage job token acts as the triage agent, not as {actor}"
            )));
        }
        match (command, written) {
            (_, Some(definition)) => Self::triage_definition(definition, scope),
            (Command::Append(append), None) => self.triage_entity(append.id, scope),
            (Command::Create(_) | Command::Group(_) | Command::Allocate(_), None)
            | (Command::CreateWithDrive(_) | Command::Activate(_), None)
            | (Command::ChangeSettings(_) | Command::CleanDrive(_), None) => {
                Err(Refusal::internal("a triage command was not read"))
            }
        }
    }

    fn triage_definition(definition: &Definition, scope: JobScope) -> Result<(), Refusal> {
        let belongs = match definition {
            Definition::Question(question) => question.session == Some(scope.session),
            Definition::Delivery(delivery) => delivery.origin == Origin::Triage,
            Definition::Session(session) => session.id == scope.session,
            Definition::Mission(_)
            | Definition::Milestone(_)
            | Definition::Fix(_)
            | Definition::Decision(_)
            | Definition::Drive(_)
            | Definition::Trap(_)
            | Definition::Initiative(_)
            | Definition::Ticket(_)
            | Definition::Product(_)
            | Definition::Research(_)
            | Definition::Bench(_)
            | Definition::Architecture(_)
            | Definition::Pitch(_) => false,
        };
        if belongs {
            Ok(())
        } else {
            Err(outside(definition.id()))
        }
    }

    /// Whether an existing entity is one the triage job may write: a ticket of its batch,
    /// its own session and questions, and the project's drives.
    fn triage_entity(&self, id: EntityId, scope: JobScope) -> Result<(), Refusal> {
        let belongs = match id {
            EntityId::Session(session) => session == scope.session,
            // A ticket the human moved while the job waited is no longer the job's to treat.
            EntityId::Ticket(ticket) => {
                self.job_batch(scope.job)?.contains(&ticket)
                    && matches!(
                        self.load(id)?,
                        Some((_, Entity::Ticket(found))) if found.status == minifactory_model::TicketStatus::Triage
                    )
            }
            EntityId::Question(_) => matches!(
                self.load(id)?,
                Some((_, Entity::Question(question))) if question.session == Some(scope.session)
            ),
            EntityId::Drive(_) => matches!(
                self.load(id)?,
                Some((_, Entity::Drive(drive))) if drive.scope == minifactory_model::Scope::Project
            ),
            EntityId::Mission(_)
            | EntityId::Milestone(_)
            | EntityId::Fix(_)
            | EntityId::Decision(_)
            | EntityId::Trap(_)
            | EntityId::Delivery(_)
            | EntityId::Initiative(_)
            | EntityId::Product(_)
            | EntityId::Research(_)
            | EntityId::Bench(_)
            | EntityId::Architecture(_)
            | EntityId::Pitch(_) => false,
        };
        if belongs { Ok(()) } else { Err(outside(id)) }
    }
}

fn outside(id: EntityId) -> Refusal {
    Refusal::forbidden(format!(
        "{id} is outside the mission and session this job token is scoped to"
    ))
}
