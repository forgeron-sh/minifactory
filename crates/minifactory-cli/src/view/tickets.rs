//! The Tickets pages as data (DEC-0065, DEC-0076, DEC-0081, DEC-0084): the board's columns,
//! the rows of Tickets and of each type's page, and the Inbox's triage rows come from the
//! ticket of the model. Pure functions of a [`Snapshot`], so they are tested without a
//! terminal.

use minifactory_model::{Ticket, TicketStatus, TicketType};

use super::icons::Icon;
use super::model::Snapshot;

/// What a Tickets page lists: every type, or one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Type(TicketType),
}

impl Scope {
    /// Whether a ticket of `ticket_type` is on the page.
    pub fn holds(self, ticket_type: TicketType) -> bool {
        match self {
            Self::All => true,
            Self::Type(own) => own == ticket_type,
        }
    }
}

/// The six columns of a Tickets board (DEC-0081). `won't do` is off the board: it shows
/// only in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketColumn {
    Triage,
    Backlog,
    Shaping,
    Planned,
    InProgress,
    Done,
}

impl TicketColumn {
    pub const ALL: [Self; 6] = [
        Self::Triage,
        Self::Backlog,
        Self::Shaping,
        Self::Planned,
        Self::InProgress,
        Self::Done,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Triage => "Triage",
            Self::Backlog => "Backlog",
            Self::Shaping => "Shaping",
            Self::Planned => "Planned",
            Self::InProgress => "In progress",
            Self::Done => "Done",
        }
    }

    pub const fn glyph(self) -> Icon {
        status_glyph(self.status())
    }

    pub const fn status(self) -> TicketStatus {
        match self {
            Self::Triage => TicketStatus::Triage,
            Self::Backlog => TicketStatus::Backlog,
            Self::Shaping => TicketStatus::Shaping,
            Self::Planned => TicketStatus::Planned,
            Self::InProgress => TicketStatus::InProgress,
            Self::Done => TicketStatus::Done,
        }
    }
}

/// The column of a status, none for `won't do`.
pub const fn column(status: TicketStatus) -> Option<TicketColumn> {
    match status {
        TicketStatus::Triage => Some(TicketColumn::Triage),
        TicketStatus::Backlog => Some(TicketColumn::Backlog),
        TicketStatus::Shaping => Some(TicketColumn::Shaping),
        TicketStatus::Planned => Some(TicketColumn::Planned),
        TicketStatus::InProgress => Some(TicketColumn::InProgress),
        TicketStatus::Done => Some(TicketColumn::Done),
        TicketStatus::WontDo => None,
    }
}

pub const fn status_glyph(status: TicketStatus) -> Icon {
    match status {
        TicketStatus::Triage => Icon::Needs,
        TicketStatus::Backlog => Icon::Draft,
        TicketStatus::Shaping => Icon::Review,
        TicketStatus::Planned => Icon::Ready,
        TicketStatus::InProgress => Icon::Running,
        TicketStatus::Done => Icon::Done,
        TicketStatus::WontDo => Icon::Abandoned,
    }
}

/// A row of a Tickets page, and a card of its board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketRow {
    pub id: String,
    pub title: String,
    pub ticket_type: TicketType,
    pub status: TicketStatus,
    pub priority: &'static str,
    /// The mission that last moved the status, when one did.
    pub followed: Option<String>,
}

impl TicketRow {
    fn of(ticket: &Ticket) -> Self {
        Self {
            id: ticket.id.to_string(),
            title: ticket.base.title.clone(),
            ticket_type: ticket.ticket_type(),
            status: ticket.status,
            priority: ticket.priority.as_str(),
            followed: ticket.followed.map(|mission| mission.to_string()),
        }
    }
}

/// The tickets of `scope`, one list per column of the board and a last one for what is off
/// it, each newest first.
pub fn tickets(snapshot: &Snapshot, scope: Scope) -> Vec<Vec<TicketRow>> {
    let mut columns: Vec<Vec<TicketRow>> = vec![Vec::new(); TicketColumn::ALL.len() + 1];
    for ticket in snapshot
        .ledger
        .tickets
        .iter()
        .rev()
        .filter(|ticket| scope.holds(ticket.ticket_type()))
    {
        let at = column(ticket.status).map_or(TicketColumn::ALL.len(), |column| {
            TicketColumn::ALL
                .iter()
                .position(|own| *own == column)
                .unwrap_or(0)
        });
        if let Some(list) = columns.get_mut(at) {
            list.push(TicketRow::of(ticket));
        }
    }
    columns
}

/// How many tickets of `scope` are not closed, the number the sidebar shows.
pub fn open_count(snapshot: &Snapshot, scope: Scope) -> usize {
    snapshot
        .ledger
        .tickets
        .iter()
        .filter(|ticket| scope.holds(ticket.ticket_type()))
        .filter(|ticket| match ticket.status {
            TicketStatus::Done | TicketStatus::WontDo => false,
            TicketStatus::Triage
            | TicketStatus::Backlog
            | TicketStatus::Shaping
            | TicketStatus::Planned
            | TicketStatus::InProgress => true,
        })
        .count()
}
