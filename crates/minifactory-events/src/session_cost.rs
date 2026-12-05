//! A session's cost: the sums of its usage records, which are made from what its
//! `claude-code` events say the agent used, so Cost needs no estimate (DEC-0087, DEC-0112).

use minifactory_model::SessionCost;
use minifactory_model::usage::{Billing, session_cost};

use crate::Event;
use crate::usage::{Span, usage_of};

/// The model, tokens and cost of the model requests among `events`. `None` when there is
/// none: a session with no telemetry has no cost, not a cost of zero.
pub fn cost_of(events: &[Event]) -> Option<SessionCost> {
    // Sums of tokens do not depend on who pays, so the span is a placeholder.
    let span = Span {
        session: String::new(),
        job: None,
        mission: None,
        account: None,
        provider: String::new(),
        billing: Billing::Metered,
    };
    session_cost(&usage_of(events, &span))
}
