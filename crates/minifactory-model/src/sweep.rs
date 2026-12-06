//! What has come due, as a pure function (MIS-0251). The server's tick reads the project's
//! snapshots and Settings, asks what is due, and writes each answer as the policy
//! (DEC-0074): a delay that passes is the project's rule acting, not a person.

use crate::schedule::LEASE_SECONDS;
use crate::{
    Advice, EntityId, Gate, Passage, Question, QuestionEvent, QuestionId, Role, Settings, Ticket,
    TicketEvent, TicketId, TicketStatus, TicketType, Timestamp, decide,
};

/// A write that has come due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Due {
    /// The delay of a question that does not block has passed (DEC-0066).
    AssumeQuestion { question: QuestionId, at: Timestamp },
    /// The policy of a gate lets its record through: the actor is the policy, and `at` is
    /// when it became due, which is `now` for `auto` and the deadline for `veto`.
    PassGate {
        gate: Gate,
        target: EntityId,
        at: Timestamp,
    },
    /// The policy of the triage gate lets a ticket's recommendation through: `at` is `now`
    /// for `auto` and the deadline, counted from the recommendation, for `veto`.
    AcceptTicket {
        ticket: TicketId,
        advice: Advice,
        at: Timestamp,
    },
}

impl Due {
    /// Who the write is attributed to: the policy, which no gate counts as the human.
    pub const fn actor(&self) -> Role {
        match self {
            Due::AssumeQuestion { .. } | Due::PassGate { .. } | Due::AcceptTicket { .. } => {
                Role::Policy
            }
        }
    }

    /// The event that passes a recommended ticket, as the policy.
    pub fn ticket_event(&self) -> Option<TicketEvent> {
        let Due::AcceptTicket { advice, at, .. } = self else {
            return None;
        };
        let by = self.actor();
        Some(match advice {
            Advice::Accept { .. } => TicketEvent::Accepted { by, at: *at },
            Advice::WontDo { reason } => TicketEvent::WontDo {
                by,
                at: *at,
                reason: reason.clone(),
            },
            Advice::Duplicate { of } => TicketEvent::Duplicated {
                by,
                at: *at,
                of: *of,
            },
        })
    }
}

/// The assumption a due question gets.
pub const fn assumed(at: Timestamp) -> QuestionEvent {
    QuestionEvent::Assumed { at }
}

/// A record waiting at a gate, as the server read it: the time is when it began to wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    pub gate: Gate,
    pub target: EntityId,
    pub opened: Timestamp,
}

/// What the policies of the gates let through at `now`. Every gate asks `decide`, the one
/// function that says whether its actor must act, so a fixed gate waits whatever is
/// written. A record the human refused is no longer waiting, so it is not listed.
pub fn gates_due(open: &[Open], settings: &Settings, now: Timestamp) -> Vec<Due> {
    open.iter()
        .filter_map(|waiting| {
            let at = match decide(
                waiting.gate,
                settings.policy(waiting.gate),
                waiting.opened,
                false,
                now,
            ) {
                Passage::Passes => now,
                Passage::Due(due) => due,
                Passage::Waits | Passage::PassesAt(_) => return None,
            };
            Some(Due::PassGate {
                gate: waiting.gate,
                target: waiting.target,
                at,
            })
        })
        .collect()
}

/// A registered pool, as the server read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolSeen {
    pub key: String,
    /// The last claim or heartbeat of the runner that offered it.
    pub seen: Timestamp,
    /// The runner still holds a lease, so it has not gone whatever `seen` says.
    pub holds_lease: bool,
}

/// The pools to forget at `now`: those unseen for the lease expiry plus the margin, whose
/// runner holds no lease. Dropping one is safe because a runner that comes back registers
/// again on its next claim.
pub fn lapsed_pools(pools: &[PoolSeen], now: Timestamp, margin_seconds: u64) -> Vec<String> {
    let keep = LEASE_SECONDS.saturating_add(margin_seconds);
    pools
        .iter()
        .filter(|pool| {
            !pool.holds_lease
                && now
                    .as_unix_seconds()
                    .saturating_sub(pool.seen.as_unix_seconds())
                    >= keep
        })
        .map(|pool| pool.key.clone())
        .collect()
}

/// The recommended tickets the triage gate lets through at `now`. A risk is accepted by the
/// human alone whatever the policy (DEC-0074, DEC-0114), so it is never listed. A refused
/// recommendation is cleared from the ticket, so it is no longer waiting.
pub fn tickets_due(tickets: &[Ticket], settings: &Settings, now: Timestamp) -> Vec<Due> {
    let policy = settings.policy(Gate::TriageTicket);
    tickets
        .iter()
        .filter(|ticket| {
            ticket.status == TicketStatus::Triage && ticket.ticket_type() != TicketType::Risk
        })
        .filter_map(|ticket| {
            let recommendation = ticket.recommendation.as_ref()?;
            let at = match decide(Gate::TriageTicket, policy, recommendation.at, false, now) {
                Passage::Passes => now,
                Passage::Due(due) => due,
                Passage::Waits | Passage::PassesAt(_) => return None,
            };
            Some(Due::AcceptTicket {
                ticket: ticket.id,
                advice: recommendation.advice.clone(),
                at,
            })
        })
        .collect()
}

/// What has come due at `now`. Once the writes are applied the same call returns nothing,
/// so a sweep that runs twice, or after a restart, writes each of them once.
pub fn due(questions: &[Question], settings: &Settings, now: Timestamp) -> Vec<Due> {
    questions
        .iter()
        // A declined question was passed to the human on purpose: no assumption stands in.
        .filter(|question| {
            question.declined.is_none()
                && question.assumption_due(settings.flow.question_delay_days, now)
        })
        .map(|question| Due::AssumeQuestion {
            question: question.id,
            at: now,
        })
        .collect()
}

#[cfg(test)]
mod tests;
